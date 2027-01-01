//! Public data API under /api/v1, for people we hand a key to. Read-only, curated and kept
//! stable (the /api/* routes are the site's own and may change). Every item carries `url`, the
//! actiVIty page it describes, so anything built on it links back to the site. Embeds (SVG
//! cards and an iframe page) live under /api/v1/embed.
//!
//! Keys: created with `POST /api/editor/keys` or `activity-server keys new [--embed] <name>`, stored as a
//! SHA-256 hash in `api_keys`, sent as `Authorization: Bearer <key>`, `X-API-Key: <key>` or
//! `?key=<key>` (embeds need the query form). Revoked keys stop working at once. `embed`-scope
//! keys (the ones pasted into other sites) only open /api/v1/embed/*.

use axum::{
    extract::{Path, Query, State},
    http::{header, HeaderMap, HeaderValue, Method, StatusCode},
    response::{IntoResponse, Response},
    routing::{delete, get, post},
    Json, Router,
};
use chrono::Utc;
use serde::Deserialize;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use sqlx::{AssertSqlSafe, SqlitePool};
use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};
use tower_http::cors::{Any, CorsLayer};

use crate::api::{check_editor, load_world, ranked, ApiError, AppState, EventRow, EVENT_SELECT};
use crate::embed::{self, CardRow, Theme};
use crate::score;

/// Shared state for the public API: per-key request counts and a short cache of rendered embeds.
#[derive(Clone)]
pub struct Public {
    per_minute: u32,
    windows: Arc<Mutex<HashMap<i64, (Instant, u32)>>>,
    embeds: Arc<Mutex<HashMap<String, (Instant, String)>>>,
    /// Uses per key since the last flush, with the last-used time. Embeds are fetched by every
    /// visitor of the page they sit on, so usage is written in batches, not per request.
    usage: Arc<Mutex<HashMap<i64, (i64, String)>>>,
}

const EMBED_TTL: Duration = Duration::from_secs(60);

/// What a key may load: `data` keys everything under /api/v1, `embed` keys only /api/v1/embed/*
/// (their key sits in other sites' page source, so it must not open the data endpoints).
#[derive(Clone, Copy, PartialEq)]
enum Need { Data, Embed }

impl Public {
    pub fn new(per_minute: u32) -> Self {
        Public { per_minute: per_minute.max(1), windows: Default::default(), embeds: Default::default(), usage: Default::default() }
    }

    fn used(&self, key_id: i64) {
        let now = Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Secs, true);
        let mut u = self.usage.lock().unwrap();
        let e = u.entry(key_id).or_insert((0, String::new()));
        e.0 += 1;
        e.1 = now;
    }

    /// Writes the counted uses to `api_keys` (last_used_at, uses).
    pub async fn flush(&self, pool: &SqlitePool) -> Result<(), sqlx::Error> {
        let batch: Vec<(i64, (i64, String))> = self.usage.lock().unwrap().drain().collect();
        for (id, (n, at)) in batch {
            sqlx::query("UPDATE api_keys SET last_used_at=?, uses=uses+? WHERE id=?").bind(&at).bind(n).bind(id).execute(pool).await?;
        }
        Ok(())
    }

    /// Flushes usage once a minute in the background.
    pub fn spawn_flusher(self, pool: SqlitePool) {
        tokio::spawn(async move {
            let mut tick = tokio::time::interval(Duration::from_secs(60));
            loop {
                tick.tick().await;
                if let Err(e) = self.flush(&pool).await {
                    tracing::warn!("could not save API key usage: {e}");
                }
            }
        });
    }

    /// Fixed one-minute window per key. Returns seconds to wait when the key is over its limit.
    fn hit(&self, key_id: i64) -> Result<(), u64> {
        let mut w = self.windows.lock().unwrap();
        let now = Instant::now();
        let e = w.entry(key_id).or_insert((now, 0));
        if now.duration_since(e.0) >= Duration::from_secs(60) {
            *e = (now, 0);
        }
        if e.1 >= self.per_minute {
            return Err(60u64.saturating_sub(now.duration_since(e.0).as_secs()).max(1));
        }
        e.1 += 1;
        Ok(())
    }

    fn cached(&self, k: &str) -> Option<String> {
        let c = self.embeds.lock().unwrap();
        c.get(k).filter(|(t, _)| t.elapsed() < EMBED_TTL).map(|(_, s)| s.clone())
    }

    fn store(&self, k: String, body: String) {
        let mut c = self.embeds.lock().unwrap();
        c.retain(|_, (t, _)| t.elapsed() < EMBED_TTL);
        c.insert(k, (Instant::now(), body));
    }
}

pub fn router(state: AppState) -> Router {
    // Anyone may call the API from a browser on another site; the key is what grants access.
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods([Method::GET])
        .allow_headers([header::AUTHORIZATION, header::HeaderName::from_static("x-api-key")]);
    let v1 = Router::new()
        .route("/api/v1", get(index))
        .route("/api/v1/summary", get(summary))
        .route("/api/v1/builds", get(builds))
        .route("/api/v1/builds/{id}", get(build))
        .route("/api/v1/activity", get(activity))
        .route("/api/v1/embed/top.svg", get(embed_top_svg))
        .route("/api/v1/embed/top.html", get(embed_top_html))
        .route("/api/v1/embed/builds/{file}", get(embed_build_svg))
        .layer(cors);
    Router::new()
        .merge(v1)
        .route("/api/editor/keys", post(create_key).get(list_keys))
        .route("/api/editor/keys/{id}", delete(revoke_key))
        .with_state(state)
}

// ---------------------------------------------------------------- keys

pub fn hash_key(key: &str) -> String {
    hex(&Sha256::digest(key.as_bytes()))
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// A new key: `act_` plus 32 random bytes in hex. Returns (key, prefix shown in lists).
pub fn generate_key() -> (String, String) {
    let mut buf = [0u8; 32];
    getrandom::fill(&mut buf).expect("the OS random source failed");
    let key = format!("act_{}", hex(&buf));
    let prefix = key[..12].to_string();
    (key, prefix)
}

/// Stores a new key for `name` and returns the full key (only ever shown here).
/// `scope` is "data" (all of /api/v1) or "embed" (embeds only).
pub async fn create(pool: &SqlitePool, name: &str, scope: &str) -> Result<(i64, String), sqlx::Error> {
    let (key, prefix) = generate_key();
    let now = Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Secs, true);
    let r = sqlx::query("INSERT INTO api_keys (name, scope, prefix, key_hash, created_at) VALUES (?,?,?,?,?)")
        .bind(name).bind(scope).bind(&prefix).bind(hash_key(&key)).bind(&now)
        .execute(pool).await?;
    Ok((r.last_insert_rowid(), key))
}

pub async fn list(pool: &SqlitePool) -> Result<Vec<Value>, sqlx::Error> {
    let rows: Vec<(i64, String, String, String, String, Option<String>, Option<String>, i64)> = sqlx::query_as(
        "SELECT id, name, scope, prefix, created_at, revoked_at, last_used_at, uses FROM api_keys ORDER BY id",
    ).fetch_all(pool).await?;
    Ok(rows.into_iter().map(|(id, name, scope, prefix, created, revoked, used, uses)| json!({
        "id": id, "name": name, "scope": scope, "prefix": prefix, "createdAt": created, "revokedAt": revoked, "lastUsedAt": used, "uses": uses,
    })).collect())
}

/// Revokes a key. Returns false if there is no such key or it was already revoked.
pub async fn revoke(pool: &SqlitePool, id: i64) -> Result<bool, sqlx::Error> {
    let now = Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Secs, true);
    let r = sqlx::query("UPDATE api_keys SET revoked_at=? WHERE id=? AND revoked_at IS NULL").bind(&now).bind(id).execute(pool).await?;
    Ok(r.rows_affected() > 0)
}

#[derive(Deserialize, Default)]
struct KeyQuery {
    key: Option<String>,
}

fn given_key(h: &HeaderMap, q: &KeyQuery) -> Option<String> {
    let hdr = |k: &str| h.get(k).and_then(|v| v.to_str().ok()).map(|v| v.trim().to_string());
    hdr("authorization")
        .and_then(|v| v.strip_prefix("Bearer ").map(|s| s.trim().to_string()))
        .or_else(|| hdr("x-api-key"))
        .or_else(|| q.key.clone())
        .filter(|k| !k.is_empty())
}

/// Checks the key, counts the request and applies the rate limit (`limit=false` for cached embeds).
async fn authorize(st: &AppState, h: &HeaderMap, q: &KeyQuery, need: Need, limit: bool) -> Result<i64, ApiError> {
    let Some(key) = given_key(h, q) else {
        return Err(ApiError(StatusCode::UNAUTHORIZED, "This API needs a key. Send it as \"Authorization: Bearer <key>\" or ?key=<key>. Ask the actiVIty team for one.".into()));
    };
    let row: Option<(i64, String, Option<String>)> = sqlx::query_as("SELECT id, scope, revoked_at FROM api_keys WHERE key_hash=?")
        .bind(hash_key(&key)).fetch_optional(&st.pool).await?;
    let id = match row {
        Some((_, scope, None)) if need == Need::Data && scope != "data" => {
            return Err(ApiError(StatusCode::FORBIDDEN, "This key only loads embeds (/api/v1/embed/...). Ask the actiVIty team for a data key.".into()));
        }
        Some((id, _, None)) => id,
        Some((_, _, Some(_))) => return Err(ApiError(StatusCode::UNAUTHORIZED, "This key has been revoked. Ask the actiVIty team for a new one.".into())),
        None => return Err(ApiError(StatusCode::UNAUTHORIZED, "That key is not right. Check it and try again.".into())),
    };
    if limit {
        if let Err(wait) = st.public.hit(id) {
            return Err(ApiError(StatusCode::TOO_MANY_REQUESTS, format!("Too many requests with this key. Try again in {wait} seconds.")));
        }
    }
    st.public.used(id);
    Ok(id)
}

#[derive(Deserialize)]
struct NewKey {
    name: String,
    #[serde(default)]
    scope: Option<String>,
}

/// Checks a key name and scope from the editor API or the CLI.
pub fn check_new_key(name: &str, scope: &str) -> Result<(), &'static str> {
    if name.is_empty() || name.chars().count() > 80 {
        return Err("Give the key a name (who it is for), up to 80 characters.");
    }
    if scope != "data" && scope != "embed" {
        return Err("Scope must be \"data\" (all of /api/v1) or \"embed\" (embeds only).");
    }
    Ok(())
}

async fn create_key(State(st): State<AppState>, h: HeaderMap, Json(n): Json<NewKey>) -> Result<Json<Value>, ApiError> {
    check_editor(&st, &h)?;
    let name = n.name.trim();
    let scope = n.scope.as_deref().unwrap_or("data");
    check_new_key(name, scope).map_err(|m| ApiError(StatusCode::BAD_REQUEST, m.into()))?;
    let (id, key) = create(&st.pool, name, scope).await?;
    Ok(Json(json!({ "id": id, "name": name, "scope": scope, "key": key, "note": "Copy this key now. Only its hash is stored, so it cannot be shown again." })))
}

async fn list_keys(State(st): State<AppState>, h: HeaderMap) -> Result<Json<Value>, ApiError> {
    check_editor(&st, &h)?;
    Ok(Json(json!({ "keys": list(&st.pool).await? })))
}

async fn revoke_key(State(st): State<AppState>, h: HeaderMap, Path(id): Path<i64>) -> Result<Json<Value>, ApiError> {
    check_editor(&st, &h)?;
    Ok(Json(json!({ "revoked": revoke(&st.pool, id).await? })))
}

// ---------------------------------------------------------------- shaping

/// Public origin: SITE_URL, else the request's (forwarded) host. Same rule as og.rs.
fn origin(st: &AppState, h: &HeaderMap) -> String {
    origin_from(st.site_url.as_deref(), h)
}

fn origin_from(site_url: Option<&str>, h: &HeaderMap) -> String {
    if let Some(u) = site_url {
        return u.to_string();
    }
    let g = |k: &str| h.get(k).and_then(|v| v.to_str().ok()).map(|v| v.split(',').next().unwrap_or("").trim().to_string()).filter(|v| !v.is_empty());
    // Without SITE_URL these headers come from the client, so only plain values are used.
    let host = g("x-forwarded-host").or_else(|| g("host"))
        .filter(|v| v.len() <= 253 && v.chars().all(|c| c.is_ascii_alphanumeric() || ".:-[]".contains(c)))
        .unwrap_or_else(|| "localhost".into());
    let proto = match g("x-forwarded-proto").as_deref() { Some("https") => "https", _ => "http" };
    format!("{proto}://{host}")
}

pub(crate) fn enc(s: &str) -> String {
    s.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-_.~".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect()
}

fn build_url(o: &str, id: &str) -> String {
    format!("{o}/builds/{}", enc(id))
}

/// The stable public shape of a build, from `api::summary`'s JSON.
fn public_build(o: &str, b: &Value) -> Value {
    let id = b["id"].as_str().unwrap_or_default();
    json!({
        "id": id, "name": b["name"], "author": b["author"], "avatarUrl": b["avatarUrl"],
        "rank": b.get("rank").cloned().unwrap_or(Value::Null),
        "score": b["score"]["value"], "scoreDelta": b["scoreDelta"],
        "confidence": b["score"]["confidence"], "coverage": b["score"]["coverage"],
        "status": b["status"], "verified": b["verified"],
        "vendors": b["vendors"], "os": b["os"], "summary": b["summary"],
        "benchmark": if b["benchmark"].is_null() { Value::Null } else {
            json!({ "gpu": b["benchmark"]["gpu"], "avgFps": b["benchmark"]["avgFps"], "referenceRig": b["benchmark"]["referenceRig"] })
        },
        "repo": if b["repo"].is_null() { Value::Null } else {
            json!({ "url": b["repo"]["webUrl"], "stars": b["repo"]["stars"], "lastEventAt": b["repo"]["lastEventAt"], "eventsLast7d": b["repo"]["eventsLast7d"] })
        },
        "updatedAt": b["updatedAt"], "retiredAt": b["removedAt"],
        "url": build_url(o, id),
    })
}

fn public_event(o: &str, e: &EventRow) -> Value {
    let v = serde_json::to_value(e).unwrap_or(Value::Null);
    let url = match v["buildId"].as_str() {
        Some(id) => format!("{o}/activity?build={}", enc(id)),
        None => format!("{o}/activity"),
    };
    json!({
        "id": v["id"], "kind": v["kind"], "title": v["title"], "actor": v["actor"],
        "createdAt": v["createdAt"], "timeIsEstimate": v["timeIsEstimate"],
        "build": v["buildId"].as_str().map(|id| json!({ "id": id, "name": v["buildName"], "url": build_url(o, id) })),
        "sourceUrl": v["url"],
        "url": url,
    })
}

fn ok(v: Value) -> Response {
    ([(header::CACHE_CONTROL, HeaderValue::from_static("private, max-age=60"))], Json(v)).into_response()
}

// ---------------------------------------------------------------- endpoints

async fn index(State(st): State<AppState>, h: HeaderMap, Query(q): Query<KeyQuery>) -> Result<Response, ApiError> {
    authorize(&st, &h, &q, Need::Data, true).await?;
    let o = origin(&st, &h);
    Ok(ok(json!({
        "name": "actiVIty public API", "version": 1, "url": format!("{o}/"),
        "rateLimitPerMinute": st.public.per_minute,
        "endpoints": {
            "summary": format!("{o}/api/v1/summary"),
            "builds": format!("{o}/api/v1/builds"),
            "build": format!("{o}/api/v1/builds/{{id}}"),
            "activity": format!("{o}/api/v1/activity"),
            "embedTopSvg": format!("{o}/api/v1/embed/top.svg?key={{key}}"),
            "embedTopHtml": format!("{o}/api/v1/embed/top.html?key={{key}}"),
            "embedBuildSvg": format!("{o}/api/v1/embed/builds/{{id}}.svg?key={{key}}"),
        },
    })))
}

async fn summary(State(st): State<AppState>, h: HeaderMap, Query(q): Query<KeyQuery>) -> Result<Response, ApiError> {
    authorize(&st, &h, &q, Need::Data, true).await?;
    let o = origin(&st, &h);
    let w = load_world(&st.pool).await?;
    let list = ranked(&w, false);
    let best = |vendor: &str| {
        list.iter().filter(|b| b["verified"] == json!(true) && b["vendors"].as_array().is_some_and(|a| a.contains(&json!(vendor))))
            .max_by_key(|b| b["score"]["value"].as_i64().unwrap_or(-1))
            .map(|b| public_build(&o, b))
    };
    let week_ago = (Utc::now() - chrono::Duration::days(7)).to_rfc3339_opts(chrono::SecondsFormat::Secs, true);
    let (events_7d,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM events WHERE baseline=0 AND created_at >= ?").bind(&week_ago).fetch_one(&st.pool).await?;
    let recent = sqlx::query_as::<_, EventRow>(AssertSqlSafe(format!("{EVENT_SELECT} WHERE e.baseline=0 ORDER BY e.created_at DESC LIMIT 10"))).fetch_all(&st.pool).await?;
    Ok(ok(json!({
        "counts": {
            "builds": list.len(),
            "verified": list.iter().filter(|b| b["verified"] == json!(true)).count(),
            "benchmarked": list.iter().filter(|b| !b["benchmark"].is_null()).count(),
            "eventsLast7d": events_7d,
        },
        "bestVerified": { "nvidia": best("nvidia"), "amd": best("amd") },
        "top": list.iter().take(5).map(|b| public_build(&o, b)).collect::<Vec<_>>(),
        "recentActivity": recent.iter().map(|e| public_event(&o, e)).collect::<Vec<_>>(),
        "generatedAt": Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Secs, true),
        "url": format!("{o}/"),
    })))
}

#[derive(Deserialize)]
struct BuildsQuery {
    key: Option<String>,
    #[serde(default)]
    retired: Option<bool>,
}

async fn builds(State(st): State<AppState>, h: HeaderMap, Query(q): Query<BuildsQuery>) -> Result<Response, ApiError> {
    authorize(&st, &h, &KeyQuery { key: q.key.clone() }, Need::Data, true).await?;
    let o = origin(&st, &h);
    let w = load_world(&st.pool).await?;
    let list: Vec<Value> = ranked(&w, q.retired.unwrap_or(false)).iter().map(|b| public_build(&o, b)).collect();
    Ok(ok(json!({ "builds": list, "url": format!("{o}/builds") })))
}

async fn build(State(st): State<AppState>, h: HeaderMap, Path(id): Path<String>, Query(q): Query<KeyQuery>) -> Result<Response, ApiError> {
    authorize(&st, &h, &q, Need::Data, true).await?;
    let o = origin(&st, &h);
    let w = load_world(&st.pool).await?;
    let Some(b) = ranked(&w, true).into_iter().find(|b| b["id"] == json!(id)) else {
        return Err(ApiError(StatusCode::NOT_FOUND, format!("No build called \"{id}\". GET /api/v1/builds lists them.")));
    };
    let bench = w.bench.get(&id);
    let history: Vec<Value> = w.snaps.get(&id).into_iter().flatten().map(|s| json!({
        "recordedAt": s.recorded_at, "score": score::compute(&crate::api::inputs(s, bench)).value,
        "status": s.status, "verified": s.verified, "reason": s.reason,
    })).collect();
    let events = match w.repos.get(&id) {
        Some(r) => sqlx::query_as::<_, EventRow>(AssertSqlSafe(format!("{EVENT_SELECT} WHERE e.repo_key=? AND e.baseline=0 ORDER BY e.created_at DESC LIMIT 20")))
            .bind(&r.key).fetch_all(&st.pool).await?,
        None => vec![],
    };
    let mut v = public_build(&o, &b);
    v["scoreParts"] = json!(b["score"]["parts"].as_array().map(|ps| ps.iter().map(|p| json!({
        "key": p["key"], "weight": p["weight"], "value": p["value"], "basis": p["basis"],
    })).collect::<Vec<_>>()));
    v["latestBenchmark"] = bench.map(|x| json!({
        "recordedAt": x.recorded_at, "gpu": x.gpu, "cpu": x.cpu, "resolution": x.resolution, "upscaling": x.upscaling,
        "frameGen": x.frame_gen, "rayTracing": x.ray_tracing, "avgFps": x.avg_fps, "low1Fps": x.low1_fps, "totalFrames": x.total_frames,
    })).unwrap_or(Value::Null);
    v["history"] = json!(history);
    v["recentActivity"] = json!(events.iter().map(|e| public_event(&o, e)).collect::<Vec<_>>());
    Ok(ok(v))
}

#[derive(Deserialize)]
struct ActivityQuery {
    key: Option<String>,
    build: Option<String>,
    kind: Option<String>,
    before: Option<String>,
    limit: Option<i64>,
}

async fn activity(State(st): State<AppState>, h: HeaderMap, Query(q): Query<ActivityQuery>) -> Result<Response, ApiError> {
    authorize(&st, &h, &KeyQuery { key: q.key.clone() }, Need::Data, true).await?;
    let o = origin(&st, &h);
    let limit = q.limit.unwrap_or(25).clamp(1, 100);
    let mut sql = format!("{EVENT_SELECT} WHERE e.baseline=0");
    if q.build.is_some() { sql.push_str(" AND r.build_id = ?"); }
    if q.kind.is_some() { sql.push_str(" AND e.kind = ?"); }
    if q.before.is_some() { sql.push_str(" AND e.created_at < ?"); }
    sql.push_str(" ORDER BY e.created_at DESC LIMIT ?");
    let mut query = sqlx::query_as::<_, EventRow>(AssertSqlSafe(sql));
    if let Some(b) = &q.build { query = query.bind(b); }
    if let Some(k) = &q.kind { query = query.bind(k); }
    if let Some(b) = &q.before { query = query.bind(b); }
    let mut events = query.bind(limit + 1).fetch_all(&st.pool).await?;
    let more = events.len() as i64 > limit;
    events.truncate(limit as usize);
    let page = match &q.build { Some(b) => format!("{o}/activity?build={}", enc(b)), None => format!("{o}/activity") };
    Ok(ok(json!({
        "events": events.iter().map(|e| public_event(&o, e)).collect::<Vec<_>>(),
        "nextBefore": if more { events.last().map(|e| e.created_at.clone()) } else { None },
        "url": page,
    })))
}

// ---------------------------------------------------------------- embeds

#[derive(Deserialize)]
struct EmbedQuery {
    key: Option<String>,
    theme: Option<String>,
    limit: Option<usize>,
}

fn card_row(b: &Value) -> CardRow {
    CardRow {
        id: b["id"].as_str().unwrap_or_default().into(),
        rank: b.get("rank").and_then(|r| r.as_i64()),
        name: b["name"].as_str().unwrap_or_default().into(),
        author: b["author"].as_str().unwrap_or_default().into(),
        score: b["score"]["value"].as_i64(),
        status: b["status"].as_str().map(String::from),
        verified: b["verified"] == json!(true),
        confidence: b["score"]["confidence"].as_str().map(String::from),
    }
}

fn embed_response(kind: &'static str, body: String) -> Response {
    (
        [
            (header::CONTENT_TYPE, HeaderValue::from_static(kind)),
            (header::CACHE_CONTROL, HeaderValue::from_static("public, max-age=60")),
            (header::ACCESS_CONTROL_ALLOW_ORIGIN, HeaderValue::from_static("*")),
        ],
        body,
    ).into_response()
}

/// Embeds are fetched by every visitor of the page they sit on, so they are cached for a minute
/// and served from the cache without counting against the key's rate limit.
async fn embed_body<F>(st: &AppState, h: &HeaderMap, q: &EmbedQuery, cache_key: String, render: F) -> Result<String, ApiError>
where
    F: AsyncFnOnce() -> Result<String, ApiError>,
{
    let kq = KeyQuery { key: q.key.clone() };
    if let Some(body) = st.public.cached(&cache_key) {
        authorize(st, h, &kq, Need::Embed, false).await?;
        return Ok(body);
    }
    authorize(st, h, &kq, Need::Embed, true).await?;
    let body = render().await?;
    st.public.store(cache_key, body.clone());
    Ok(body)
}

async fn embed_top_svg(State(st): State<AppState>, h: HeaderMap, Query(q): Query<EmbedQuery>) -> Result<Response, ApiError> {
    let theme = Theme::parse(q.theme.as_deref());
    let n = q.limit.unwrap_or(5).clamp(1, 10);
    let body = embed_body(&st, &h, &q, format!("top.svg:{theme:?}:{n}"), async || {
        let w = load_world(&st.pool).await?;
        let rows: Vec<CardRow> = ranked(&w, false).iter().take(n).map(card_row).collect();
        Ok(embed::top_svg(&rows, theme))
    }).await?;
    Ok(embed_response("image/svg+xml; charset=utf-8", body))
}

async fn embed_top_html(State(st): State<AppState>, h: HeaderMap, Query(q): Query<EmbedQuery>) -> Result<Response, ApiError> {
    let theme = Theme::parse(q.theme.as_deref());
    let n = q.limit.unwrap_or(5).clamp(1, 10);
    let o = origin(&st, &h);
    let body = embed_body(&st, &h, &q, format!("top.html:{theme:?}:{n}:{o}"), async || {
        let w = load_world(&st.pool).await?;
        let rows: Vec<CardRow> = ranked(&w, false).iter().take(n).map(card_row).collect();
        Ok(embed::top_html(&rows, theme, &o))
    }).await?;
    Ok(embed_response("text/html; charset=utf-8", body))
}

async fn embed_build_svg(State(st): State<AppState>, h: HeaderMap, Path(file): Path<String>, Query(q): Query<EmbedQuery>) -> Result<Response, ApiError> {
    let Some(id) = file.strip_suffix(".svg").map(String::from) else {
        return Err(ApiError(StatusCode::NOT_FOUND, "Build cards end in .svg, e.g. /api/v1/embed/builds/<id>.svg".into()));
    };
    let theme = Theme::parse(q.theme.as_deref());
    let body = embed_body(&st, &h, &q, format!("build.svg:{theme:?}:{id}"), async || {
        let w = load_world(&st.pool).await?;
        let Some(b) = ranked(&w, true).into_iter().find(|b| b["id"] == json!(id)) else {
            return Err(ApiError(StatusCode::NOT_FOUND, format!("No build called \"{id}\".")));
        };
        Ok(embed::build_svg(&card_row(&b), theme))
    }).await?;
    Ok(embed_response("image/svg+xml; charset=utf-8", body))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_are_random_and_hash_stable() {
        let (a, pa) = generate_key();
        let (b, _) = generate_key();
        assert_ne!(a, b);
        assert!(a.starts_with("act_") && a.len() == 68 && a.starts_with(&pa));
        assert_eq!(hash_key(&a), hash_key(&a));
        assert_eq!(hash_key("abc"), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
    }

    #[test]
    fn rate_limit_per_key() {
        let p = Public::new(2);
        assert!(p.hit(1).is_ok() && p.hit(1).is_ok());
        assert!(p.hit(1).is_err());
        assert!(p.hit(2).is_ok());
    }

    #[test]
    fn key_from_header_or_query() {
        let mut h = HeaderMap::new();
        assert_eq!(given_key(&h, &KeyQuery { key: Some("q".into()) }).as_deref(), Some("q"));
        h.insert("x-api-key", HeaderValue::from_static("x"));
        assert_eq!(given_key(&h, &KeyQuery::default()).as_deref(), Some("x"));
        h.insert("authorization", HeaderValue::from_static("Bearer b"));
        assert_eq!(given_key(&h, &KeyQuery { key: Some("q".into()) }).as_deref(), Some("b"));
    }

    #[test]
    fn new_key_checks() {
        assert!(check_new_key("Partner", "data").is_ok() && check_new_key("Site", "embed").is_ok());
        assert!(check_new_key("", "data").is_err() && check_new_key("x", "admin").is_err());
        assert!(check_new_key(&"x".repeat(81), "data").is_err());
    }

    #[test]
    fn origin_ignores_odd_headers() {
        let mut h = HeaderMap::new();
        h.insert("host", HeaderValue::from_static("evil.test/\"><x"));
        h.insert("x-forwarded-proto", HeaderValue::from_static("javascript"));
        assert_eq!(origin_from(None, &h), "http://localhost");
        h.insert("host", HeaderValue::from_static("activity.example:8080"));
        h.insert("x-forwarded-proto", HeaderValue::from_static("https"));
        assert_eq!(origin_from(None, &h), "https://activity.example:8080");
        assert_eq!(origin_from(Some("https://site"), &h), "https://site");
    }

    #[test]
    fn urls_are_encoded() {
        assert_eq!(build_url("https://s", "a b/c"), "https://s/builds/a%20b%2Fc");
    }
}
