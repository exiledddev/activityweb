//! Results the tester bot publishes after an owner approved them in Discord: new builds, testers' benchmark runs and
//! the integrity check. The approval happens in the bot; here only the token is checked
//! (BOT_TOKEN, which opens nothing else, or EDITOR_TOKEN).
//! Nothing here changes a score: runs are listed beside ours ("PC 2", "PC 3"...) and the integrity check is shown.
//! Contract: docs/backend/bot-publish.md.

use axum::{
    body::Bytes,
    extract::{DefaultBodyLimit, Path, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::{post, put},
    Json, Router,
};
use chrono::{DateTime, SecondsFormat, Utc};
use serde_json::{json, Map, Value};
use sqlx::SqlitePool;

use crate::api::{ApiError, AppState};
use crate::seed::{repo_ref, slug, RepoRef};

/// Bundles carry the testers' full result files, logs included.
const MAX_BODY: usize = 16 * 1024 * 1024;
const GATES: [&str; 4] = ["g1", "g2", "g3", "g4"];
const GATE_STATUSES: [&str; 6] = ["pass", "fail", "warn", "unchecked", "skip", "error"];
/// Fidelity points a failed G1 or G2 costs.
const GATE_PENALTY: f64 = 3.0;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/api/editor/builds", post(create_build))
        .route("/api/editor/builds/{id}/benchmarks", post(add_benchmarks))
        .route("/api/editor/builds/{id}/integrity", put(set_integrity))
        .layer(DefaultBodyLimit::max(MAX_BODY))
}

fn check_token(st: &AppState, h: &HeaderMap) -> Result<(), Refusal> {
    let given = h.get("authorization").and_then(|v| v.to_str().ok()).and_then(|v| v.strip_prefix("Bearer "));
    let tokens = [&st.bot_token, &st.editor_token];
    if tokens.iter().all(|t| t.is_none()) {
        return Err(Refusal::new(StatusCode::FORBIDDEN, "publishing_off", "Set BOT_TOKEN on the server to turn this on."));
    }
    if !tokens.into_iter().flatten().any(|t| given == Some(t.as_str())) {
        return Err(Refusal::new(StatusCode::UNAUTHORIZED, "unauthorized", "That token is not right."));
    }
    Ok(())
}

/// An answer the bot reads by its `error` code. The bot saves any `site_build_id`, `id` or `existing_id` it gets
/// as the build's id, so those keys may only ever hold the real one.
struct Refusal(StatusCode, Value);

impl Refusal {
    fn new(status: StatusCode, code: &str, detail: impl Into<String>) -> Self {
        Refusal(status, json!({ "error": code, "detail": detail.into() }))
    }
    fn bad(code: &str, detail: impl Into<String>) -> Self {
        Self::new(StatusCode::BAD_REQUEST, code, detail)
    }
}

impl IntoResponse for Refusal {
    fn into_response(self) -> Response {
        (self.0, Json(self.1)).into_response()
    }
}

impl From<ApiError> for Refusal {
    fn from(e: ApiError) -> Self {
        Refusal(e.0, json!({ "error": e.1 }))
    }
}

impl From<sqlx::Error> for Refusal {
    fn from(e: sqlx::Error) -> Self {
        ApiError::from(e).into()
    }
}

type Reply = Result<(StatusCode, Json<Value>), Refusal>;

// ---------------------------------------------------------------- bundles

/// Compact JSON with sorted keys, as the bot writes it before hashing.
fn canonical(v: &Value, out: &mut String) {
    match v {
        Value::Array(items) => {
            out.push('[');
            for (i, item) in items.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                canonical(item, out);
            }
            out.push(']');
        }
        Value::Object(map) => {
            let mut keys: Vec<&String> = map.keys().collect();
            keys.sort();
            out.push('{');
            for (i, k) in keys.into_iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                out.push_str(&Value::from(k.as_str()).to_string());
                out.push(':');
                canonical(&map[k], out);
            }
            out.push('}');
        }
        scalar => out.push_str(&scalar.to_string()),
    }
}

/// SHA-256 of the canonical bundle without its top-level `generated_at`.
fn bundle_sha(bundle: &Value) -> String {
    let mut b = bundle.clone();
    if let Some(o) = b.as_object_mut() {
        o.remove("generated_at");
    }
    let mut text = String::new();
    canonical(&b, &mut text);
    crate::public_api::hash_key(&text)
}

struct Bundle {
    sha: String,
    generated_at: i64,
    payload: Value,
}

impl Bundle {
    fn read(h: &HeaderMap, body: &[u8], kind: &str, build_id: Option<&str>) -> Result<Self, Refusal> {
        let header = |k: &str| h.get(k).and_then(|v| v.to_str().ok()).map(|v| v.trim().to_ascii_lowercase()).filter(|v| !v.is_empty());
        let (Some(key), Some(sha)) = (header("idempotency-key"), header("x-bundle-sha256")) else {
            return Err(Refusal::bad("missing_idempotency_headers", "Send Idempotency-Key and X-Bundle-Sha256."));
        };
        if key != sha {
            return Err(Refusal::new(StatusCode::CONFLICT, "idempotency_key_conflict", "Idempotency-Key and X-Bundle-Sha256 must both be the bundle's SHA-256."));
        }
        let mut bundle: Value = serde_json::from_slice(body).map_err(|e| Refusal::bad("invalid_json", e.to_string()))?;
        if bundle_sha(&bundle) != sha {
            return Err(Refusal::bad("bundle_sha_mismatch", "The bundle does not match its SHA-256."));
        }
        if bundle["kind"] != kind || bundle["site_build_id"].as_str() != build_id {
            return Err(Refusal::bad("wrong_bundle", "The bundle's kind or site_build_id does not belong to this address."));
        }
        let Some(generated_at) = bundle["generated_at"].as_i64() else {
            return Err(Refusal::bad("missing_generated_at", "generated_at must be unix seconds."));
        };
        Ok(Bundle { sha, generated_at, payload: bundle["payload"].take() })
    }

    /// The build a bundle already sent before belongs to.
    async fn seen(&self, pool: &SqlitePool) -> Result<Option<String>, sqlx::Error> {
        sqlx::query_scalar("SELECT build_id FROM bot_bundles WHERE sha256=?").bind(&self.sha).fetch_optional(pool).await
    }

    async fn store(&self, tx: &mut sqlx::SqliteConnection, kind: &str, build_id: &str, shown: &Value) -> Result<(), sqlx::Error> {
        sqlx::query("INSERT INTO bot_bundles (sha256,kind,build_id,generated_at,received_at,shown) VALUES (?,?,?,?,?,?)")
            .bind(&self.sha).bind(kind).bind(build_id).bind(self.generated_at).bind(now()).bind(shown.to_string())
            .execute(tx).await?;
        Ok(())
    }
}

fn now() -> String {
    Utc::now().to_rfc3339_opts(SecondsFormat::Secs, true)
}

/// Stores a benchmark or integrity bundle for an existing build, unless a newer one of its kind is there.
/// The answers leave out the build id: the bot would save it over the one it has.
async fn store_for_build(st: &AppState, b: &Bundle, kind: &str, build_id: &str, shown: &Value, created: StatusCode) -> Reply {
    let mut tx = st.pool.begin_with("BEGIN IMMEDIATE").await?;
    let active: Option<i64> = sqlx::query_scalar("SELECT removed_at IS NULL AND id IN (SELECT id FROM listed_builds) FROM builds WHERE id=?").bind(build_id).fetch_optional(&mut *tx).await?;
    match active {
        None => return Err(Refusal::new(StatusCode::NOT_FOUND, "build_not_found", format!("No build called \"{build_id}\"."))),
        Some(0) => return Err(Refusal::new(StatusCode::CONFLICT, "build_retired", "This build was retired from the site.")),
        _ => {}
    }
    let newest: Option<i64> = sqlx::query_scalar("SELECT MAX(generated_at) FROM bot_bundles WHERE build_id=? AND kind=?")
        .bind(build_id).bind(kind).fetch_one(&mut *tx).await?;
    if newest.is_some_and(|n| n > b.generated_at) {
        return Err(Refusal::new(StatusCode::CONFLICT, "stale_bundle", "A newer bundle of this kind is already on the site."));
    }
    b.store(&mut tx, kind, build_id, shown).await?;
    tx.commit().await?;
    tracing::info!(build_id, kind, "bot bundle stored");
    Ok((created, Json(json!({ "ok": true }))))
}

// ---------------------------------------------------------------- new builds

/// Same repository, whatever the case or a trailing `.git`.
fn repo_key(url: &str) -> Option<String> {
    repo_ref(url).map(|r| r.key.to_ascii_lowercase())
}

/// A repository on a public host name: the tracker will ask that host for news, so no addresses, ports or logins.
fn public_repo(url: &str) -> Option<RepoRef> {
    let r = repo_ref(url.trim())?;
    let plain = |s: &str| !s.is_empty() && s.len() <= 100 && !s.starts_with('.') && s.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'));
    let tld = r.host.rsplit_once('.').map(|(_, t)| t)?;
    (r.kind != "untracked" && plain(&r.host) && plain(&r.owner) && plain(&r.name) && tld.len() >= 2 && tld.chars().all(|c| c.is_ascii_alphabetic())
        && !matches!(tld, "local" | "internal" | "localhost")).then_some(r)
}

/// The bot stores lists as JSON text (`"[\"radeon\"]"`); both that and a plain list are read, as lower-case text.
fn words(v: &Value) -> String {
    v.as_str().map(String::from).unwrap_or_else(|| v.to_string()).to_ascii_lowercase()
}

async fn create_build(State(st): State<AppState>, h: HeaderMap, body: Bytes) -> Reply {
    check_token(&st, &h)?;
    let b = Bundle::read(&h, &body, "build_entry", None)?;
    if let Some(id) = b.seen(&st.pool).await? {
        return Ok((StatusCode::OK, Json(json!({ "site_build_id": id, "deduplicated": true }))));
    }
    let p = &b.payload;
    let Some(repo) = p["repoUrl"].as_str().and_then(public_repo) else {
        return Err(Refusal::bad("invalid_repo_url", "repoUrl must be a public https repository, https://host/owner/name."));
    };
    let name = p["name"].as_str().map(str::trim).filter(|n| !n.is_empty() && n.chars().count() <= 100).unwrap_or(&repo.name).to_string();
    let key = repo.key.to_ascii_lowercase();

    let mut tx = st.pool.begin_with("BEGIN IMMEDIATE").await?;
    let withdrawn: Option<i64> = sqlx::query_scalar("SELECT 1 FROM withdrawn_repos WHERE name=?")
        .bind(format!("{}/{}", repo.owner, repo.name)).fetch_optional(&mut *tx).await?;
    if withdrawn.is_some() {
        return Err(Refusal::new(StatusCode::CONFLICT, "build_retired", "This build was withdrawn from the site."));
    }
    // One build per repository, whatever the release: new releases of a listed build are sent as benchmarks.
    let builds: Vec<(String, Option<String>)> = sqlx::query_as("SELECT id, repo_url FROM builds ORDER BY removed_at IS NOT NULL").fetch_all(&mut *tx).await?;
    if let Some((id, _)) = builds.iter().find(|(_, u)| u.as_deref().and_then(repo_key).as_ref() == Some(&key)) {
        return Err(Refusal(StatusCode::CONFLICT, json!({ "error": "duplicate_build", "existing_id": id })));
    }
    let free = |id: &String| !id.is_empty() && !builds.iter().any(|(b, _)| b == id);
    let cut = |s: String| s.chars().take(60).collect::<String>().trim_end_matches('-').to_string();
    let id = [cut(slug(&repo.name)), cut(slug(&format!("{}-{}", repo.owner, repo.name)))]
        .into_iter().find(free)
        .unwrap_or_else(|| format!("build-{}", &b.sha[..12]));

    let gpus = words(&p["vendors"]);
    let mut vendors: Vec<&str> = Vec::new();
    if ["nvidia", "geforce", "rtx"].iter().any(|w| gpus.contains(w)) {
        vendors.push("nvidia");
    }
    if ["amd", "radeon"].iter().any(|w| gpus.contains(w)) {
        vendors.push("amd");
    }
    let platforms = words(&p["platforms"]);
    let os = if platforms.contains("linux") && !platforms.contains("windows") { "linux" } else { "windows" };
    let at = now();
    sqlx::query(
        "INSERT INTO builds (id,name,author,vendors,os,repo_url,repo_host,details,origin,created_at,updated_at)
         VALUES (?,?,?,?,?,?,?,?,'tester-bot',?,?)",
    )
    .bind(&id).bind(&name).bind(&repo.owner).bind(json!(vendors).to_string()).bind(os).bind(&repo.web_url).bind(&repo.host)
    .bind(p["details"].as_str().unwrap_or("").trim()).bind(&at).bind(&at)
    .execute(&mut *tx).await?;
    // A repo the tracker followed for an earlier build keeps its history and moves to this one.
    sqlx::query(
        "INSERT INTO repos (key,build_id,host,kind,owner,name,web_url) VALUES (?,?,?,?,?,?,?)
         ON CONFLICT(key) DO UPDATE SET build_id=excluded.build_id WHERE repos.build_id IS NULL",
    )
    .bind(&repo.key).bind(&id).bind(&repo.host).bind(repo.kind).bind(&repo.owner).bind(&repo.name).bind(&repo.web_url)
    .execute(&mut *tx).await?;
    b.store(&mut tx, "build_entry", &id, &Value::Null).await?;
    tx.commit().await?;
    tracing::info!(build_id = id, "build added by the tester bot");
    Ok((StatusCode::CREATED, Json(json!({ "site_build_id": id }))))
}

// ---------------------------------------------------------------- gates

/// Works out the G1 and G2 penalties from the gates and refuses a bundle whose own numbers differ.
fn check_gates(v: &Value) -> Result<&Map<String, Value>, Refusal> {
    let gates = v["gates"].as_object().ok_or_else(|| Refusal::bad("invalid_gates", "gates must hold g1, g2, g3 and g4."))?;
    if gates.len() != GATES.len() || GATES.iter().any(|g| !gates.get(*g).and_then(Value::as_str).is_some_and(|s| GATE_STATUSES.contains(&s))) {
        return Err(Refusal::bad("invalid_gates", format!("g1 to g4 must each be one of: {}.", GATE_STATUSES.join(", "))));
    }
    let cost = |g: &str| if gates[g] == "fail" { GATE_PENALTY } else { 0.0 };
    let (g1, g2) = (cost("g1"), cost("g2"));
    for (k, want) in [("g1", g1), ("g2", g2), ("total", g1 + g2)] {
        if v["gate_penalties"][k].as_f64() != Some(want) {
            return Err(Refusal::bad("gate_penalty_mismatch", format!("gate_penalties.{k} should be {want}.")));
        }
    }
    Ok(gates)
}

async fn set_integrity(State(st): State<AppState>, Path(id): Path<String>, h: HeaderMap, body: Bytes) -> Reply {
    check_token(&st, &h)?;
    let b = Bundle::read(&h, &body, "integrity", Some(&id))?;
    if b.seen(&st.pool).await?.is_some() {
        return Ok((StatusCode::OK, Json(json!({ "deduplicated": true }))));
    }
    let gates = check_gates(&b.payload)?;
    let totals = &b.payload["client_totals"];
    if !totals.is_null() && check_gates(totals)? != gates {
        return Err(Refusal::bad("gate_totals_mismatch", "client_totals has other gates than the bundle."));
    }
    store_for_build(&st, &b, "integrity", &id, &shown_integrity(gates), StatusCode::OK).await
}

/// The site shows pass, fail or hold ("not verified yet"): warn, unchecked, skip and error are all hold.
fn shown_integrity(gates: &Map<String, Value>) -> Value {
    let word = |g: &str| match gates[g].as_str() {
        Some("pass") => "pass",
        Some("fail") => "fail",
        _ => "hold",
    };
    let all = GATES.map(word);
    let overall = if all.contains(&"fail") { "reject" } else if all.contains(&"hold") { "hold" } else { "pass" };
    json!({ "gates": { "g1": all[0], "g2": all[1], "g3": all[2], "g4": all[3] }, "overall": overall, "checkedBy": "the actiVIty tester bot" })
}

// ---------------------------------------------------------------- benchmarks

async fn add_benchmarks(State(st): State<AppState>, Path(id): Path<String>, h: HeaderMap, body: Bytes) -> Reply {
    check_token(&st, &h)?;
    let b = Bundle::read(&h, &body, "benchmark", Some(&id))?;
    if b.seen(&st.pool).await?.is_some() {
        return Ok((StatusCode::OK, Json(json!({ "deduplicated": true }))));
    }
    if !b.payload["client_totals"].is_null() {
        check_gates(&b.payload["client_totals"])?;
    }
    let runs = shown_runs(&b.payload, b.generated_at);
    if runs.is_empty() {
        return Err(Refusal::bad("no_usable_runs", "No observation has a console, a graphics card and an FPS above 0."));
    }
    store_for_build(&st, &b, "benchmark", &id, &json!(runs), StatusCode::CREATED).await
}

/// The open-world pass a console's FPS comes from: ray tracing at its lowest on Series S, as everywhere on the site,
/// and on as the console has it on Series X (owner's decision, 20 Dec 2026; those runs are labelled). A Freecam run
/// comes in the same pass but keeps the console's ray tracing on both: the bot marks it `observation.ray_tracing`.
fn fair_pass<'a>(payload: &'a Value, tag: &str) -> Option<&'a Value> {
    ["/passes", "/kit/passes", "/kit/fairbench/passes", "/fairbench/passes"].iter().find_map(|at| match payload.pointer(at)? {
        Value::Object(m) => m.get(&format!("{tag}.json")).or_else(|| m.get(tag)),
        Value::Array(a) => a.iter().find(|p| p["tag"] == tag),
        _ => None,
    }).filter(|p| p["crashed"] != true && p["reached_world"] != false && good_fps(&p["avg_fps"]).is_some())
}

fn good_fps(v: &Value) -> Option<f64> {
    v.as_f64().filter(|f| *f > 0.0 && *f <= 1000.0)
}

/// One tester's pass as the build page's "other PC" run (`OtherRun` in web/src/lib/api.ts).
fn shown_run(o: &Value, generated_at: i64) -> Option<Value> {
    let (console, tag) = match o["console"].as_str()?.trim().to_ascii_uppercase().as_str() {
        "S" => ("Xbox Series S", "openworld-rtoff"),
        "X" => ("Xbox Series X", "openworld"),
        _ => return None,
    };
    let text = |v: &Value| v.as_str().map(str::trim).filter(|s| !s.is_empty()).map(|s| s.chars().take(100).collect::<String>());
    let gpu = text(&o["observation"]["gpu_raw"]).or_else(|| text(&o["pc_info_json"]["gpu"])).filter(|g| g != "Unknown GPU")?;
    let pass = fair_pass(&o["payload_json"], tag);
    let fps = pass.and_then(|p| good_fps(&p["avg_fps"])).or_else(|| good_fps(&o["fps"]))?;
    let release = text(&o["release_tag"]).unwrap_or_default();
    let console_rt = tag == "openworld" || o["observation"]["ray_tracing"] == "console";
    let ray_tracing = if console_rt { "On (the console's own setting)" } else { "Lowest (fair test)" };
    let commit = text(&o["observation"]["commit"]).filter(|c| *c != release && c.chars().all(|c| c.is_ascii_hexdigit()));
    let settings = match o["observation"]["settings"].as_str() {
        Some("held") => " The bench kit confirmed the console's settings.",
        Some("partly") => " The bench kit could not confirm every console setting.",
        Some("unchecked") => " Not verified: the bench kit could not check the console's settings.",
        _ => "",
    };
    let rt_on = if pass.is_some() && console_rt { ", ray tracing on" } else { "" };
    let at = DateTime::from_timestamp(generated_at, 0)?.to_rfc3339_opts(SecondsFormat::Secs, true);
    let mut run = json!({
        "title": format!("{release} · tester run ({}{rt_on})", &console[5..]).trim_start_matches(" · "),
        "gpu": gpu, "cpu": text(&o["observation"]["cpu"]).or_else(|| text(&o["pc_info_json"]["cpu"])),
        "consoleProfile": console, "avgFps": (fps * 10.0).round() / 10.0, "recordedAt": at,
        "rayTracing": pass.map(|_| ray_tracing),
        "note": format!("A tester's run, sent by the actiVIty tester bot. Shown for reference, not counted in the score.{settings}{}",
            commit.map(|c| format!(" Commit {c}.")).unwrap_or_default()),
    });
    for (from, to) in [
        ("median_fps", "medianFps"), ("low1_fps", "low1Fps"), ("min_fps", "minFps"), ("max_fps", "maxFps"), ("total_frames", "totalFrames"),
        ("median_ms", "medianMs"), ("p90_ms", "p90Ms"), ("p95_ms", "p95Ms"), ("p99_ms", "p99Ms"), ("over50_ms", "over50Ms"),
        ("over100_ms", "over100Ms"), ("longest_ms", "longestMs"),
    ] {
        match pass.map(|p| &p[from]) {
            Some(v) if v.is_i64() => run[to] = v.clone(),
            Some(v) => if let Some(f) = v.as_f64() {
                run[to] = json!((f * 10.0).round() / 10.0);
            },
            None => {}
        }
    }
    Some(run)
}

/// The bundle's runs, newest last, with a tester's Series X pass put beside their Series S pass of the same release.
fn shown_runs(payload: &Value, generated_at: i64) -> Vec<Value> {
    let all: Vec<(Value, &Value)> = payload["observations"].as_array().into_iter().flatten()
        .filter_map(|o| Some((shown_run(o, generated_at)?, o))).collect();
    let is_x = |r: &Value| r["consoleProfile"] == "Xbox Series X";
    let mut used = vec![false; all.len()];
    let mut out = Vec::new();
    for (run, o) in all.iter().filter(|(r, _)| !is_x(r)) {
        let mut run = run.clone();
        let pair = all.iter().enumerate().position(|(i, (x, ox))| {
            !used[i] && is_x(x) && x["gpu"] == run["gpu"] && ox["tester_id"] == o["tester_id"] && ox["release_tag"] == o["release_tag"]
        });
        if let Some(i) = pair {
            used[i] = true;
            run["pair"] = all[i].0.clone();
        }
        out.push(run);
    }
    out.extend(all.iter().zip(&used).filter(|((r, _), used)| is_x(r) && !**used).map(|((r, _), _)| r.clone()));
    out
}

// ---------------------------------------------------------------- build page

async fn newest(pool: &SqlitePool, build_id: &str, kind: &str) -> Result<Option<Value>, sqlx::Error> {
    let shown: Option<String> = sqlx::query_scalar("SELECT shown FROM bot_bundles WHERE build_id=? AND kind=? ORDER BY generated_at DESC, rowid DESC LIMIT 1")
        .bind(build_id).bind(kind).fetch_optional(pool).await?;
    Ok(shown.and_then(|s| serde_json::from_str(&s).ok()))
}

/// Adds what the bot sent to a build's detail JSON, after its score was worked out: the testers' runs beside ours,
/// and the integrity check where builds.json has none (a check we made ourselves stays).
pub async fn add_to_detail(pool: &SqlitePool, build_id: &str, detail: &mut Value) -> Result<(), sqlx::Error> {
    if let Some(Value::Array(mut runs)) = newest(pool, build_id, "benchmark").await? && !runs.is_empty() {
        let benchmarks = detail["benchmarks"].as_array_mut().expect("build_detail sets benchmarks");
        if benchmarks.is_empty() {
            // No run of ours: the first tester's run opens the list.
            let mut first = runs.remove(0);
            // The page expects every field of a run of its own, null when not measured.
            for k in [
                "verdict", "ram", "resolution", "upscaling", "frameGen", "targetFps", "medianFps", "low1Fps", "low01Fps", "minFps", "maxFps",
                "totalFrames", "medianMs", "p90Ms", "p95Ms", "p99Ms", "over50Ms", "over100Ms", "longestMs", "duration",
            ] {
                first.as_object_mut().expect("shown_run makes objects").entry(k).or_insert(Value::Null);
            }
            let frames = first["totalFrames"].as_i64().unwrap_or(0);
            first["id"] = json!(0);
            first["buildId"] = json!(build_id);
            first["source"] = json!("community");
            first["sample"] = json!(if frames >= crate::score::MIN_FRAMES_FOR_PACING { "full" } else if frames > 0 { "small" } else { "none" });
            first["referenceRig"] = json!(false);
            let pair = first.as_object_mut().and_then(|o| o.remove("pair"));
            first["detail"] = json!({});
            if let Some(p) = pair {
                first["detail"]["pair"] = p;
            }
            benchmarks.push(first);
        }
        let d = &mut benchmarks[0]["detail"];
        if !d.is_object() {
            *d = json!({});
        }
        match d["otherRuns"].as_array_mut() {
            Some(list) => list.extend(runs),
            None => d["otherRuns"] = json!(runs),
        }
    }
    if detail["fair"]["integrity"].is_null() && let Some(i) = newest(pool, build_id, "integrity").await? {
        if !detail["fair"].is_object() {
            detail["fair"] = json!({});
        }
        detail["fair"]["integrity"] = i;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    struct Site {
        base: String,
        http: reqwest::Client,
        pool: SqlitePool,
    }

    /// The real router on a loopback port, with the site's own builds in a database in memory.
    async fn site(token: Option<&str>) -> Site {
        site_with(token, None).await
    }

    async fn site_with(token: Option<&str>, bot: Option<&str>) -> Site {
        let pool = sqlx::sqlite::SqlitePoolOptions::new().max_connections(1).idle_timeout(None).max_lifetime(None)
            .connect_with("sqlite::memory:".parse::<sqlx::sqlite::SqliteConnectOptions>().unwrap().foreign_keys(true)).await.unwrap();
        sqlx::migrate!("./migrations").run(&pool).await.unwrap();
        crate::seed::seed_if_empty(&pool).await.unwrap();
        let st = AppState {
            pool: pool.clone(),
            tracker: crate::tracker::Tracker::new(pool.clone(), None),
            news: crate::news::News::new(None, vec![]),
            discord: crate::discord::Discord::new("x".into()),
            editor_token: token.map(String::from),
            review_token: Some("review".into()),
            bot_token: bot.map(String::from),
            poll_secs: 3600,
            tracker_enabled: false,
            site_url: None,
            public: crate::public_api::Public::new(120),
            cache: Default::default(),
        };
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let base = format!("http://{}", listener.local_addr().unwrap());
        tokio::spawn(async move { axum::serve(listener, crate::api::router(st)).await.unwrap() });
        Site { base, http: reqwest::Client::new(), pool }
    }

    impl Site {
        /// Sends a bundle the way the bot does: pretty JSON, both headers the canonical hash.
        async fn send(&self, b: &Value) -> (u16, Value) {
            let sha = bundle_sha(b);
            self.send_as(b, "editor", &sha, &sha).await
        }

        async fn send_as(&self, b: &Value, token: &str, key: &str, sha: &str) -> (u16, Value) {
            let method = b["would_publish"]["method"].as_str().unwrap().parse().unwrap();
            let r = self.http.request(method, format!("{}{}", self.base, b["would_publish"]["path"].as_str().unwrap()))
                .bearer_auth(token).header("Idempotency-Key", key).header("X-Bundle-Sha256", sha)
                .header("content-type", "application/json").body(serde_json::to_string_pretty(b).unwrap()).send().await.unwrap();
            (r.status().as_u16(), r.json().await.unwrap())
        }

        async fn get(&self, path: &str) -> Value {
            let r = self.http.get(format!("{}{path}", self.base)).send().await.unwrap();
            assert_eq!(r.status(), 200, "{path}");
            r.json().await.unwrap()
        }

        /// Every build's rank, score and shown figures, straight from the database (the list endpoints are cached).
        async fn standings(&self) -> BTreeMap<String, Value> {
            let w = crate::api::load_world(&self.pool).await.unwrap();
            crate::api::ranked(&w, true).into_iter()
                .map(|b| (b["id"].as_str().unwrap().to_string(), json!([b["rank"], b["score"], b["benchmark"], b["consoleFps"], b["fair"], b["status"]]))).collect()
        }
    }

    fn bundle(kind: &str, id: Option<&str>, method: &str, path: &str, payload: Value, at: i64) -> Value {
        json!({ "kind": kind, "site_build_id": id, "would_publish": { "method": method, "path": path }, "payload": payload,
            "approval": { "required": "human", "live": false }, "deterministic_score": { "fps": 43.812345678901234 }, "generated_at": at })
    }

    fn entry(repo: &str, at: i64) -> Value {
        bundle("build_entry", None, "POST", "/api/editor/builds", json!({
            "name": "newport", "owner": "someone", "repoUrl": repo, "baseFork": "", "details": "A new build.",
            "vendors": "[\"radeon\"]", "platforms": "[\"linux\"]", "releaseTag": "v1", "commit": "abc" }), at)
    }

    fn gates(g1: &str, g2: &str, p1: f64, p2: f64) -> Value {
        json!({ "gates": { "g1": g1, "g2": g2, "g3": "unchecked", "g4": "pass" }, "gate_penalties": { "g1": p1, "g2": p2, "total": p1 + p2 } })
    }

    fn integrity(id: &str, payload: Value, at: i64) -> Value {
        bundle("integrity", Some(id), "PUT", &format!("/api/editor/builds/{id}/integrity"), payload, at)
    }

    fn observation(tester: &str, console: &str, rtoff: Option<f64>, fps: f64) -> Value {
        let mut passes = json!({ "openworld.json": { "tag": "openworld", "avg_fps": fps, "total_frames": 5000 } });
        if let Some(f) = rtoff {
            passes["openworld-rtoff.json"] = json!({ "tag": "openworld-rtoff", "avg_fps": f, "total_frames": 9000, "over50_ms": 4000, "median_ms": 24.251497 });
        }
        json!({ "draft_id": 1, "tester_id": tester, "console": console, "release_tag": "v1", "fps": fps, "pc_info_json": {},
            "payload_json": { "passes": passes, "logs": { "game.log": "secret line" } }, "observation": { "gpu_raw": "NVIDIA GeForce RTX 4070", "cpu": "AMD Ryzen 7" } })
    }

    fn benchmark(id: &str, observations: Value, at: i64) -> Value {
        bundle("benchmark", Some(id), "POST", &format!("/api/editor/builds/{id}/benchmarks"), json!({
            "build_id": 1, "release": "v1", "observations": observations, "client_totals": gates("pass", "warn", 0.0, 0.0) }), at)
    }

    #[test]
    fn canonical_matches_the_bot() {
        let b = json!({ "b": [1, 2.5, true, null], "a": { "z": "é\"\n", "y": 1.0 }, "generated_at": 5 });
        let mut s = String::new();
        canonical(&b, &mut s);
        assert_eq!(s, "{\"a\":{\"y\":1.0,\"z\":\"é\\\"\\n\"},\"b\":[1,2.5,true,null],\"generated_at\":5}");
        // Python: hashlib.sha256(json.dumps(b, sort_keys=True, separators=(",", ":"), ensure_ascii=False)) without generated_at.
        assert_eq!(bundle_sha(&b), "12f7468c34806128de3340bc167be4f81a40ca48ed8ed7e576c61716e209714d");
        let mut later = b.clone();
        later["generated_at"] = json!(9);
        assert_eq!(bundle_sha(&b), bundle_sha(&later));
    }

    #[tokio::test]
    async fn only_the_editor_token_gets_in() {
        let s = site(Some("editor")).await;
        let b = entry("https://github.com/someone/newport", 100);
        let sha = bundle_sha(&b);
        for t in ["wrong", "review", ""] {
            assert_eq!(s.send_as(&b, t, &sha, &sha).await.0, 401, "{t}");
        }
        assert_eq!(site(None).await.send(&b).await.0, 403);
    }

    #[tokio::test]
    async fn the_bot_token_opens_only_the_publish_routes() {
        for editor in [Some("editor"), None] {
            let s = site_with(editor, Some("bot")).await;
            let before = s.standings().await;
            for b in [entry("https://github.com/someone/newport", 100), benchmark("newport", json!([observation("7", "S", Some(30.0), 30.0)]), 100),
                integrity("newport", gates("pass", "pass", 0.0, 0.0), 100)] {
                let sha = bundle_sha(&b);
                assert_eq!(s.send_as(&b, "nope", &sha, &sha).await.0, 401);
                assert!(s.send_as(&b, "bot", &sha, &sha).await.0 < 300);
            }
            let snapshot = json!({ "editor": "x", "reason": "a long enough reason", "status": "Playable", "verified": true, "fps": 500 });
            for (method, path, body) in [
                ("POST", "/api/editor/builds/newport/snapshots", snapshot), ("POST", "/api/editor/sync", json!({})),
                ("POST", "/api/editor/news", json!({ "url": "https://x.com/a/status/1" })), ("DELETE", "/api/editor/news/1", json!({})),
                ("POST", "/api/editor/keys", json!({ "name": "x" })), ("GET", "/api/editor/keys", json!({})), ("DELETE", "/api/editor/keys/1", json!({})),
                ("PUT", "/api/editor/review", json!({ "repos": [] })),
            ] {
                let r = s.http.request(method.parse().unwrap(), format!("{}{path}", s.base)).bearer_auth("bot").json(&body).send().await.unwrap();
                assert!([401, 403].contains(&r.status().as_u16()), "{method} {path}: {}", r.status());
            }
            let mut after = s.standings().await;
            after.remove("newport");
            assert_eq!(before, after);
        }
    }

    #[tokio::test]
    async fn headers_and_hash_are_checked() {
        let s = site(Some("editor")).await;
        let b = entry("https://github.com/someone/newport", 100);
        let sha = bundle_sha(&b);
        assert_eq!(s.send_as(&b, "editor", "", "").await, (400, json!({ "error": "missing_idempotency_headers", "detail": "Send Idempotency-Key and X-Bundle-Sha256." })));
        let (c, r) = s.send_as(&b, "editor", "other", &sha).await;
        assert_eq!((c, r["error"].as_str()), (409, Some("idempotency_key_conflict")));
        let mut changed = b.clone();
        changed["payload"]["name"] = json!("else");
        let (c, r) = s.send_as(&changed, "editor", &sha, &sha).await;
        assert_eq!((c, r["error"].as_str()), (400, Some("bundle_sha_mismatch")));
        let n: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM bot_bundles").fetch_one(&s.pool).await.unwrap();
        assert_eq!(n, 0);
    }

    #[tokio::test]
    async fn a_new_build_is_listed_once_without_a_rank() {
        let s = site(Some("editor")).await;
        let before = s.standings().await;
        let b = entry("https://github.com/someone/newport", 100);
        let (c, r) = s.send(&b).await;
        assert_eq!((c, &r), (201, &json!({ "site_build_id": "newport" })));
        // The same content generated later has the same hash.
        let mut again = b.clone();
        again["generated_at"] = json!(200);
        assert_eq!(s.send(&again).await, (200, json!({ "site_build_id": "newport", "deduplicated": true })));
        // Another bundle for the same repository.
        let (c, r) = s.send(&{ let mut e = entry("https://github.com/Someone/Newport.git", 100); e["payload"]["releaseTag"] = json!("v2"); e }).await;
        assert_eq!((c, r), (409, json!({ "error": "duplicate_build", "existing_id": "newport" })));

        let d = s.get("/api/builds/newport").await;
        assert_eq!((&d["vendors"], &d["os"], &d["rank"], &d["score"]), (&json!(["amd"]), &json!("linux"), &Value::Null, &Value::Null));
        assert_eq!(d["repo"]["key"], "github.com/someone/newport");
        s.get("/api/overview").await;
        s.get("/api/activity").await;
        let mut after = s.standings().await;
        after.remove("newport");
        assert_eq!(before, after);
    }

    #[tokio::test]
    async fn builds_already_on_the_site_are_duplicates() {
        let s = site(Some("editor")).await;
        let rows: Vec<(String, String)> = sqlx::query_as("SELECT id, repo_url FROM builds WHERE repo_url IS NOT NULL").fetch_all(&s.pool).await.unwrap();
        let mut seen = 0;
        for (id, url) in rows.iter().filter(|(_, u)| public_repo(u).is_some()).take(10) {
            let (c, r) = s.send(&entry(url, 100)).await;
            assert_eq!((c, r["error"].as_str()), (409, Some("duplicate_build")), "{url}");
            assert!(rows.iter().any(|(i, u)| r["existing_id"] == *i && repo_key(u) == repo_key(url)), "{id}");
            seen += 1;
        }
        assert!(seen > 3);
        // Withdrawn repositories stay out, on any host and in any case.
        let withdrawn: String = sqlx::query_scalar("SELECT name FROM withdrawn_repos LIMIT 1").fetch_one(&s.pool).await.unwrap();
        let (c, r) = s.send(&entry(&format!("https://git.example.org/{}", withdrawn.to_uppercase()), 100)).await;
        assert_eq!((c, r["error"].as_str()), (409, Some("build_retired")));
        // A taken slug gets the owner in front.
        let (taken, url) = rows.iter().find_map(|(i, u)| public_repo(u).filter(|r| slug(&r.name) == *i).map(|r| (i.clone(), r.name))).unwrap();
        let (c, r) = s.send(&entry(&format!("https://github.com/zz-other/{url}"), 100)).await;
        assert_eq!((c, r["site_build_id"].as_str()), (201, Some(format!("zz-other-{taken}").as_str())));
    }

    #[test]
    fn only_public_repositories() {
        for ok in ["https://github.com/a/b", "https://git.example.org/a/b.git", "https://codeberg.org/a/b/"] {
            assert!(public_repo(ok).is_some(), "{ok}");
        }
        for bad in ["http://127.0.0.1/a/b", "https://localhost/a/b", "https://host.local/a/b", "https://u:p@github.com/a/b", "https://example.org:8080/a/b", "https://github.com/a",
            "https://gofile.io/d/x.zip", "ftp://github.com/a/b", "https://github.com/../b", "https://[::1]/a/b", "https://github.com/a/b?x=1"] {
            assert!(public_repo(bad).is_none(), "{bad}");
        }
    }

    #[tokio::test]
    async fn runs_are_shown_and_never_scored() {
        let s = site(Some("editor")).await;
        let before = s.standings().await;
        let scored = before.iter().find(|(_, v)| v[0] == 1).unwrap().0.clone();
        let had = s.get(&format!("/api/builds/{scored}")).await;
        let count = |d: &Value| d["benchmarks"][0]["detail"]["otherRuns"].as_array().map_or(0, Vec::len);
        let b = benchmark(&scored, json!([observation("7", "S", Some(5.04), 99.0), observation("7", "X", None, 3.0), observation("8", "X", Some(2.0), 3.0), observation("9", "S", None, 0.0)]), 100);
        let (c, r) = s.send(&b).await;
        assert_eq!((c, r), (201, json!({ "ok": true })));
        assert_eq!(s.send(&b).await, (200, json!({ "deduplicated": true })));

        let d = s.get(&format!("/api/builds/{scored}")).await;
        assert_eq!(count(&d), count(&had) + 2);
        let run = &d["benchmarks"][0]["detail"]["otherRuns"][count(&had)];
        assert_eq!((&run["avgFps"], &run["totalFrames"], &run["gpu"]), (&json!(5.0), &json!(9000), &json!("NVIDIA GeForce RTX 4070")));
        assert_eq!((&run["pair"]["consoleProfile"], &run["pair"]["avgFps"]), (&json!("Xbox Series X"), &json!(3.0)));
        assert_eq!(d["score"], had["score"]);
        assert_eq!(before, s.standings().await);
        // Nothing private is kept or shown.
        let kept: String = sqlx::query_scalar("SELECT shown FROM bot_bundles").fetch_one(&s.pool).await.unwrap();
        assert!(!kept.contains("secret line") && !kept.contains("tester_id"));

        // Newer replaces, older is stale.
        assert_eq!(s.send(&benchmark(&scored, json!([observation("7", "S", Some(6.0), 9.0)]), 300)).await.0, 201);
        assert_eq!(count(&s.get(&format!("/api/builds/{scored}")).await), count(&had) + 1);
        let (c, r) = s.send(&benchmark(&scored, json!([observation("7", "S", Some(7.0), 9.0)]), 200)).await;
        assert_eq!((c, r["error"].as_str()), (409, Some("stale_bundle")));

        // A changed builds.json leaves the bot's runs alone.
        sqlx::query("DELETE FROM meta WHERE key='seed_hash'").execute(&s.pool).await.unwrap();
        assert!(crate::seed::sync_if_changed(&s.pool).await.unwrap().is_some());
        assert_eq!(count(&s.get(&format!("/api/builds/{scored}")).await), count(&had) + 1);
        assert_eq!(before, s.standings().await);
    }

    #[tokio::test]
    async fn a_build_with_no_run_of_ours_shows_the_testers() {
        let s = site(Some("editor")).await;
        s.send(&entry("https://github.com/someone/newport", 100)).await;
        let obs = json!([observation("7", "S", Some(41.26), 40.0), observation("7", "X", Some(20.0), 19.0), observation("8", "S", None, 33.3)]);
        assert_eq!(s.send(&benchmark("newport", obs, 100)).await.0, 201);
        let d = s.get("/api/builds/newport").await;
        let b = &d["benchmarks"][0];
        // Series S from the pass with ray tracing at its lowest, Series X from the one with it on.
        let x = &b["detail"]["pair"];
        assert_eq!((&b["avgFps"], &b["sample"], &b["rayTracing"]), (&json!(41.3), &json!("full"), &json!("Lowest (fair test)")));
        assert_eq!((&x["avgFps"], &x["totalFrames"], &x["rayTracing"]), (&json!(19.0), &json!(5000), &json!("On (the console's own setting)")));
        assert_eq!((&b["title"], &x["title"]), (&json!("v1 · tester run (Series S)"), &json!("v1 · tester run (Series X, ray tracing on)")));
        // Series S without its pass: the bot's own figure, with no claim about ray tracing.
        let other = &b["detail"]["otherRuns"][0];
        assert_eq!((&other["avgFps"], &other["rayTracing"]), (&json!(33.3), &Value::Null));
        assert_eq!(b["detail"]["otherRuns"].as_array().unwrap().len(), 1);
        assert_eq!(b["medianMs"], 24.3);
        // Same fields as a run of ours.
        let ours: String = sqlx::query_scalar("SELECT build_id FROM benchmarks LIMIT 1").fetch_one(&s.pool).await.unwrap();
        let ours = s.get(&format!("/api/builds/{ours}")).await;
        for k in ours["benchmarks"][0].as_object().unwrap().keys() {
            assert!(b.get(k).is_some(), "{k}");
        }
        assert_eq!((&d["score"], &d["rank"], &d["benchmark"]), (&Value::Null, &Value::Null, &Value::Null));
        let (c, r) = s.send(&benchmark("newport", json!([]), 200)).await;
        assert_eq!((c, r["error"].as_str()), (400, Some("no_usable_runs")));
    }

    #[test]
    fn a_run_says_its_ray_tracing_commit_and_settings() {
        let mut o = observation("7", "S", Some(45.5), 45.5);
        let plain = shown_run(&o, 100).unwrap();
        assert_eq!((&plain["title"], &plain["rayTracing"]), (&json!("v1 · tester run (Series S)"), &json!("Lowest (fair test)")));
        assert!(plain["note"].as_str().unwrap().ends_with("not counted in the score."));
        o["observation"]["ray_tracing"] = json!("console");
        o["observation"]["commit"] = json!("fbf2a23");
        o["observation"]["settings"] = json!("unchecked");
        let run = shown_run(&o, 100).unwrap();
        assert_eq!((&run["title"], &run["rayTracing"]), (&json!("v1 · tester run (Series S, ray tracing on)"), &json!("On (the console's own setting)")));
        assert!(run["note"].as_str().unwrap().ends_with("Not verified: the bench kit could not check the console's settings. Commit fbf2a23."));
        o["observation"]["commit"] = json!("not a commit");
        o["observation"]["settings"] = json!("anything else");
        assert_eq!(shown_run(&o, 100).unwrap()["note"], plain["note"]);
    }

    #[tokio::test]
    async fn gates_are_recomputed() {
        let s = site(Some("editor")).await;
        let before = s.standings().await;
        s.send(&entry("https://github.com/someone/newport", 100)).await;
        for word in GATE_STATUSES {
            let p = if word == "fail" { 3.0 } else { 0.0 };
            assert_eq!(s.send(&integrity("newport", gates(word, "pass", p, 0.0), 100)).await, (200, json!({ "ok": true })), "{word}");
        }
        assert_eq!(s.send(&integrity("newport", gates("error", "pass", 0.0, 0.0), 100)).await, (200, json!({ "deduplicated": true })));
        for (payload, code) in [
            (gates("fail", "pass", 0.0, 0.0), "gate_penalty_mismatch"),
            (gates("pass", "pass", 0.0, 3.0), "gate_penalty_mismatch"),
            ({ let mut g = gates("fail", "fail", 3.0, 3.0); g["gate_penalties"]["total"] = json!(3); g }, "gate_penalty_mismatch"),
            (gates("hold", "pass", 0.0, 0.0), "invalid_gates"),
            (gates("PASS", "pass", 0.0, 0.0), "invalid_gates"),
            (json!({}), "invalid_gates"),
            ({ let mut g = gates("pass", "pass", 0.0, 0.0); g["client_totals"] = gates("fail", "pass", 3.0, 0.0); g }, "gate_totals_mismatch"),
        ] {
            let (c, r) = s.send(&integrity("newport", payload, 150)).await;
            assert_eq!((c, r["error"].as_str()), (400, Some(code)));
        }
        s.send(&integrity("newport", gates("pass", "fail", 0.0, 3.0), 200)).await;
        let i = &s.get("/api/builds/newport").await["fair"]["integrity"];
        assert_eq!((&i["gates"], &i["overall"]), (&json!({ "g1": "pass", "g2": "fail", "g3": "hold", "g4": "pass" }), &json!("reject")));
        assert_eq!(s.send(&integrity("newport", gates("pass", "warn", 0.0, 0.0), 199)).await.0, 409);

        // Our own check stays, and no other build changed.
        let ours = before.iter().find(|(_, v)| !v[4]["integrity"].is_null()).unwrap();
        s.send(&integrity(ours.0, gates("fail", "fail", 3.0, 3.0), 200)).await;
        assert_eq!(s.get(&format!("/api/builds/{}", ours.0)).await["fair"], ours.1[4]);
        let mut after = s.standings().await;
        after.remove("newport");
        assert_eq!(before, after);
    }

    #[tokio::test]
    async fn unknown_and_mismatched_builds() {
        let s = site(Some("editor")).await;
        assert_eq!(s.send(&integrity("nope", gates("pass", "pass", 0.0, 0.0), 1)).await.0, 404);
        let mut b = integrity("nope", gates("pass", "pass", 0.0, 0.0), 1);
        b["site_build_id"] = json!("other");
        assert_eq!(s.send(&b).await.1["error"], "wrong_bundle");
        let retired: String = sqlx::query_scalar("SELECT id FROM builds WHERE removed_at IS NOT NULL LIMIT 1").fetch_one(&s.pool).await.unwrap();
        assert_eq!(s.send(&integrity(&retired, gates("pass", "pass", 0.0, 0.0), 1)).await.1["error"], "build_retired");
        // Bigger than Axum's usual 2 MB.
        let mut o = observation("7", "S", Some(30.0), 30.0);
        o["payload_json"]["logs"]["game.log"] = json!("x".repeat(5_000_000));
        s.send(&entry("https://github.com/someone/newport", 100)).await;
        assert_eq!(s.send(&benchmark("newport", json!([o]), 1)).await.0, 201);
    }
}
