//! JSON API under /api. Read endpoints are public; /api/editor/* needs the editor token.

use axum::{
    extract::{Path, Query, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, post},
    Json, Router,
};
use chrono::Utc;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
// Only constant fragments are ever concatenated into SQL; all values are bound.
use sqlx::{AssertSqlSafe, SqlitePool};
use std::collections::HashMap;

use crate::cards;
use crate::gates;
use crate::score::{self, BenchInput, Inputs};
use crate::tracker::Tracker;

#[derive(Clone)]
pub struct AppState {
    pub pool: SqlitePool,
    pub tracker: Tracker,
    pub news: crate::news::News,
    pub discord: crate::discord::Discord,
    pub editor_token: Option<String>,
    /// Token the Discord bot sends to replace the under-review list (REVIEW_TOKEN).
    pub review_token: Option<String>,
    /// Token the tester bot publishes results with (BOT_TOKEN). Good for the routes in bot_publish.rs only.
    pub bot_token: Option<String>,
    pub poll_secs: u64,
    pub tracker_enabled: bool,
    /// Public origin (SITE_URL), used for links in /api/v1 responses and embeds.
    pub site_url: Option<String>,
    pub public: crate::public_api::Public,
    pub cache: JsonCache,
}

/// Finished JSON of the heavy read endpoints (/api/overview, /api/builds), kept for [`CACHE_TTL`].
/// One request computes a key at a time; the others wait for it on the lock and reuse its answer.
#[derive(Clone, Default)]
pub struct JsonCache(std::sync::Arc<tokio::sync::Mutex<HashMap<String, CacheEntry>>>);

type CacheEntry = (std::time::Instant, std::sync::Arc<str>);

pub const CACHE_TTL: std::time::Duration = std::time::Duration::from_secs(10);

impl JsonCache {
    async fn get_or_compute<F: std::future::Future<Output = Result<Value, sqlx::Error>>>(&self, key: &str, f: impl FnOnce() -> F) -> Result<std::sync::Arc<str>, ApiError> {
        let mut map = self.0.lock().await;
        if let Some((at, body)) = map.get(key) && at.elapsed() < CACHE_TTL {
            return Ok(body.clone());
        }
        let body: std::sync::Arc<str> = serde_json::to_string(&f().await?)?.into();
        map.insert(key.to_string(), (std::time::Instant::now(), body.clone()));
        Ok(body)
    }
}

fn cached_json(body: std::sync::Arc<str>) -> Response {
    (
        [
            (axum::http::header::CONTENT_TYPE, "application/json"),
            (axum::http::header::CACHE_CONTROL, "public, max-age=10"),
        ],
        body.to_string(),
    ).into_response()
}

pub struct ApiError(pub StatusCode, pub String);

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        (self.0, Json(json!({ "error": self.1 }))).into_response()
    }
}

impl<E: std::fmt::Display> From<E> for ApiError {
    fn from(e: E) -> Self {
        tracing::error!("{e}");
        ApiError(StatusCode::INTERNAL_SERVER_ERROR, "Something went wrong on the server. Try again in a minute.".into())
    }
}

type ApiResult<T> = Result<Json<T>, ApiError>;

pub fn router(state: AppState) -> Router {
    Router::new()
        .route("/api/health", get(|| async { "ok" }))
        .route("/api/overview", get(overview))
        .route("/api/builds", get(list_builds))
        .route("/api/builds/{id}", get(build_detail))
        .route("/api/activity", get(activity))
        .route("/api/method", get(method))
        .route("/api/estimator", get(estimator))
        .route("/api/news", get(news))
        .route("/api/discord", get(discord))
        .route("/api/review", get(crate::review::list))
        .route("/api/editor/review", axum::routing::put(crate::review::replace))
        .route("/api/editor/builds/{id}/snapshots", post(add_snapshot))
        .route("/api/editor/sync", post(sync_now))
        .route("/api/editor/news", post(pin_post))
        .route("/api/editor/news/{id}", axum::routing::delete(unpin_post))
        .merge(crate::bot_publish::router())
        .with_state(state.clone())
        .merge(crate::public_api::router(state))
}

async fn discord(State(st): State<AppState>) -> Json<Value> {
    Json(st.discord.snapshot().await)
}

async fn news(State(st): State<AppState>) -> ApiResult<Value> {
    let mut v = st.news.snapshot().await;
    let mut pins: Vec<(String, String)> =
        sqlx::query_as("SELECT id, handle FROM news_pins").fetch_all(&st.pool).await?;
    // Post ids grow over time, so sorting them by length then value puts the newest first.
    pins.sort_by(|a, b| (b.0.len(), &b.0).cmp(&(a.0.len(), &a.0)));
    v["pinned"] = json!(pins
        .iter()
        .map(|(id, handle)| json!({ "id": id, "handle": handle, "url": format!("https://x.com/{handle}/status/{id}") }))
        .collect::<Vec<_>>());
    Ok(Json(v))
}

#[derive(Deserialize)]
struct NewPin {
    url: String,
}

/// Reads `x.com/<handle>/status/<id>` (or twitter.com) into (handle, id).
fn parse_post_url(url: &str) -> Option<(String, String)> {
    let rest = url.trim().split_once("://").map_or(url.trim(), |(_, r)| r);
    let mut parts = rest.split(['/', '?', '#']);
    let host = parts.next()?.trim_start_matches("www.").trim_start_matches("mobile.");
    if host != "x.com" && host != "twitter.com" {
        return None;
    }
    let handle = parts.next()?;
    if parts.next()? != "status" {
        return None;
    }
    let id = parts.next()?;
    let ok_handle = !handle.is_empty() && handle.len() <= 15 && handle.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
    let ok_id = !id.is_empty() && id.len() <= 25 && id.chars().all(|c| c.is_ascii_digit());
    (ok_handle && ok_id).then(|| (handle.to_string(), id.to_string()))
}

async fn pin_post(State(st): State<AppState>, h: HeaderMap, Json(n): Json<NewPin>) -> ApiResult<Value> {
    check_editor(&st, &h)?;
    let Some((handle, id)) = parse_post_url(&n.url) else {
        return Err(ApiError(StatusCode::BAD_REQUEST, "Paste a post link like https://x.com/nathanRdev/status/123…".into()));
    };
    let now = Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Secs, true);
    sqlx::query("INSERT OR IGNORE INTO news_pins (id, handle, added_at) VALUES (?,?,?)")
        .bind(&id).bind(&handle).bind(&now)
        .execute(&st.pool).await?;
    Ok(Json(json!({ "id": id, "handle": handle })))
}

async fn unpin_post(State(st): State<AppState>, h: HeaderMap, Path(id): Path<String>) -> ApiResult<Value> {
    check_editor(&st, &h)?;
    let r = sqlx::query("DELETE FROM news_pins WHERE id=?").bind(&id).execute(&st.pool).await?;
    Ok(Json(json!({ "removed": r.rows_affected() })))
}

// ---------------------------------------------------------------- rows

#[derive(sqlx::FromRow, Clone)]
pub(crate) struct BuildRow {
    pub(crate) id: String,
    pub(crate) name: String,
    author: String,
    avatar_url: Option<String>,
    pub(crate) vendors: String,
    os: String,
    repo_url: Option<String>,
    releases_url: Option<String>,
    repo_host: Option<String>,
    summary: String,
    details: String,
    pros: String,
    cons: String,
    low_end_score: Option<i64>,
    low_end_rank: Option<i64>,
    render_res: Option<String>,
    console_fps: Option<String>,
    pub(crate) fair: Option<String>,
    created_at: String,
    updated_at: String,
    pub(crate) removed_at: Option<String>,
    removed_note: Option<String>,
}

#[derive(sqlx::FromRow, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SnapRow {
    pub(crate) id: i64,
    pub(crate) build_id: String,
    pub(crate) recorded_at: String,
    pub(crate) source: String,
    pub(crate) source_ref: Option<String>,
    pub(crate) editor: Option<String>,
    pub(crate) reason: Option<String>,
    pub(crate) reported_score: Option<i64>,
    pub(crate) status: String,
    pub(crate) verified: bool,
    pub(crate) fps: Option<f64>,
    pub(crate) stability: Option<f64>,
    pub(crate) graphics: Option<f64>,
    pub(crate) story: Option<f64>,
    /// When the row went live, if later than `recorded_at` (migration 0010).
    #[serde(skip)]
    pub(crate) added_at: Option<String>,
    /// The fair runs behind the score (migration 0015).
    #[serde(skip)]
    pub(crate) console_runs: Option<String>,
}

impl SnapRow {
    /// Both consoles on an RTX 5070 Ti. None for a row from before the console formula.
    pub(crate) fn consoles(&self) -> Option<[cards::OnConsole; 2]> {
        let live = self.added_at.as_deref().unwrap_or(&self.recorded_at);
        self.console_runs.as_deref().and_then(cards::consoles)
            .or_else(|| self.fps.filter(|_| live >= score::CONSOLES_FROM).map(cards::from_average))
    }
}

#[derive(sqlx::FromRow, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct BenchRow {
    pub(crate) id: i64,
    pub(crate) build_id: String,
    pub(crate) recorded_at: String,
    pub(crate) source: String,
    pub(crate) title: Option<String>,
    pub(crate) verdict: Option<String>,
    pub(crate) gpu: Option<String>,
    pub(crate) cpu: Option<String>,
    pub(crate) ram: Option<String>,
    pub(crate) resolution: Option<String>,
    pub(crate) upscaling: Option<String>,
    pub(crate) frame_gen: Option<String>,
    pub(crate) ray_tracing: Option<String>,
    pub(crate) console_profile: Option<String>,
    pub(crate) target_fps: Option<f64>,
    pub(crate) avg_fps: Option<f64>,
    pub(crate) median_fps: Option<f64>,
    pub(crate) low1_fps: Option<f64>,
    pub(crate) low01_fps: Option<f64>,
    pub(crate) min_fps: Option<f64>,
    pub(crate) max_fps: Option<f64>,
    pub(crate) total_frames: Option<i64>,
    pub(crate) median_ms: Option<f64>,
    pub(crate) p90_ms: Option<f64>,
    pub(crate) p95_ms: Option<f64>,
    pub(crate) p99_ms: Option<f64>,
    pub(crate) over50_ms: Option<i64>,
    pub(crate) over100_ms: Option<i64>,
    pub(crate) longest_ms: Option<f64>,
    pub(crate) duration: Option<String>,
    pub(crate) note: Option<String>,
    #[serde(skip)]
    pub(crate) detail: String,
    #[serde(skip)]
    pub(crate) added_at: Option<String>,
    #[sqlx(skip)]
    #[serde(skip)]
    pub(crate) parsed: std::sync::OnceLock<Parsed>,
}

#[derive(sqlx::FromRow, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct RepoRow {
    pub(crate) key: String,
    pub(crate) build_id: Option<String>,
    pub(crate) host: String,
    pub(crate) kind: String,
    pub(crate) owner: String,
    pub(crate) name: String,
    pub(crate) web_url: String,
    pub(crate) untracked_reason: Option<String>,
    pub(crate) last_checked_at: Option<String>,
    pub(crate) last_ok_at: Option<String>,
    pub(crate) last_error: Option<String>,
    pub(crate) unavailable_status: Option<i64>,
}

#[derive(sqlx::FromRow, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct StatRow {
    repo_key: String,
    observed_at: String,
    stars: Option<i64>,
    forks: Option<i64>,
    open_issues: Option<i64>,
    watchers: Option<i64>,
    pushed_at: Option<String>,
}

#[derive(sqlx::FromRow, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct EventRow {
    pub(crate) id: String,
    repo_key: String,
    kind: String,
    actor: Option<String>,
    title: String,
    #[serde(skip)]
    tag: Option<String>,
    body: Option<String>,
    url: Option<String>,
    pub(crate) created_at: String,
    seen_at: String,
    time_is_estimate: bool,
    build_id: Option<String>,
    build_name: Option<String>,
}

pub(crate) const EVENT_SELECT: &str = "SELECT e.id, e.repo_key, e.kind, e.actor, e.title, e.tag, e.body, e.url, e.created_at, e.seen_at, e.time_is_estimate,
    r.build_id, b.name AS build_name FROM events e
    JOIN repos r ON r.key = e.repo_key AND (r.build_id IS NULL OR r.build_id IN (SELECT id FROM listed_builds))
    LEFT JOIN builds b ON b.id = r.build_id";
/// Counts only events the site shows: none of a build that left it for gate 0.
pub(crate) const LISTED_EVENTS: &str = "repo_key IN (SELECT key FROM repos WHERE build_id IS NULL OR build_id IN (SELECT id FROM listed_builds))";

// ---------------------------------------------------------------- shaping

/// A Freecam flight (29 Dec 2026) and an open-world run are different scenes, so their frame-time logs are never averaged.
fn freecam(title: &str) -> bool {
    title.contains("Freecam flight")
}

/// What the score reads from a benchmark's `detail` JSON, worked out once per loaded row.
#[derive(Clone, Default)]
pub(crate) struct Parsed {
    scored: bool,
    fair_run: bool,
    pacing_runs: Vec<(i64, i64)>,
    pacing_estimate: Option<f64>,
}

impl BenchRow {
    pub(crate) fn parsed(&self) -> &Parsed {
        self.parsed.get_or_init(|| parse_detail(self))
    }
}

fn parse_detail(b: &BenchRow) -> Parsed {
    let d: Value = serde_json::from_str(&b.detail).unwrap_or(Value::Null);
    // A frame-time block worked out from per-second FPS samples says so ("Estimated ..."); everything else is a log.
    let real = |sub: &Value| !sub.as_str().is_some_and(|s| s.starts_with("Estimated"));
    let mut pacing_runs = Vec::new();
    if real(&d["frameTimeSubtitle"]) {
        if let (Some(t), Some(o)) = (b.total_frames, b.over50_ms) {
            pacing_runs.push((t, o));
        }
    }
    let own_scene = freecam(b.title.as_deref().unwrap_or_default());
    for r in d["otherRuns"].as_array().into_iter().flatten() {
        let series_s = r["title"].as_str().is_some_and(|t| t.contains("(Series S)") && freecam(t) == own_scene);
        if series_s && real(&r["detail"]["frameTimeSubtitle"]) {
            if let (Some(t), Some(o)) = (r["totalFrames"].as_i64(), r["over50Ms"].as_i64()) {
                pacing_runs.push((t, o));
            }
        }
    }
    Parsed {
        scored: d["specs"]["scored"].as_bool() != Some(false),
        fair_run: d["specs"]["fair"].as_bool() == Some(true),
        pacing_runs,
        pacing_estimate: d["pacingEstimate"].as_f64(),
    }
}

/// A benchmark marked `"scored": false` in its specs (a tester's run on their own PC, or a run from the old test) is
/// shown on the site but left out of the score, which then uses the snapshot's FPS.
pub(crate) fn scored(b: &BenchRow) -> bool {
    b.parsed().scored
}

/// A tester's fair-test run (`"fair": true` in its specs): not scored as it is, but shown with its real FPS, as sent.
pub(crate) fn fair_run(b: &BenchRow) -> bool {
    b.parsed().fair_run
}

/// Real per-frame logs (not estimated from per-second samples) of a benchmark's Series S open-world
/// runs: its own run and the testers' runs beside it, as (total frames, frames over 50 ms).
pub(crate) fn pacing_runs(b: &BenchRow) -> Vec<(i64, i64)> {
    b.parsed().pacing_runs.clone()
}

pub(crate) fn inputs(s: &SnapRow, b: Option<&BenchRow>) -> Inputs {
    let pacing_runs = b.map(pacing_runs).unwrap_or_default();
    let b = b.filter(|b| scored(b));
    let pacing_estimate = b.and_then(|b| b.parsed().pacing_estimate);
    Inputs {
        fps: s.fps,
        stability: s.stability,
        graphics: s.graphics,
        story: s.story,
        verified: s.verified,
        bench: b.map(|b| BenchInput { avg_fps: b.avg_fps, total_frames: b.total_frames, over50_ms: b.over50_ms, gpu: b.gpu.clone() }),
        pacing_runs,
        pacing_estimate,
        consoles: s.consoles(),
    }
}

/// A build's old-test marks, from its `fair` notes: `oldTest` (no fair run yet, so its current record is still the old
/// test's), `oldTestUntil` (imported rows before this moment are; a fair run replaced them) and `oldTestFps` (the FPS it
/// replaced: an imported row at that very moment with this FPS is the old result again, from a data file put back).
#[derive(Default)]
pub(crate) struct OldTest {
    current: bool,
    until: Option<String>,
    fps: Option<f64>,
}

impl OldTest {
    pub(crate) fn of(b: &BuildRow) -> Self {
        let fair = b.fair.as_deref().and_then(|s| serde_json::from_str::<Value>(s).ok()).unwrap_or(Value::Null);
        OldTest { current: fair["oldTest"] == json!(true), until: fair["oldTestUntil"].as_str().map(String::from), fps: fair["oldTestFps"].as_f64() }
    }

    /// Whether the newest row is an old-test result, which gives no score or rank. An editor's own numbers count.
    fn unscored(&self, newest: &SnapRow) -> bool {
        self.current && newest.source != "editor"
    }

    /// Whether a history row is an old-test result: kept and shown, never compared with a fair-test score.
    pub(crate) fn row(&self, s: &SnapRow) -> bool {
        s.source != "editor"
            && (self.current
                || self.until.as_deref().is_some_and(|u| s.recorded_at.as_str() < u || (s.recorded_at == u && self.fps.is_some() && s.fps == self.fps))
                || s.added_at.as_deref().is_some_and(|a| a < FAIR_TEST_FROM)
                // A BuildWatch commit: the old bench reports. The reason text does not tell, new builds get it too.
                || s.source_ref.is_some())
    }
}

/// The day every build was rescored with the fair test.
const FAIR_TEST_FROM: &str = "2026-12-11";

fn bench_json(b: &BenchRow) -> Value {
    let mut v = serde_json::to_value(b).unwrap();
    v["detail"] = serde_json::from_str(&b.detail).unwrap_or(Value::Null);
    let frames = b.total_frames.unwrap_or(0);
    v["sample"] = json!(if frames >= score::MIN_FRAMES_FOR_PACING { "full" } else if frames > 0 { "small" } else { "none" });
    v["referenceRig"] = json!(b.gpu.as_deref().map(|g| g.contains(score::REFERENCE_GPU)).unwrap_or(false));
    v
}

/// The FPS tags under a build's name, from the numbers its score uses.
fn fps_tags(on: &[cards::OnConsole; 2]) -> Value {
    json!(on.iter().map(|c| {
        let from = if c.estimated {
            "worked out from the other console or an average: no usable run of its own yet".to_string()
        } else {
            format!("from fair runs on {}{}", c.gpus.join(", "), c.version.as_deref().map(|v| format!(" ({v})")).unwrap_or_default())
        };
        json!({ "console": c.console, "fps": (c.fps.avg * 10.0).round() / 10.0, "ours": false, "averaged": !c.estimated, "estimated": c.estimated,
            "note": format!("{}{}: average {:.1}, median {:.1}, 1% low {:.1} FPS, {from}.", if c.estimated { "\u{2248} " } else { "" }, cards::reference(), c.fps.avg, c.fps.median, c.fps.low1) })
    }).collect::<Vec<_>>())
}

pub(crate) struct World {
    pub(crate) builds: Vec<BuildRow>,
    pub(crate) snaps: HashMap<String, Vec<SnapRow>>,
    pub(crate) bench: HashMap<String, BenchRow>,
    pub(crate) repos: HashMap<String, RepoRow>,
    pub(crate) stats: HashMap<String, StatRow>,
    pub(crate) last_event: HashMap<String, String>,
    pub(crate) events_7d: HashMap<String, i64>,
    pub(crate) images: HashMap<String, i64>,
}

pub(crate) async fn load_world(pool: &SqlitePool) -> Result<World, sqlx::Error> {
    // Without the builds that fail gate 0: they are on no page, list or count.
    let mut builds: Vec<BuildRow> = sqlx::query_as("SELECT * FROM listed_builds").fetch_all(pool).await?;
    let mut snaps: HashMap<String, Vec<SnapRow>> = HashMap::new();
    for s in sqlx::query_as::<_, SnapRow>("SELECT * FROM snapshots ORDER BY recorded_at, id").fetch_all(pool).await? {
        snaps.entry(s.build_id.clone()).or_default().push(s);
    }
    for list in snaps.values_mut() {
        // An update that leaves the FPS as it was keeps the runs it came from.
        for i in 1..list.len() {
            if list[i].console_runs.is_none() && (list[i].fps.is_none() || list[i].fps == list[i - 1].fps) {
                list[i].console_runs = list[i - 1].console_runs.clone();
            }
        }
    }
    for b in &mut builds {
        if let Some(on) = snaps.get(&b.id).and_then(|h| h.last()).filter(|s| !OldTest::of(b).unscored(s)).and_then(SnapRow::consoles) {
            b.console_fps = Some(fps_tags(&on).to_string());
        }
        let Some(mut fair) = b.fair.as_deref().and_then(|s| serde_json::from_str::<Value>(s).ok()).filter(|f| f["integrity"]["v4"].is_object()) else { continue };
        let old = OldTest::of(b);
        let delta = gates::apply(&mut fair);
        b.fair = Some(fair.to_string());
        // Every fair-test row, so a build's history is scored by one rule. Old-test rows and an editor's own numbers stand.
        for s in snaps.get_mut(&b.id).into_iter().flatten().filter(|s| s.source != "editor" && !old.row(s)) {
            s.graphics = s.graphics.map(|g| (g + delta).clamp(0.0, 100.0));
        }
    }
    let bench = sqlx::query_as::<_, BenchRow>(
        // Newest benchmark per build that has not been retired (benchmark_retirements).
        "SELECT * FROM benchmarks b WHERE id = (SELECT id FROM benchmarks WHERE build_id=b.build_id
           AND id NOT IN (SELECT benchmark_id FROM benchmark_retirements) ORDER BY recorded_at DESC, id DESC LIMIT 1)",
    ).fetch_all(pool).await?.into_iter().map(|b| {
        b.parsed();
        (b.build_id.clone(), b)
    }).collect();
    let repos = sqlx::query_as::<_, RepoRow>("SELECT * FROM repos").fetch_all(pool).await?
        .into_iter().filter_map(|r| Some((r.build_id.clone()?, r))).collect();
    let stats = sqlx::query_as::<_, StatRow>(
        "SELECT repo_key, observed_at, stars, forks, open_issues, watchers, pushed_at FROM repo_stats s
         WHERE observed_at = (SELECT MAX(observed_at) FROM repo_stats WHERE repo_key = s.repo_key)",
    ).fetch_all(pool).await?.into_iter().map(|s| (s.repo_key.clone(), s)).collect();
    let last_event = sqlx::query_as::<_, (String, String)>("SELECT repo_key, MAX(created_at) FROM events WHERE baseline=0 GROUP BY repo_key")
        .fetch_all(pool).await?.into_iter().collect();
    let week_ago = (Utc::now() - chrono::Duration::days(7)).to_rfc3339_opts(chrono::SecondsFormat::Secs, true);
    let events_7d = sqlx::query_as::<_, (String, i64)>("SELECT repo_key, COUNT(*) FROM events WHERE baseline=0 AND created_at >= ? GROUP BY repo_key")
        .bind(week_ago).fetch_all(pool).await?.into_iter().collect();
    let images = sqlx::query_as::<_, (String, i64)>("SELECT build_id, COUNT(*) FROM images GROUP BY build_id")
        .fetch_all(pool).await?.into_iter().collect();
    Ok(World { builds, snaps, bench, repos, stats, last_event, events_7d, images })
}

fn summary(w: &World, b: &BuildRow) -> Value {
    let hist = w.snaps.get(&b.id).map(|v| v.as_slice()).unwrap_or(&[]);
    let cur = hist.last();
    let bench = w.bench.get(&b.id);
    let old = OldTest::of(b);
    let unscored = cur.is_some_and(|s| old.unscored(s));
    let mut sc = cur.map(|s| if unscored { score::unscored() } else { score::compute(&inputs(s, bench)) });
    // A fair run replaced the FPS, but the fidelity rating is still the old test's: say so.
    if cur.is_some_and(|s| s.source != "editor") && b.fair.as_deref().is_some_and(|f| f.contains("old graphics rating kept")) {
        for p in sc.iter_mut().flat_map(|s| s.parts.iter_mut()).filter(|p| p.key == "graphics") {
            p.note = p.note.replace("fidelity in the fair test", "fidelity rating from the old test, kept until it is rated again");
        }
    }
    // Change in the derived score since the last snapshot that moved it.
    let mut delta: Option<i64> = None;
    if let (Some(sc), Some(_)) = (&sc, cur) {
        for prev in hist.iter().rev().skip(1).take_while(|s| !old.row(s) && s.consoles().is_some() == cur.is_some_and(|c| c.consoles().is_some())) {
            let p = score::compute(&inputs(prev, bench));
            if p.value != sc.value {
                delta = match (sc.value, p.value) { (Some(a), Some(b)) => Some(a - b), _ => None };
                break;
            }
        }
    }
    let repo = w.repos.get(&b.id);
    let vendors: Value = serde_json::from_str(&b.vendors).unwrap_or(json!([]));
    json!({
        "id": b.id, "name": b.name, "author": b.author, "avatarUrl": b.avatar_url,
        "vendors": vendors, "os": b.os, "summary": b.summary,
        "status": cur.map(|s| s.status.clone()), "verified": cur.map(|s| s.verified).unwrap_or(false),
        "reportedScore": cur.and_then(|s| s.reported_score),
        "metrics": cur.filter(|_| !unscored).map(|s| json!({"fps": s.consoles().map(|c| (c[0].fps.avg * 10.0).round() / 10.0).or(s.fps), "stability": s.stability, "graphics": s.graphics, "story": s.story})),
        "score": sc, "scoreDelta": delta,
        // What the old test gave a build that has no fair run yet: history, never ranked.
        "oldTestScore": cur.filter(|_| unscored).and_then(|s| score::compute(&inputs(s, bench)).value),
        "benchmark": bench.filter(|b| scored(b) || fair_run(b)).map(|b| json!({"gpu": b.gpu, "avgFps": b.avg_fps, "totalFrames": b.total_frames, "referenceRig": b.gpu.as_deref().map(|g| g.contains(score::REFERENCE_GPU)).unwrap_or(false)})),
        "lowEnd": b.low_end_rank.map(|r| json!({"rank": r, "score": b.low_end_score})),
        "renderRes": b.render_res,
        "consoleFps": b.console_fps.as_deref().and_then(|s| serde_json::from_str::<Value>(s).ok()),
        "fair": b.fair.as_deref().and_then(|s| serde_json::from_str::<Value>(s).ok()),
        "repo": repo.map(|r| json!({
            "key": r.key, "kind": r.kind, "host": r.host, "webUrl": r.web_url, "untrackedReason": r.untracked_reason,
            "unavailableStatus": r.unavailable_status, "lastCheckedAt": r.last_checked_at,
            "lastEventAt": w.last_event.get(&r.key), "eventsLast7d": w.events_7d.get(&r.key).copied().unwrap_or(0),
            "stars": w.stats.get(&r.key).and_then(|s| s.stars), "forks": w.stats.get(&r.key).and_then(|s| s.forks),
            "pushedAt": w.stats.get(&r.key).and_then(|s| s.pushed_at.clone()),
        })),
        "repoUrl": b.repo_url, "releasesUrl": b.releases_url, "repoHost": b.repo_host,
        "imageCount": w.images.get(&b.id).copied().unwrap_or(0),
        "updatedAt": b.updated_at, "createdAt": b.created_at, "removedAt": b.removed_at, "removedNote": b.removed_note,
    })
}

pub(crate) fn ranked(w: &World, include_removed: bool) -> Vec<Value> {
    let mut list: Vec<Value> = w.builds.iter().filter(|b| include_removed || b.removed_at.is_none()).map(|b| summary(w, b)).collect();
    list.sort_by(|a, b| {
        let key = |v: &Value| (v["removedAt"].is_null(), v["score"]["value"].as_i64().unwrap_or(-1), (v["score"]["coverage"].as_f64().unwrap_or(0.0) * 100.0) as i64);
        let exact = |v: &Value| v["score"]["exact"].as_f64().unwrap_or(-1.0);
        key(b).cmp(&key(a)).then_with(|| exact(b).total_cmp(&exact(a))).then_with(|| a["name"].as_str().cmp(&b["name"].as_str()))
    });
    let mut rank = 0;
    for v in list.iter_mut() {
        if v["removedAt"].is_null() && v["score"]["value"].is_i64() && gates::can_rank(&v["fair"]) {
            rank += 1;
            v["rank"] = json!(rank);
        }
    }
    list
}

// ---------------------------------------------------------------- handlers

#[derive(Deserialize)]
struct ListQuery {
    #[serde(default)]
    removed: Option<bool>,
}

async fn list_builds(State(st): State<AppState>, Query(q): Query<ListQuery>) -> Result<Response, ApiError> {
    let removed = q.removed.unwrap_or(false);
    let body = st.cache.get_or_compute(&format!("builds:{removed}"), || async {
        let w = load_world(&st.pool).await?;
        Ok(json!({ "builds": ranked(&w, removed) }))
    }).await?;
    Ok(cached_json(body))
}

async fn sync_state(pool: &SqlitePool, tracker_enabled: bool, poll_secs: u64) -> Result<Value, sqlx::Error> {
    let last: Option<(String, Option<String>, i64, i64, String)> = sqlx::query_as(
        "SELECT started_at, finished_at, repos_checked, events_added, errors FROM tracker_runs WHERE finished_at IS NOT NULL ORDER BY id DESC LIMIT 1",
    ).fetch_optional(pool).await?;
    let (tracked, untracked): (i64, i64) = sqlx::query_as(
        "SELECT SUM(kind != 'untracked'), SUM(kind = 'untracked') FROM repos r JOIN listed_builds b ON b.id = r.build_id WHERE b.removed_at IS NULL",
    ).fetch_one(pool).await?;
    let seeded: Option<(String,)> = sqlx::query_as("SELECT value FROM meta WHERE key='seeded_from'").fetch_optional(pool).await?;
    Ok(json!({
        "enabled": tracker_enabled,
        "intervalSeconds": poll_secs,
        "lastRun": last.map(|(s, f, c, a, e)| json!({"startedAt": s, "finishedAt": f, "reposChecked": c, "eventsAdded": a,
            "errors": serde_json::from_str::<Value>(&e).unwrap_or(json!([]))})),
        "trackedRepos": tracked, "untrackedRepos": untracked,
        "seededFrom": seeded.map(|s| s.0),
    }))
}

async fn overview(State(st): State<AppState>) -> Result<Response, ApiError> {
    let body = st.cache.get_or_compute("overview", || overview_value(&st.pool, st.tracker_enabled, st.poll_secs)).await?;
    Ok(cached_json(body))
}

// overview_value here,,,
pub(crate) async fn overview_value(pool: &SqlitePool, tracker_enabled: bool, poll_secs: u64) -> Result<Value, sqlx::Error> {
    let w = load_world(pool).await?;
    let builds = ranked(&w, false);
    let best = |vendor: &str| {
        builds.iter().filter(|b| b["verified"] == json!(true) && b["rank"].is_i64() && b["vendors"].as_array().map(|a| a.contains(&json!(vendor))).unwrap_or(false))
            .max_by_key(|b| b["score"]["value"].as_i64().unwrap_or(-1))
            .map(|b| json!({"id": b["id"], "name": b["name"], "score": b["score"]["value"]}))
    };
    let count = |f: &dyn Fn(&Value) -> bool| builds.iter().filter(|b| f(b)).count();
    let week_ago = (Utc::now() - chrono::Duration::days(7)).to_rfc3339_opts(chrono::SecondsFormat::Secs, true);
    let (events_7d,): (i64,) = sqlx::query_as(AssertSqlSafe(format!("SELECT COUNT(*) FROM events WHERE baseline=0 AND created_at >= ? AND {LISTED_EVENTS}"))).bind(&week_ago).fetch_one(pool).await?;
    let (active_7d,): (i64,) = sqlx::query_as(AssertSqlSafe(format!("SELECT COUNT(DISTINCT repo_key) FROM events WHERE baseline=0 AND created_at >= ? AND {LISTED_EVENTS}"))).bind(&week_ago).fetch_one(pool).await?;
    let recent = sqlx::query_as::<_, EventRow>(AssertSqlSafe(format!("{EVENT_SELECT} WHERE e.baseline=0 ORDER BY e.created_at DESC LIMIT 8"))).fetch_all(pool).await?;
    let (retired,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM listed_builds WHERE removed_at IS NOT NULL").fetch_one(pool).await?;
    // When a score last changed on the site: a sync that changed one, or a newer row (an editor's).
    let (scores_at,): (Option<String>,) = sqlx::query_as(
        "SELECT MAX(at) FROM (SELECT value at FROM meta WHERE key='scores_at'
            UNION ALL SELECT COALESCE(added_at, recorded_at) FROM snapshots UNION ALL SELECT COALESCE(added_at, recorded_at) FROM benchmarks)",
    ).fetch_one(pool).await?;
    Ok(json!({
        "scoresUpdatedAt": scores_at,
        "counts": {
            "builds": builds.len(),
            "verified": count(&|b| b["verified"] == json!(true)),
            "estimated": count(&|b| b["verified"] == json!(false)),
            "benchmarked": count(&|b| !b["benchmark"].is_null()),
            "highConfidence": count(&|b| b["score"]["confidence"] == json!("high")),
            "retired": retired,
            "eventsLast7d": events_7d,
            "reposActiveLast7d": active_7d,
        },
        "bestVerified": { "nvidia": best("nvidia"), "amd": best("amd") },
        "progress": crate::progress::daily(pool, &w).await?,
        "builds": builds,
        "recentActivity": recent,
        "sync": sync_state(pool, tracker_enabled, poll_secs).await?,
    }))
}

async fn build_detail(State(st): State<AppState>, Path(id): Path<String>) -> ApiResult<Value> {
    let w = load_world(&st.pool).await?;
    let all = ranked(&w, true);
    let Some(mut s) = all.into_iter().find(|b| b["id"] == json!(id)) else {
        return Err(ApiError(StatusCode::NOT_FOUND, format!("No build called \"{id}\". Check the link or pick one from the list.")));
    };
    let b = w.builds.iter().find(|b| b.id == id).unwrap();
    let bench = w.bench.get(&id);
    let old = OldTest::of(b);
    let history: Vec<Value> = w.snaps.get(&id).into_iter().flatten().map(|sn| {
        let mut v = serde_json::to_value(sn).unwrap();
        v["derivedScore"] = json!(score::compute(&inputs(sn, bench)).value);
        v["oldTest"] = json!(old.row(sn));
        v
    }).collect();
    let benchmarks: Vec<BenchRow> = sqlx::query_as("SELECT * FROM benchmarks WHERE build_id=? AND id NOT IN (SELECT benchmark_id FROM benchmark_retirements) ORDER BY recorded_at DESC, id DESC").bind(&id).fetch_all(&st.pool).await?;
    let images: Vec<(String, Option<String>)> = sqlx::query_as("SELECT url, caption FROM images WHERE build_id=? ORDER BY position").bind(&id).fetch_all(&st.pool).await?;
    let repo_key = w.repos.get(&id).map(|r| r.key.clone());
    let (repo, stats, events) = if let Some(k) = &repo_key {
        let stats: Vec<StatRow> = sqlx::query_as("SELECT repo_key, observed_at, stars, forks, open_issues, watchers, pushed_at FROM repo_stats WHERE repo_key=? ORDER BY observed_at").bind(k).fetch_all(&st.pool).await?;
        let events: Vec<EventRow> = sqlx::query_as(AssertSqlSafe(format!("{EVENT_SELECT} WHERE e.repo_key=? AND e.baseline=0 ORDER BY e.created_at DESC LIMIT 100"))).bind(k).fetch_all(&st.pool).await?;
        (w.repos.get(&id).cloned(), stats, events)
    } else { (None, vec![], vec![]) };
    s["details"] = json!(b.details);
    s["pros"] = serde_json::from_str(&b.pros).unwrap_or(json!([]));
    s["cons"] = serde_json::from_str(&b.cons).unwrap_or(json!([]));
    s["history"] = json!(history);
    s["benchmarks"] = json!(benchmarks.iter().map(bench_json).collect::<Vec<_>>());
    s["images"] = json!(images.into_iter().map(|(u, c)| json!({"url": u, "caption": c})).collect::<Vec<_>>());
    s["repoDetail"] = json!(repo);
    s["repoStats"] = json!(stats);
    s["events"] = json!(events);
    crate::bot_publish::add_to_detail(&st.pool, &id, &mut s).await?;
    Ok(Json(s))
}

#[derive(Deserialize)]
struct ActivityQuery {
    build: Option<String>,
    kind: Option<String>,
    before: Option<String>,
    #[serde(rename = "beforeId")]
    before_id: Option<String>,
    limit: Option<i64>,
}

/// One page of the feed, newest first, and whether older events remain. Shared by /api/activity and /api/v1/activity.
/// `before` alone skips events that share its timestamp; with `before_id` (the last event's id) none are skipped.
/// The `tag` kind is every tag once, with or without a release: its newest row, named after the tag.
pub(crate) async fn event_page(
    pool: &SqlitePool,
    build: Option<&str>,
    kind: Option<&str>,
    before: Option<&str>,
    before_id: Option<&str>,
    limit: i64,
) -> Result<(Vec<EventRow>, bool), sqlx::Error> {
    let mut sql = format!("{EVENT_SELECT} WHERE e.baseline=0");
    if build.is_some() { sql.push_str(" AND r.build_id = ?"); }
    let tags = kind == Some("tag");
    if tags {
        sql.push_str(" AND e.tag IS NOT NULL AND NOT EXISTS (SELECT 1 FROM events x WHERE x.repo_key = e.repo_key AND x.tag = e.tag
            AND x.baseline = 0 AND (x.created_at, x.id) > (e.created_at, e.id))");
    } else if kind.is_some() {
        sql.push_str(" AND e.kind = ?");
    }
    match (before, before_id) {
        (Some(_), Some(_)) => sql.push_str(" AND (e.created_at < ? OR (e.created_at = ? AND e.id < ?))"),
        (Some(_), None) => sql.push_str(" AND e.created_at < ?"),
        _ => {}
    }
    sql.push_str(" ORDER BY e.created_at DESC, e.id DESC LIMIT ?");
    let mut query = sqlx::query_as::<_, EventRow>(AssertSqlSafe(sql));
    if let Some(b) = build { query = query.bind(b); }
    if let Some(k) = kind.filter(|_| !tags) { query = query.bind(k); }
    if let Some(b) = before {
        query = query.bind(b);
        if let Some(id) = before_id { query = query.bind(b).bind(id); }
    }
    let mut events = query.bind(limit + 1).fetch_all(pool).await?;
    let more = events.len() as i64 > limit;
    events.truncate(limit as usize);
    if tags {
        for e in &mut events {
            if let Some(tag) = e.tag.take() {
                e.kind = "tag".into();
                e.title = tag;
            }
        }
    }
    Ok((events, more))
}

async fn activity(State(st): State<AppState>, Query(q): Query<ActivityQuery>) -> ApiResult<Value> {
    let limit = q.limit.unwrap_or(50).clamp(1, 200);
    let (events, more) = event_page(&st.pool, q.build.as_deref(), q.kind.as_deref(), q.before.as_deref(), q.before_id.as_deref(), limit).await?;
    let names: HashMap<String, (String, bool)> = sqlx::query_as::<_, (String, String, bool)>("SELECT id, name, removed_at IS NOT NULL FROM listed_builds")
        .fetch_all(&st.pool).await?.into_iter().map(|(i, n, r)| (i, (n, r))).collect();
    let mut repos: Vec<Value> = sqlx::query_as::<_, RepoRow>("SELECT r.* FROM repos r JOIN listed_builds b ON b.id = r.build_id ORDER BY b.removed_at IS NOT NULL, LOWER(b.name)")
        .fetch_all(&st.pool).await?.into_iter().map(|r| serde_json::to_value(r).unwrap()).collect();
    for r in repos.iter_mut() {
        if let Some((n, retired)) = r["buildId"].as_str().and_then(|id| names.get(id)) {
            r["buildName"] = json!(n);
            r["retired"] = json!(retired);
        }
    }
    Ok(Json(json!({
        "events": events,
        "nextBefore": if more { events.last().map(|e| e.created_at.clone()) } else { None },
        "nextBeforeId": if more { events.last().map(|e| e.id.clone()) } else { None },
        "repos": repos,
        "sync": sync_state(&st.pool, st.tracker_enabled, st.poll_secs).await?,
    })))
}

async fn method(State(st): State<AppState>) -> ApiResult<Value> {
    let data: Value = serde_json::from_str(crate::seed::BUILDWATCH_JSON)?;
    Ok(Json(json!({
        "weights": score::WEIGHTS,
        "targetFps": score::TARGET_FPS,
        "minFramesForPacing": score::MIN_FRAMES_FOR_PACING,
        "referenceGpu": score::REFERENCE_GPU,
        "confidence": {
            "high": "Verified by a tester, frame-time log with at least 1,000 frames, and 90% or more of the weight measured.",
            "medium": "Verified by a tester and at least 65% of the weight measured.",
            "low": "Estimated, or too little measured to lean on.",
        },
        "minimumCoverage": 0.5,
        "testRigs": { "primary": data["siteConstants"]["testRigPrimary"], "lowEnd": data["siteConstants"]["testRigLowEnd"] },
        "importedFrom": data["source"],
        "sync": sync_state(&st.pool, st.tracker_enabled, st.poll_secs).await?,
    })))
}

async fn estimator() -> Response {
    (
        [(axum::http::header::CONTENT_TYPE, "application/json")],
        include_str!("../../research/buildwatch/estimator-model.json"),
    ).into_response()
}

// ---------------------------------------------------------------- editor

pub(crate) fn check_editor(st: &AppState, h: &HeaderMap) -> Result<(), ApiError> {
    let Some(token) = &st.editor_token else {
        return Err(ApiError(StatusCode::FORBIDDEN, "Editing is turned off. Set EDITOR_TOKEN on the server to turn it on.".into()));
    };
    let given = h.get("authorization").and_then(|v| v.to_str().ok()).and_then(|v| v.strip_prefix("Bearer "));
    if given != Some(token.as_str()) {
        return Err(ApiError(StatusCode::UNAUTHORIZED, "That editor token is not right. Check it and try again.".into()));
    }
    Ok(())
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct NewSnapshot {
    editor: String,
    reason: String,
    status: String,
    verified: bool,
    reported_score: Option<i64>,
    fps: Option<f64>,
    stability: Option<f64>,
    graphics: Option<f64>,
    story: Option<f64>,
}

const STATUSES: [&str; 6] = ["Playable", "In-Game", "Private", "Boots", "Menus", "Not Booting"];

async fn add_snapshot(State(st): State<AppState>, h: HeaderMap, Path(id): Path<String>, Json(n): Json<NewSnapshot>) -> ApiResult<Value> {
    check_editor(&st, &h)?;
    if n.reason.trim().len() < 8 {
        return Err(ApiError(StatusCode::BAD_REQUEST, "Say why the numbers changed, in a sentence. Every change is shown in the build's history.".into()));
    }
    if !STATUSES.contains(&n.status.as_str()) {
        return Err(ApiError(StatusCode::BAD_REQUEST, format!("Status must be one of: {}.", STATUSES.join(", "))));
    }
    for v in [n.stability, n.graphics, n.story].into_iter().flatten() {
        if !(0.0..=100.0).contains(&v) {
            return Err(ApiError(StatusCode::BAD_REQUEST, "Stability, graphics and story are percentages from 0 to 100.".into()));
        }
    }
    let exists: Option<(String,)> = sqlx::query_as("SELECT id FROM builds WHERE id=?").bind(&id).fetch_optional(&st.pool).await?;
    if exists.is_none() {
        return Err(ApiError(StatusCode::NOT_FOUND, format!("No build called \"{id}\".")));
    }
    let now = Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Secs, true);
    let r = sqlx::query(
        "INSERT INTO snapshots (build_id,recorded_at,source,editor,reason,reported_score,status,verified,fps,stability,graphics,story) VALUES (?,?,'editor',?,?,?,?,?,?,?,?,?)",
    )
    .bind(&id).bind(&now).bind(n.editor.trim()).bind(n.reason.trim()).bind(n.reported_score).bind(&n.status).bind(n.verified as i64)
    .bind(n.fps).bind(n.stability).bind(n.graphics).bind(n.story)
    .execute(&st.pool).await?;
    sqlx::query("UPDATE builds SET updated_at=? WHERE id=?").bind(&now).bind(&id).execute(&st.pool).await?;
    Ok(Json(json!({ "id": r.last_insert_rowid(), "recordedAt": now })))
}

async fn sync_now(State(st): State<AppState>, h: HeaderMap) -> ApiResult<Value> {
    check_editor(&st, &h)?;
    let t = st.tracker.clone();
    tokio::spawn(async move {
        if let Err(e) = t.run_once().await {
            tracing::warn!("manual sync failed: {e:#}");
        }
    });
    Ok(Json(json!({ "started": true })))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn event_pages_keep_events_that_share_a_timestamp() {
        let pool = sqlx::sqlite::SqlitePoolOptions::new().max_connections(1).idle_timeout(None).max_lifetime(None)
            .connect("sqlite::memory:").await.unwrap();
        sqlx::migrate!("./migrations").run(&pool).await.unwrap();
        crate::seed::seed_if_empty(&pool).await.unwrap();
        sqlx::query("DELETE FROM events").execute(&pool).await.unwrap();
        let repo: String = sqlx::query_scalar("SELECT key FROM repos LIMIT 1").fetch_one(&pool).await.unwrap();
        for i in 0..7 {
            sqlx::query("INSERT INTO events (id,repo_key,kind,title,created_at,seen_at,baseline) VALUES (?,?,'commit','t','2026-12-20T00:00:00Z','2026-12-20T00:00:00Z',0)")
                .bind(format!("e{i}")).bind(&repo).execute(&pool).await.unwrap();
        }
        let (mut seen, mut cursor) = (vec![], None::<(String, String)>);
        loop {
            let (at, id) = (cursor.as_ref().map(|c| c.0.as_str()), cursor.as_ref().map(|c| c.1.as_str()));
            let (events, more) = event_page(&pool, None, Some("commit"), at, id, 3).await.unwrap();
            seen.extend(events.iter().map(|e| e.id.clone()));
            if !more { break; }
            cursor = events.last().map(|e| (e.created_at.clone(), e.id.clone()));
        }
        assert_eq!(seen, ["e6", "e5", "e4", "e3", "e2", "e1", "e0"]);
        // Clients that only send `before` keep the old meaning.
        let (events, _) = event_page(&pool, None, None, Some("2026-12-20T00:00:00Z"), None, 3).await.unwrap();
        assert!(events.is_empty());
    }

    /// A release's tag is in the Tags list under its own name, and each tag is there once, as its newest row.
    #[tokio::test]
    async fn tags_include_those_with_a_release() {
        let pool = seeded().await;
        sqlx::query("DELETE FROM events").execute(&pool).await.unwrap();
        let repo: String = sqlx::query_scalar("SELECT key FROM repos WHERE build_id='vicious'").fetch_one(&pool).await.unwrap();
        for (id, kind, title, tag, day) in [
            ("a", "release", "Old 1.0", Some("v1.0"), 1), ("b", "tag", "v1.0", Some("v1.0"), 2), ("c", "tag", "v2.0", Some("v2.0"), 3),
            ("d", "release", "Cycle 2.0", Some("v2.0"), 4), ("e", "release", "Cycle 3.0", Some("v3.0"), 5), ("f", "commit", "Fix", None, 6),
        ] {
            sqlx::query("INSERT INTO events (id,repo_key,kind,title,tag,created_at,seen_at,baseline) VALUES (?,?,?,?,?,?,'2026-12-20T00:00:00Z',0)")
                .bind(id).bind(&repo).bind(kind).bind(title).bind(tag).bind(format!("2026-12-0{day}T00:00:00Z")).execute(&pool).await.unwrap();
        }
        let list = async |kind| event_page(&pool, Some("vicious"), kind, None, None, 50).await.unwrap().0.into_iter().map(|e| format!("{} {} {}", e.id, e.kind, e.title)).collect::<Vec<_>>();
        assert_eq!(list(Some("tag")).await, ["e tag v3.0", "d tag v2.0", "b tag v1.0"]);
        assert_eq!(list(Some("release")).await, ["e release Cycle 3.0", "d release Cycle 2.0", "a release Old 1.0"]);
        assert_eq!(list(None).await, ["f commit Fix", "e release Cycle 3.0", "d release Cycle 2.0", "c tag v2.0", "b tag v1.0", "a release Old 1.0"]);
        // Paging through the mixed list loses nothing.
        let (first, more) = event_page(&pool, None, Some("tag"), None, None, 1).await.unwrap();
        let (rest, _) = event_page(&pool, None, Some("tag"), Some(&first[0].created_at), Some(&first[0].id), 5).await.unwrap();
        assert!(more && rest.len() == 2);
    }

    #[tokio::test]
    async fn old_test_results_are_history_only() {
        let pool = seeded().await;
        let w = load_world(&pool).await.unwrap();
        let list = ranked(&w, false);
        let get = |id: &str| list.iter().find(|b| b["id"] == json!(id)).unwrap();
        let unscored: Vec<&Value> = list.iter().filter(|b| b["fair"]["oldTest"] == json!(true)).collect();
        assert_eq!(unscored.len(), 2);
        for b in unscored {
            assert!(b["score"]["value"].is_null() && b["rank"].is_null() && b["metrics"].is_null() && b["consoleFps"].is_null(), "{}", b["id"]);
            assert!(b["oldTestScore"].is_i64(), "{}", b["id"]);
            assert!(!w.snaps[b["id"].as_str().unwrap()].is_empty());
        }
        // No build is scored from an old frame rate any more.
        assert!(list.iter().all(|b| b["score"]["value"].is_null() || !b["fair"]["basis"].as_str().unwrap_or("").starts_with("old FPS")));
        // Rescored from a fair run: no change is shown against the old test, whose row stays in the history.
        let d = get("darner");
        assert!(d["score"]["value"].is_i64() && d["scoreDelta"].is_null() && d["oldTestScore"].is_null());
        let note = |b: &Value| b["score"]["parts"].as_array().unwrap().iter().find(|p| p["key"] == json!("graphics")).unwrap()["note"].as_str().unwrap().to_string();
        assert!(note(d).contains("from the old test") && note(get("bedrock")).contains("in the fair test"));
        let old = OldTest::of(w.builds.iter().find(|b| b.id == "darner").unwrap());
        let rows = &w.snaps["darner"];
        assert!(!old.row(rows.last().unwrap()) && rows[..rows.len() - 1].iter().all(|s| old.row(s)));
        // A scored build's newest row is never an old-test one.
        for b in w.builds.iter().filter(|b| b.removed_at.is_none() && get(&b.id)["score"]["value"].is_i64()) {
            assert!(!OldTest::of(b).row(w.snaps[&b.id].last().unwrap()), "{}", b.id);
        }
        // Every failed gate has its v4 cost listed, and no old gate points are left beside it.
        let mut failed = 0;
        for b in &list {
            let v4 = &b["fair"]["integrity"]["v4"];
            let points: Vec<&str> = b["fair"]["points"].as_array().into_iter().flatten().filter_map(Value::as_str).collect();
            for (gate, cost) in [("g1", 9), ("g2", 9), ("g3", 6), ("g4", 6), ("g5", 6)] {
                if v4["gates"][gate] == json!("fail") {
                    let name = gate.to_uppercase();
                    assert!(points.iter().any(|p| p.starts_with(&format!("Integrity v4: -{cost} ")) && p.contains(&name)), "{} {gate}", b["id"]);
                    assert!(!points.iter().any(|p| p.starts_with("Integrity: ") && p.contains(&name)), "{} {gate}", b["id"]);
                    failed += 1;
                }
            }
        }
        assert!(failed > 60, "{failed}");
        // An editor's own numbers score a build again.
        sqlx::query("INSERT INTO snapshots (build_id,recorded_at,source,editor,reason,status,verified,fps,stability,graphics) VALUES ('leila','2027-01-02T00:00:00Z','editor','e','fair run','Playable',1,20,80,80)")
            .execute(&pool).await.unwrap();
        let w = load_world(&pool).await.unwrap();
        assert!(ranked(&w, false).iter().any(|b| b["id"] == json!("leila") && b["score"]["value"].is_i64() && b["rank"].is_i64()));
    }

    /// A build that fails gate 0 is on no page, list, count or feed, its rows stay, and it is back when the verdict changes.
    #[tokio::test]
    async fn gate_0_takes_a_build_off_the_site() {
        let pool = seeded().await;
        let mut data: Value = serde_json::from_str(crate::seed::BUILDWATCH_JSON).unwrap();
        let fails = |p: &Value| p["fair"]["integrity"]["v4"]["gates"]["g0"] == json!("fail");
        let off: Vec<String> = data["projects"].as_array().unwrap().iter().filter(|p| fails(p)).map(|p| p["id"].as_str().unwrap().into()).collect();
        assert!(off.len() > 5);
        let count = async |sql: &'static str| sqlx::query_scalar::<_, i64>(sql).fetch_one(&pool).await.unwrap();
        assert_eq!(count("SELECT COUNT(*) FROM builds WHERE id IN ('shadder','larpcity')").await, 2);
        assert!(count("SELECT COUNT(*) FROM snapshots WHERE build_id='shadder'").await > 0);
        sqlx::query("INSERT INTO events (id,repo_key,kind,title,created_at,seen_at,baseline) SELECT 'e-'||build_id,key,'push','t','2099-01-01T00:00:00Z','2099-01-01T00:00:00Z',0 FROM repos WHERE build_id IN ('shadder','darner')")
            .execute(&pool).await.unwrap();
        let (events, _) = event_page(&pool, None, None, None, None, 100).await.unwrap();
        assert!(events.iter().any(|e| e.id == "e-darner") && !events.iter().any(|e| e.id == "e-shadder"));
        assert!(event_page(&pool, Some("shadder"), None, None, None, 100).await.unwrap().0.is_empty());
        let w = load_world(&pool).await.unwrap();
        let all = ranked(&w, true);
        assert!(off.iter().all(|id| !all.iter().any(|b| b["id"] == json!(id))));
        let o = overview_value(&pool, false, 60).await.unwrap();
        let text = o.to_string();
        assert!(off.iter().all(|id| !text.contains(&format!("\"{id}\""))));
        assert_eq!(o["counts"]["eventsLast7d"], json!(1));
        // Checked and passed since its source opened: ranked.
        let sea = all.iter().find(|b| b["id"] == json!("oceandrive")).unwrap();
        assert!(sea["score"]["value"].is_i64() && sea["rank"].is_i64());
        // A later check lets it back in, with its history; another build leaves by the same file.
        for p in data["projects"].as_array_mut().unwrap() {
            if p["id"] == json!("shadder") { p["fair"]["integrity"]["v4"]["gates"]["g0"] = json!("pass"); }
            if p["id"] == json!("darner") { p["fair"]["integrity"]["v4"]["gates"]["g0"] = json!("fail"); }
            if p["id"] == json!("oceandrive") { p["fair"]["integrity"]["v4"]["gates"]["g0"] = json!("unverified"); }
        }
        crate::seed::sync(&pool, &data.to_string()).await.unwrap();
        let w = load_world(&pool).await.unwrap();
        let all = ranked(&w, true);
        // A build whose source cannot be checked: listed, without a rank.
        let sea = all.iter().find(|b| b["id"] == json!("oceandrive")).unwrap();
        assert!(sea["score"]["value"].is_i64() && sea["rank"].is_null());
        assert!(all.iter().any(|b| b["id"] == json!("shadder")) && !all.iter().any(|b| b["id"] == json!("darner")));
    }

    /// The FPS tags are RTX 5070 Ti figures: one made only from runs on that card is their plain average.
    #[test]
    fn fps_tags_are_for_the_rtx_5070_ti() {
        let data: Value = serde_json::from_str(include_str!("../../research/buildwatch/builds.json")).unwrap();
        let mut checked = 0;
        for p in data["projects"].as_array().unwrap() {
            for c in p["consoleFps"].as_array().into_iter().flatten() {
                let note = c["note"].as_str().unwrap();
                assert!(note.trim_start_matches("\u{2248} ").starts_with("RTX 5070 Ti"), "{}: {note}", p["id"]);
                let Some((_, rest)) = note.split_once('(').filter(|_| c["averaged"] == json!(true)) else { continue };
                let runs: Vec<&str> = rest.split(')').next().unwrap().split(", ").collect();
                let own: Vec<f64> = runs.iter().filter_map(|r| r.strip_prefix("RTX 5070 Ti ")?.parse().ok()).collect();
                if own.len() == runs.len() {
                    let avg = own.iter().sum::<f64>() / own.len() as f64;
                    assert!((avg - c["fps"].as_f64().unwrap()).abs() < 0.06, "{} {note}", p["id"]);
                    checked += 1;
                }
            }
        }
        assert!(checked >= 5, "{checked}");
    }

    /// The data file was pushed, reverted and pushed again (1 Jan 2027): the revert's rows are old-test results.
    #[tokio::test]
    async fn a_reverted_data_file_leaves_only_old_test_rows() {
        let new: Value = serde_json::from_str(include_str!("../../research/buildwatch/builds.json")).unwrap();
        let mut old = new.clone();
        let mut ids = vec![];
        for p in old["projects"].as_array_mut().unwrap().iter_mut().filter(|p| p["fair"]["oldTestUntil"].is_string()) {
            let was = p["scoreHistory"].as_array_mut().unwrap().pop().unwrap();
            assert_eq!(was["fps"].as_str().unwrap().parse::<f64>().unwrap(), p["fair"]["oldTestFps"].as_f64().unwrap(), "{}", p["id"]);
            p["updated"] = was["at"].clone();
            p["metrics"]["fps"] = was["fps"].clone();
            p["metrics"]["graphics"] = was["graphics"].clone();
            let fair = p["fair"].as_object_mut().unwrap();
            fair.remove("oldTestUntil");
            fair.remove("oldTestFps");
            ids.push(p["id"].as_str().unwrap().to_string());
        }
        assert!(ids.len() >= 6);
        // The ones that fail gate 0 are not on the site.
        ids.retain(|id| !new["projects"].as_array().unwrap().iter().any(|p| p["id"] == json!(id) && p["fair"]["integrity"]["v4"]["gates"]["g0"] == json!("fail")));
        let pool = sqlx::sqlite::SqlitePoolOptions::new().max_connections(1).connect("sqlite::memory:").await.unwrap();
        sqlx::migrate!("./migrations").run(&pool).await.unwrap();
        crate::seed::seed(&pool, &old.to_string()).await.unwrap();
        for file in [&new, &old, &new] {
            crate::seed::sync(&pool, &file.to_string()).await.unwrap();
        }
        let w = load_world(&pool).await.unwrap();
        let list = ranked(&w, false);
        for id in &ids {
            let b = list.iter().find(|b| b["id"] == json!(id)).unwrap();
            assert!(b["score"]["value"].is_i64() && b["rank"].is_i64() && b["scoreDelta"].is_null(), "{id}");
            let marks = OldTest::of(w.builds.iter().find(|b| &b.id == id).unwrap());
            let last: Vec<bool> = w.snaps[id].iter().rev().take(4).map(|s| marks.row(s)).collect();
            assert_eq!(last, [false, true, false, true], "{id}");
        }
    }

    async fn seeded() -> SqlitePool {
        let pool = sqlx::sqlite::SqlitePoolOptions::new().max_connections(1).connect("sqlite::memory:").await.unwrap();
        sqlx::migrate!("./migrations").run(&pool).await.unwrap();
        crate::seed::seed_if_empty(&pool).await.unwrap();
        pool
    }

    // legacy part, the parse-per-call code before 15 Dec
    /// A benchmark marked `"scored": false` in its specs (a tester's run on their own PC, or a run from the old test) is
    /// shown on the site but left out of the score, which then uses the snapshot's FPS.
    fn legacy_scored(b: &BenchRow) -> bool {
        serde_json::from_str::<Value>(&b.detail).ok().and_then(|d| d["specs"]["scored"].as_bool()) != Some(false)
    }

    /// A tester's fair-test run (`"fair": true` in its specs): not scored as it is, but shown with its real FPS, as sent.
    fn legacy_fair_run(b: &BenchRow) -> bool {
        serde_json::from_str::<Value>(&b.detail).ok().and_then(|d| d["specs"]["fair"].as_bool()) == Some(true)
    }

    /// Real per-frame logs (not estimated from per-second samples) of a benchmark's Series S open-world
    /// runs: its own run and the testers' runs beside it, as (total frames, frames over 50 ms).
    fn legacy_pacing_runs(b: &BenchRow) -> Vec<(i64, i64)> {
        let d: Value = serde_json::from_str(&b.detail).unwrap_or(Value::Null);
        // A frame-time block worked out from per-second FPS samples says so ("Estimated ..."); everything else is a log.
        let real = |sub: &Value| !sub.as_str().is_some_and(|s| s.starts_with("Estimated"));
        let mut out = Vec::new();
        if real(&d["frameTimeSubtitle"]) {
            if let (Some(t), Some(o)) = (b.total_frames, b.over50_ms) {
                out.push((t, o));
            }
        }
        for r in d["otherRuns"].as_array().into_iter().flatten() {
            let same = b.title.as_deref().unwrap_or_default().contains("Freecam flight");
            let series_s = r["title"].as_str().is_some_and(|t| t.contains("(Series S)") && t.contains("Freecam flight") == same);
            if series_s && real(&r["detail"]["frameTimeSubtitle"]) {
                if let (Some(t), Some(o)) = (r["totalFrames"].as_i64(), r["over50Ms"].as_i64()) {
                    out.push((t, o));
                }
            }
        }
        out
    }

    fn legacy_inputs(s: &SnapRow, b: Option<&BenchRow>) -> Inputs {
        let pacing_runs = b.map(legacy_pacing_runs).unwrap_or_default();
        let b = b.filter(|b| legacy_scored(b));
        Inputs {
            fps: s.fps, stability: s.stability, graphics: s.graphics, story: s.story, verified: s.verified,
            bench: b.map(|b| BenchInput { avg_fps: b.avg_fps, total_frames: b.total_frames, over50_ms: b.over50_ms, gpu: b.gpu.clone() }),
            pacing_runs,
            pacing_estimate: b.and_then(|b| serde_json::from_str::<Value>(&b.detail).ok()?["pacingEstimate"].as_f64()),
            consoles: s.consoles(),
        }
    }

    #[tokio::test]
    async fn parsed_detail_scores_like_parsing_every_call() {
        let pool = seeded().await;
        let rows: Vec<BenchRow> = sqlx::query_as("SELECT * FROM benchmarks").fetch_all(&pool).await.unwrap();
        let snaps: Vec<SnapRow> = sqlx::query_as("SELECT * FROM snapshots").fetch_all(&pool).await.unwrap();
        assert!(rows.len() > 20, "{}", rows.len());
        let mut checked = 0;
        for b in &rows {
            assert_eq!(scored(b), legacy_scored(b), "bench {}", b.id);
            assert_eq!(fair_run(b), legacy_fair_run(b), "bench {}", b.id);
            assert_eq!(pacing_runs(b), legacy_pacing_runs(b), "bench {}", b.id);
            for s in snaps.iter().filter(|s| s.build_id == b.build_id) {
                let new = serde_json::to_value(score::compute(&inputs(s, Some(b)))).unwrap();
                let old = serde_json::to_value(score::compute(&legacy_inputs(s, Some(b)))).unwrap();
                assert_eq!(new, old, "bench {} snapshot {}", b.id, s.id);
                checked += 1;
            }
        }
        assert!(checked > 20, "{checked}");
    }

    #[tokio::test]
    async fn cache_computes_once_for_concurrent_requests() {
        let cache = JsonCache::default();
        let runs = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let tasks: Vec<_> = (0..16).map(|_| {
            let (cache, runs) = (cache.clone(), runs.clone());
            tokio::spawn(async move {
                cache.get_or_compute("overview", || async {
                    runs.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                    tokio::time::sleep(std::time::Duration::from_millis(20)).await;
                    Ok(json!({"ok": true}))
                }).await.ok().unwrap().to_string()
            })
        }).collect();
        for t in tasks {
            assert_eq!(t.await.unwrap(), r#"{"ok":true}"#);
        }
        assert_eq!(runs.load(std::sync::atomic::Ordering::SeqCst), 1);
    }

    // overview timing here,,,
    #[tokio::test]
    async fn overview_from_real_seed_is_fast() {
        let pool = seeded().await;
        let first = overview_value(&pool, false, 900).await.unwrap();
        let n = 20;
        let t = std::time::Instant::now();
        for _ in 0..n {
            let v = overview_value(&pool, false, 900).await.unwrap();
            assert_eq!(v["builds"], first["builds"]);
        }
        let ms = t.elapsed().as_secs_f64() * 1000.0 / n as f64;
        eprintln!("overview_value: {ms:.1} ms per call ({} builds)", first["builds"].as_array().unwrap().len());
        if let Ok(p) = std::env::var("OVERVIEW_DUMP") {
            std::fs::write(p, serde_json::to_string_pretty(&first).unwrap()).unwrap();
        }
        if !cfg!(debug_assertions) {
            assert!(ms < 100.0, "overview took {ms:.1} ms");
        }
    }
}
