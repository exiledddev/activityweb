//! Import of the BuildWatch VI data set (research/buildwatch/builds.json).
//!
//! First run (`seed_if_empty`): everything is copied, including the score history rebuilt
//! from websiteport's git log and the builds BuildWatch removed, so actiVIty starts with the
//! full record.
//!
//! Later runs (`sync_if_changed`): when the embedded file differs from the one the database
//! last saw, new builds are added and changed builds get new rows. Nothing is deleted.

use anyhow::{Context, Result};
use chrono::{DateTime, Utc};
use serde_json::Value;
use sqlx::SqlitePool;
use std::collections::HashMap;

pub const BUILDWATCH_JSON: &str = include_str!("../../research/buildwatch/builds.json");

pub fn to_utc(s: &str) -> String {
    DateTime::parse_from_rfc3339(s)
        .map(|d| d.with_timezone(&Utc).to_rfc3339_opts(chrono::SecondsFormat::Secs, true))
        .unwrap_or_else(|_| s.to_string())
}

/// "85%" -> 85, "27.3" -> 27.3, "N/A" -> None
pub fn metric(v: Option<&Value>) -> Option<f64> {
    match v? {
        Value::Number(n) => n.as_f64(),
        Value::String(s) => s.trim().trim_end_matches('%').trim().parse::<f64>().ok(),
        _ => None,
    }
}

pub fn slug(s: &str) -> String {
    let mut out = String::new();
    let mut dash = false;
    for c in s.to_lowercase().chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c);
            dash = false;
        } else if !dash && !out.is_empty() {
            out.push('-');
            dash = true;
        }
    }
    out.trim_end_matches('-').to_string()
}

pub struct RepoRef {
    pub key: String,
    pub host: String,
    pub kind: &'static str,
    pub owner: String,
    pub name: String,
    pub web_url: String,
    pub untracked_reason: Option<String>,
}

/// Work out where a build's source lives and whether we can follow it.
/// `renderRes`: the internal render size a build uses by default when it is below the game's own ("540p"), or in the
/// fair run when it is above it ("1080p").
fn render_res(p: &Value) -> Option<String> {
    p["renderRes"].as_str().map(str::trim).filter(|s| !s.is_empty()).map(String::from)
}

/// `fair`: the fair test's notes for a build, kept as its JSON text: `defaultConfig` (its default config's departures
/// from the console), `points` (each fidelity penalty), `adjustments` (parts we set by hand, and why) as lists of
/// strings, `basis` (where its numbers come from), and the old-test marks `oldTest`, `oldTestUntil` and `oldTestFps`. Other keys, empty strings and non-strings are dropped; an
/// object with none left is stored as NULL.
fn fair(p: &Value) -> Option<String> {
    let f = p["fair"].as_object()?;
    let mut out = serde_json::Map::new();
    for k in ["defaultConfig", "points", "adjustments"] {
        let Some(list) = f.get(k).and_then(Value::as_array) else { continue };
        let items: Vec<Value> = list.iter().filter_map(Value::as_str).map(str::trim).filter(|s| !s.is_empty()).map(Value::from).collect();
        if !items.is_empty() {
            out.insert(k.into(), Value::Array(items));
        }
    }
    if let Some(s) = f.get("basis").and_then(Value::as_str).map(str::trim).filter(|s| !s.is_empty()) {
        out.insert("basis".into(), Value::from(s));
    }
    // Only old-test results so far (no score), or old-test rows up to a moment: see api::OldTest.
    if f.get("oldTest") == Some(&Value::Bool(true)) {
        out.insert("oldTest".into(), Value::Bool(true));
    }
    if let Some(s) = f.get("oldTestUntil").and_then(Value::as_str).filter(|s| !s.is_empty()) {
        out.insert("oldTestUntil".into(), Value::from(to_utc(s)));
    }
    if let Some(n) = f.get("oldTestFps").and_then(Value::as_f64) {
        out.insert("oldTestFps".into(), Value::from(n));
    }
    if let Some(i) = integrity(f.get("integrity")) {
        out.insert("integrity".into(), i);
    }
    (!out.is_empty()).then(|| Value::Object(out).to_string())
}

/// `fair.integrity`: the 4-gate runtime-integrity check (15 Dec 2026). `gates` maps g1..g4 to "pass", "fail" or
/// "hold" (not verified yet); `overall` is "pass", "reject" or "hold"; `version`, `checkedBy` and `notes` say what was
/// checked and how. `v4` is the same under the gate rules v4 (1 Jan 2027, see `gates`). Unknown gate names or values are dropped; with no gate and no overall left it is left out.
fn integrity(v: Option<&Value>) -> Option<Value> {
    let i = v?.as_object()?;
    let mut gates = serde_json::Map::new();
    if let Some(g) = i.get("gates").and_then(Value::as_object) {
        for k in ["g1", "g2", "g3", "g4"] {
            if let Some(s) = g.get(k).and_then(Value::as_str).filter(|s| matches!(*s, "pass" | "fail" | "hold")) {
                gates.insert(k.into(), Value::from(s));
            }
        }
    }
    let overall = i.get("overall").and_then(Value::as_str).filter(|s| matches!(*s, "pass" | "reject" | "hold"));
    let v4 = crate::gates::clean(&i.get("v4").cloned().unwrap_or(Value::Null));
    if gates.is_empty() && overall.is_none() && v4.is_none() {
        return None;
    }
    let mut out = serde_json::Map::new();
    out.insert("gates".into(), Value::Object(gates));
    if let Some(v4) = v4 {
        out.insert("v4".into(), v4);
    }
    if let Some(o) = overall {
        out.insert("overall".into(), Value::from(o));
    }
    for k in ["version", "checkedBy"] {
        if let Some(s) = i.get(k).and_then(Value::as_str).map(str::trim).filter(|s| !s.is_empty()) {
            out.insert(k.into(), Value::from(s));
        }
    }
    if let Some(list) = i.get("notes").and_then(Value::as_array) {
        let items: Vec<Value> = list.iter().filter_map(Value::as_str).map(str::trim).filter(|s| !s.is_empty()).map(Value::from).collect();
        if !items.is_empty() {
            out.insert("notes".into(), Value::Array(items));
        }
    }
    Some(Value::Object(out))
}

/// `consoleFps`: average FPS per console profile, kept as its JSON text. Entries without a known console or a
/// number are dropped; an empty list is stored as NULL.
fn console_fps(p: &Value) -> Option<String> {
    let list: Vec<Value> = p["consoleFps"].as_array()?.iter()
        .filter(|e| matches!(e["console"].as_str(), Some("series-s" | "series-x")) && e["fps"].is_number())
        .cloned().collect();
    (!list.is_empty()).then(|| Value::Array(list).to_string())
}

/// File hosts and archive links: the build's source as a download, not a repository with an API.
pub fn is_archive(host: &str, rest: &str) -> bool {
    let path = rest.split(['?', '#']).next().unwrap_or("").to_lowercase();
    host == "gofile.io"
        || host.ends_with("fluxerusercontent.com")
        || [".zip", ".7z", ".rar", ".tar.gz", ".tgz"].iter().any(|e| path.ends_with(e))
}

/// Hosts that run GitLab (`/api/v4`). Nothing in a URL says so, so other self-hosted ones are added here.
fn is_gitlab(host: &str) -> bool {
    matches!(host, "gitlab.com" | "gitgud.io") || host.starts_with("gitlab.")
}

pub fn repo_ref(url: &str) -> Option<RepoRef> {
    let rest = url.strip_prefix("https://").or_else(|| url.strip_prefix("http://"))?;
    let mut parts = rest.split('/').filter(|p| !p.is_empty());
    let host = parts.next()?.to_lowercase();
    let (owner, name) = if is_gitlab(&host) {
        // Projects can sit in nested groups (group/sub/project); pages inside one follow a "-" part.
        let path: Vec<&str> = parts.take_while(|p| *p != "-").collect();
        let (name, groups) = path.split_last().map_or(("", &[][..]), |(n, g)| (*n, g));
        (groups.join("/"), name.trim_end_matches(".git").to_string())
    } else {
        (parts.next().unwrap_or("").to_string(), parts.next().unwrap_or("").trim_end_matches(".git").to_string())
    };
    let (kind, reason): (&'static str, Option<String>) = match host.as_str() {
        "github.com" if !owner.is_empty() && !name.is_empty() => ("github", None),
        "discord.gg" | "fluxer.gg" => (
            "untracked",
            Some(format!("Shared through an invite link on {host}, which has no public activity feed.")),
        ),
        "anonymous.4open.science" => ("untracked", Some("Hosted as an anonymous snapshot, which has no activity feed.".into())),
        // A source archive to download (CNF's src.zip on Fluxer's file host, GIMZZY's on gofile): not a repository.
        _ if is_archive(&host, rest) => ("untracked", Some("A source code download (archive file), which has no activity feed.".into())),
        h if is_gitlab(h) && !owner.is_empty() && !name.is_empty() => ("gitlab", None),
        _ if !owner.is_empty() && !name.is_empty() => ("gitea", None),
        _ => ("untracked", Some(format!("{host} has no repository API we can read."))),
    };
    let key = if kind == "untracked" { format!("{host}/{}", rest.split_once('/').map(|x| x.1).unwrap_or("")) } else { format!("{host}/{owner}/{name}") };
    let web_url = if kind == "untracked" { url.to_string() } else { format!("https://{host}/{owner}/{name}") };
    Some(RepoRef { key: key.trim_end_matches('/').to_string(), host, kind, owner, name, web_url, untracked_reason: reason })
}

struct Snap {
    at: String,
    source_ref: Option<String>,
    score: Option<i64>,
    status: String,
    verified: bool,
    fps: Option<f64>,
    stability: Option<f64>,
    graphics: Option<f64>,
    story: Option<f64>,
    /// The fair runs behind the score (`fair.consoleRuns`), see `cards`.
    runs: Option<String>,
}

fn snap_from_history(h: &Value) -> Snap {
    Snap {
        at: to_utc(h["at"].as_str().unwrap_or_default()),
        source_ref: h["commit"].as_str().map(String::from),
        score: h["score"].as_i64(),
        status: h["status"].as_str().unwrap_or("Playable").to_string(),
        verified: h["verified"].as_bool().unwrap_or(false),
        fps: metric(h.get("fps")),
        stability: metric(h.get("stability")),
        graphics: metric(h.get("graphics")),
        story: metric(h.get("story")),
        runs: crate::cards::clean(&h["consoleRuns"]),
    }
}

fn snap_from_record(r: &Value, at: &str) -> Snap {
    let m = &r["metrics"];
    Snap {
        at: to_utc(at),
        source_ref: None,
        score: r["score"].as_i64(),
        status: r["status"].as_str().unwrap_or("Playable").to_string(),
        verified: r["verified"].as_bool().unwrap_or(false),
        fps: metric(m.get("fps")),
        stability: metric(m.get("stability")),
        graphics: metric(m.get("graphics")),
        story: metric(m.get("story")),
        runs: crate::cards::clean(&r["fair"]["consoleRuns"]),
    }
}

fn same(a: &Snap, b: &Snap) -> bool {
    a.score == b.score && a.status == b.status && a.verified == b.verified && a.fps == b.fps
        && a.stability == b.stability && a.graphics == b.graphics && a.story == b.story && a.runs == b.runs
}

/// BuildWatch stored icons as `github.com/<user>.png` redirects or paths relative to its own site.
/// Store direct URLs instead: GitHub's avatar host, and the BuildWatch repo for relative files.
pub fn avatar(v: Option<&str>) -> Option<String> {
    let v = v?.trim();
    if v.is_empty() {
        return None;
    }
    if let Some(rest) = v.strip_prefix("https://github.com/") {
        if let Some((user, _)) = rest.split_once(".png") {
            if !user.contains('/') {
                return Some(format!("https://avatars.githubusercontent.com/{user}?s=96"));
            }
        }
    }
    if v.starts_with("http://") || v.starts_with("https://") {
        return Some(v.to_string());
    }
    Some(format!("https://raw.githubusercontent.com/Traizeryt/websiteport/main/{}", v.trim_start_matches("./")))
}

/// `vendor` is a string (`"nvidia"`, `"amd"`, `"both"`, `"nvidia+amd"`) or an array of them
/// (JAXE: `["nvidia", "amd"]`). Missing or empty means NVIDIA.
fn vendors(v: &Value) -> String {
    let mut list: Vec<&str> = Vec::new();
    let mut add = |s: &str| {
        let parts: &[&str] = match s.trim() { "both" | "nvidia+amd" => &["nvidia", "amd"], "nvidia" => &["nvidia"], "amd" => &["amd"], _ => &[] };
        for p in parts {
            if !list.contains(p) { list.push(p); }
        }
    };
    match v {
        Value::Array(items) => items.iter().filter_map(Value::as_str).for_each(&mut add),
        Value::String(s) => add(s),
        _ => {}
    }
    if list.is_empty() { list.push("nvidia"); }
    serde_json::to_string(&list).unwrap()
}

pub async fn seed_if_empty(pool: &SqlitePool) -> Result<bool> {
    let (n,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM builds").fetch_one(pool).await?;
    if n > 0 {
        return Ok(false);
    }
    seed(pool, BUILDWATCH_JSON).await?;
    Ok(true)
}

pub async fn seed(pool: &SqlitePool, json: &str) -> Result<()> {
    let data: Value = serde_json::from_str(json).context("builds.json is not valid JSON")?;
    let mut tx = pool.begin().await?;

    let ctx = Ctx::new(&data);
    let now = ctx.now.clone();

    for p in data["projects"].as_array().context("projects missing")? {
        insert_project(&mut tx, p, &ctx).await?;
    }

    // Builds BuildWatch removed are kept, marked as retired.
    if let Some(removed) = data["removedBuilds"].as_object() {
        for (name, r) in removed {
            if r["renamedTo"].is_string() {
                continue;
            }
            let rec = &r["record"];
            let id = slug(name);
            let last = to_utc(r["lastSeenAt"].as_str().unwrap_or(&now));
            let url = rec["url"].as_str().filter(|u| u.starts_with("http")).map(String::from);
            let repo = url.as_deref().and_then(repo_ref);
            let mut history: Vec<Snap> = r["scoreHistory"].as_array().into_iter().flatten().map(snap_from_history).collect();
            history.sort_by(|a, b| a.at.cmp(&b.at));
            let first_at = history.first().map(|s| s.at.clone()).unwrap_or_else(|| last.clone());
            sqlx::query(
                "INSERT INTO builds (id,name,author,avatar_url,vendors,os,repo_url,repo_host,summary,details,pros,cons,origin,created_at,updated_at,removed_at,removed_note)
                 VALUES (?,?,?,?,?,?,?,?,?,?,?,?,'buildwatch-import',?,?,?,?)",
            )
            .bind(&id).bind(rec["name"].as_str().unwrap_or(name)).bind(rec["author"].as_str().unwrap_or(""))
            .bind(avatar(rec["avatar"].as_str()))
            .bind(vendors(&rec["vendor"]))
            .bind(rec["os"].as_str().unwrap_or("windows"))
            .bind(&url).bind(repo.as_ref().map(|r| r.host.clone()))
            .bind(rec["desc"].as_str().unwrap_or("")).bind(rec["details"].as_str().unwrap_or(""))
            .bind(rec.get("pros").cloned().unwrap_or(Value::Array(vec![])).to_string())
            .bind(rec.get("cons").cloned().unwrap_or(Value::Array(vec![])).to_string())
            .bind(&first_at).bind(&last).bind(&last)
            .bind(r["note"].as_str().unwrap_or("Removed from the old bench reports."))
            .execute(&mut *tx).await?;
            let current = snap_from_record(rec, &last);
            let needs_current = history.last().map(|l| !same(l, &current)).unwrap_or(true);
            for s in history.iter().chain(needs_current.then_some(&current)) {
                let reason = if s.source_ref.is_some() { "Imported from old bench reports." } else { "Last old bench report before removal." };
                insert_snapshot(&mut tx, &id, s, &reason).await?;
            }
            if let Some(b) = rec.get("benchmark").filter(|b| b.is_object()) {
                insert_benchmark(&mut tx, &id, b, &last).await?;
            }
            // Retired builds' repos are still followed: development often continues.
            if let Some(r) = repo {
                insert_repo(&mut tx, &id, &r).await?;
            }
        }
    }

    sqlx::query("INSERT OR REPLACE INTO meta (key,value) VALUES ('seeded_from', ?), ('seeded_at', ?), ('seed_hash', ?)")
        .bind(format!("Traizeryt/websiteport@{}", ctx.source_commit))
        .bind(&now)
        .bind(data_hash(json))
        .execute(&mut *tx).await?;
    tx.commit().await?;
    Ok(())
}

/// FNV-1a (64-bit) of builds.json, stored as `meta.seed_hash`, so a start can tell
/// whether the embedded file changed since the database last saw it.
pub fn data_hash(json: &str) -> String {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in json.bytes() {
        h ^= byte as u64;
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    format!("{h:016x}")
}

#[derive(Debug, Default)]
pub struct SyncReport {
    pub added: Vec<String>,
    pub updated: Vec<String>,
    pub retired_benchmarks: u64,
    /// Builds retired because they moved from `projects` to `removedBuilds`.
    pub retired_builds: Vec<String>,
}

/// Run `sync` when the embedded builds.json differs from the one recorded in `meta.seed_hash`.
pub async fn sync_if_changed(pool: &SqlitePool) -> Result<Option<SyncReport>> {
    let stored: Option<(String,)> = sqlx::query_as("SELECT value FROM meta WHERE key='seed_hash'").fetch_optional(pool).await?;
    if stored.map(|s| s.0) == Some(data_hash(BUILDWATCH_JSON)) {
        return Ok(None);
    }
    Ok(Some(sync(pool, BUILDWATCH_JSON).await?))
}

/// Bring a database that was seeded earlier in line with `projects[]`, append-only:
/// - a project with no build yet is inserted in full, as `seed` would;
/// - a build's descriptive fields (name, vendors, text, links, low-end rank ...) are refreshed;
/// - a changed record (score, status, verified, metrics) is appended as a new snapshot. It is
///   compared with the last *imported* snapshot only, so editor snapshots are never overridden
///   by an unchanged record;
/// - a changed benchmark is appended; a benchmark dropped from the file is retired
///   (`benchmark_retirements`), never deleted;
/// - a `removedBuilds` entry (not a rename) whose build is still active and no longer in
///   `projects` is retired: `removed_at` and `removed_note` are set, nothing is deleted.
pub async fn sync(pool: &SqlitePool, json: &str) -> Result<SyncReport> {
    let data: Value = serde_json::from_str(json).context("builds.json is not valid JSON")?;
    let ctx = Ctx::new(&data);
    let mut report = SyncReport::default();
    // Whether a record, run, gate verdict or benchmark changed: what the home page's "Updated" line dates.
    let mut rescored = false;
    let mut tx = pool.begin().await?;

    for p in data["projects"].as_array().context("projects missing")? {
        let id = p["id"].as_str().context("project without id")?.to_string();
        let exists: Option<(String,)> = sqlx::query_as("SELECT id FROM builds WHERE id=?").bind(&id).fetch_optional(&mut *tx).await?;
        if exists.is_none() {
            insert_project(&mut tx, p, &ctx).await?;
            report.added.push(id);
            rescored = true;
            continue;
        }

        let name = p["name"].as_str().unwrap_or(&id).to_string();
        let url = p["url"].as_str().filter(|u| u.starts_with("http")).map(String::from);
        let updated = to_utc(p["updated"].as_str().unwrap_or(&ctx.now));
        let repo = url.as_deref().and_then(repo_ref);
        let (les, ler) = url.as_ref().and_then(|u| ctx.low_end.get(u)).map(|(s, r)| (Some(*s), Some(*r))).unwrap_or((None, None));
        let mut changed = false;

        let (old_fair,): (Option<String>,) = sqlx::query_as("SELECT fair FROM builds WHERE id=?").bind(&id).fetch_one(&mut *tx).await?;
        rescored |= old_fair != fair(p);

        // Descriptive fields: only touched when one of them differs (`IS NOT` also compares NULLs).
        let fields = sqlx::query(
            "UPDATE builds SET name=?1, author=?2, avatar_url=?3, vendors=?4, os=?5, repo_url=?6, releases_url=?7, repo_host=?8,
                summary=?9, details=?10, pros=?11, cons=?12, low_end_score=?13, low_end_rank=?14, render_res=?16, console_fps=?17, fair=?18
             WHERE id=?15 AND (name IS NOT ?1 OR author IS NOT ?2 OR avatar_url IS NOT ?3 OR vendors IS NOT ?4 OR os IS NOT ?5
                OR repo_url IS NOT ?6 OR releases_url IS NOT ?7 OR repo_host IS NOT ?8 OR summary IS NOT ?9 OR details IS NOT ?10
                OR pros IS NOT ?11 OR cons IS NOT ?12 OR low_end_score IS NOT ?13 OR low_end_rank IS NOT ?14 OR render_res IS NOT ?16 OR console_fps IS NOT ?17
                OR fair IS NOT ?18)",
        )
        .bind(&name).bind(p["author"].as_str().unwrap_or(""))
        .bind(avatar(p["avatar"].as_str()))
        .bind(vendors(&p["vendor"]))
        .bind(p["os"].as_str().unwrap_or("windows"))
        .bind(&url).bind(p["releasesUrl"].as_str())
        .bind(repo.as_ref().map(|r| r.host.clone()))
        .bind(p["desc"].as_str().unwrap_or("")).bind(p["details"].as_str().unwrap_or(""))
        .bind(p["pros"].to_string()).bind(p["cons"].to_string())
        .bind(les).bind(ler)
        .bind(&id)
        .bind(render_res(p))
        .bind(console_fps(p))
        .bind(fair(p))
        .execute(&mut *tx).await?;
        changed |= fields.rows_affected() > 0;

        // Current record against the last imported snapshot.
        let last: Option<(String, Option<i64>, String, bool, Option<f64>, Option<f64>, Option<f64>, Option<f64>, Option<String>)> = sqlx::query_as(
            "SELECT recorded_at, reported_score, status, verified, fps, stability, graphics, story, console_runs FROM snapshots
             WHERE build_id=? AND source='buildwatch-import' ORDER BY recorded_at DESC, id DESC LIMIT 1",
        ).bind(&id).fetch_optional(&mut *tx).await?;
        let mut current = snap_from_record(p, &updated);
        let differs = match &last {
            Some((at, score, status, verified, fps, stability, graphics, story, runs)) => {
                let prev = Snap { at: at.clone(), source_ref: None, score: *score, status: status.clone(), verified: *verified, fps: *fps, stability: *stability, graphics: *graphics, story: *story, runs: runs.clone() };
                // Never date the new row before the one it replaces.
                if current.at < prev.at {
                    current.at = prev.at.clone();
                }
                !same(&prev, &current)
            }
            None => true,
        };
        if differs {
            insert_snapshot(&mut tx, &id, &current, &format!("Updated from the actiVIty data file (builds.json) at {}.", current.at)).await?;
            sqlx::query("UPDATE snapshots SET added_at=? WHERE id=last_insert_rowid()").bind(&ctx.now).execute(&mut *tx).await?;
            changed = true;
            rescored = true;
        }

        // Benchmark: append a new one, or retire the imported ones the file no longer has.
        match p.get("benchmark").filter(|b| b.is_object()) {
            Some(b) => {
                let newest: Option<(Option<String>, Option<String>, Option<i64>, String)> = sqlx::query_as(
                    "SELECT title, note, total_frames, detail FROM benchmarks
                     WHERE build_id=? AND id NOT IN (SELECT benchmark_id FROM benchmark_retirements)
                     ORDER BY recorded_at DESC, id DESC LIMIT 1",
                ).bind(&id).fetch_optional(&mut *tx).await?;
                let fresh = (b["title"].as_str().map(String::from), b["note"].as_str().map(String::from), b["frameTime"]["totalFrames"].as_i64(), bench_detail(b));
                if newest.as_ref() != Some(&fresh) {
                    insert_benchmark(&mut tx, &id, b, &updated).await?;
                    sqlx::query("UPDATE benchmarks SET added_at=? WHERE id=last_insert_rowid()").bind(&ctx.now).execute(&mut *tx).await?;
                    changed = true;
                    rescored = true;
                }
            }
            None => {
                let retired = sqlx::query(
                    "INSERT INTO benchmark_retirements (benchmark_id, retired_at, reason)
                     SELECT id, ?, 'No longer in the actiVIty data file (builds.json): replaced by a newer run.' FROM benchmarks
                     WHERE build_id=? AND source='buildwatch' AND id NOT IN (SELECT benchmark_id FROM benchmark_retirements)",
                ).bind(&ctx.now).bind(&id).execute(&mut *tx).await?;
                report.retired_benchmarks += retired.rows_affected();
                changed |= retired.rows_affected() > 0;
                rescored |= retired.rows_affected() > 0;
            }
        }

        // Images mirror the file: they come only from builds.json (no editor adds any) and are not history,
        // so a changed list replaces the build's rows (a picture taken out of the file leaves the site).
        let wanted: Vec<(i64, String, Option<String>)> = p["images"].as_array().into_iter().flatten().enumerate()
            .filter_map(|(i, img)| {
                let src = img["rawUrl"].as_str().or(img["src"].as_str()).unwrap_or_default();
                src.starts_with("http").then(|| (i as i64, src.to_string(), img["caption"].as_str().map(String::from)))
            })
            .collect();
        let have: Vec<(i64, String, Option<String>)> = sqlx::query_as("SELECT position, url, caption FROM images WHERE build_id=? ORDER BY position")
            .bind(&id).fetch_all(&mut *tx).await?;
        if have != wanted {
            sqlx::query("DELETE FROM images WHERE build_id=?").bind(&id).execute(&mut *tx).await?;
            for (pos, url, caption) in &wanted {
                sqlx::query("INSERT INTO images (build_id,position,url,caption) VALUES (?,?,?,?)")
                    .bind(&id).bind(pos).bind(url).bind(caption)
                    .execute(&mut *tx).await?;
            }
            changed = true;
        }

        // Repo: a changed link moves the build to the new one. The old row stays (its stats and events are
        // history) but no longer points at the build; a build has at most one repo.
        if let Some(r) = repo {
            let moved = sqlx::query("UPDATE repos SET build_id=NULL WHERE build_id=? AND key != ?")
                .bind(&id).bind(&r.key).execute(&mut *tx).await?;
            insert_repo(&mut tx, &id, &r).await?;
            sqlx::query("UPDATE repos SET build_id=? WHERE key=? AND build_id IS NULL").bind(&id).bind(&r.key).execute(&mut *tx).await?;
            changed |= moved.rows_affected() > 0;
        }

        if changed {
            sqlx::query("UPDATE builds SET updated_at = MAX(updated_at, ?) WHERE id=?").bind(&updated).bind(&id).execute(&mut *tx).await?;
            report.updated.push(id);
        }
    }

    // Builds moved to `removedBuilds` leave the site: retired, with their history kept.
    let listed: std::collections::HashSet<&str> =
        data["projects"].as_array().into_iter().flatten().filter_map(|p| p["id"].as_str()).collect();
    if let Some(removed) = data["removedBuilds"].as_object() {
        for (name, r) in removed {
            if r["renamedTo"].is_string() {
                continue;
            }
            let id = slug(name);
            if listed.contains(id.as_str()) {
                continue;
            }
            let at = to_utc(r["lastSeenAt"].as_str().unwrap_or(&ctx.now));
            let note = r["note"].as_str().unwrap_or("Removed from the old bench reports.");
            let done = sqlx::query("UPDATE builds SET removed_at=?, removed_note=? WHERE id=? AND removed_at IS NULL")
                .bind(&at).bind(note).bind(&id)
                .execute(&mut *tx).await?;
            if done.rows_affected() > 0 {
                report.retired_builds.push(id);
            }
        }
    }

    if rescored {
        sqlx::query("INSERT OR REPLACE INTO meta (key,value) VALUES ('scores_at', ?)").bind(&ctx.now).execute(&mut *tx).await?;
    }
    sqlx::query("INSERT OR REPLACE INTO meta (key,value) VALUES ('seed_hash', ?), ('synced_at', ?)")
        .bind(data_hash(json))
        .bind(&ctx.now)
        .execute(&mut *tx).await?;
    tx.commit().await?;
    Ok(report)
}

/// What `seed` and `sync` need from the whole file besides the projects themselves.
struct Ctx {
    /// Score history of builds that were renamed belongs to the new name.
    inherited: HashMap<String, Vec<Value>>,
    /// BuildWatch's hand-ranked low-end list, keyed by repo URL: (score, rank).
    low_end: HashMap<String, (i64, i64)>,
    source_commit: String,
    now: String,
}

impl Ctx {
    fn new(data: &Value) -> Self {
        let mut inherited: HashMap<String, Vec<Value>> = HashMap::new();
        if let Some(removed) = data["removedBuilds"].as_object() {
            for (_, r) in removed {
                if let Some(to) = r["renamedTo"].as_str() {
                    inherited.entry(to.to_string()).or_default().extend(r["scoreHistory"].as_array().cloned().unwrap_or_default());
                }
            }
        }
        let low_end = data["lowEndRanking"]
            .as_array()
            .map(|a| a.iter().filter_map(|x| Some((x["url"].as_str()?.to_string(), (x["score"].as_i64()?, x["rank"].as_i64()?)))).collect())
            .unwrap_or_default();
        Ctx {
            inherited,
            low_end,
            source_commit: data["source"]["commit"].as_str().unwrap_or("").chars().take(7).collect(),
            now: Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Secs, true),
        }
    }
}

/// One current project from `projects[]`: the build, its history, benchmark, images and repo.
async fn insert_project(tx: &mut sqlx::SqliteConnection, p: &Value, ctx: &Ctx) -> Result<String> {
    let id = p["id"].as_str().context("project without id")?.to_string();
    let name = p["name"].as_str().unwrap_or(&id).to_string();
    let url = p["url"].as_str().filter(|u| u.starts_with("http")).map(String::from);
    let updated = to_utc(p["updated"].as_str().unwrap_or(&ctx.now));
    let repo = url.as_deref().and_then(repo_ref);
    let (les, ler) = url.as_ref().and_then(|u| ctx.low_end.get(u)).map(|(s, r)| (Some(*s), Some(*r))).unwrap_or((None, None));

    let mut history: Vec<Snap> = ctx.inherited.get(&name).into_iter().flatten().map(snap_from_history).collect();
    history.extend(p["scoreHistory"].as_array().into_iter().flatten().map(snap_from_history));
    history.sort_by(|a, b| a.at.cmp(&b.at));
    let first_at = history.first().map(|s| s.at.clone()).unwrap_or_else(|| updated.clone());

    sqlx::query(
        "INSERT INTO builds (id,name,author,avatar_url,vendors,os,repo_url,releases_url,repo_host,summary,details,pros,cons,low_end_score,low_end_rank,origin,created_at,updated_at,render_res,console_fps,fair)
         VALUES (?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,'buildwatch-import',?,?,?,?,?)",
    )
    .bind(&id).bind(&name).bind(p["author"].as_str().unwrap_or(""))
    .bind(avatar(p["avatar"].as_str()))
    .bind(vendors(&p["vendor"]))
    .bind(p["os"].as_str().unwrap_or("windows"))
    .bind(&url).bind(p["releasesUrl"].as_str())
    .bind(repo.as_ref().map(|r| r.host.clone()))
    .bind(p["desc"].as_str().unwrap_or("")).bind(p["details"].as_str().unwrap_or(""))
    .bind(p["pros"].to_string()).bind(p["cons"].to_string())
    .bind(les).bind(ler).bind(&first_at).bind(&updated).bind(render_res(p)).bind(console_fps(p)).bind(fair(p))
    .execute(&mut *tx).await?;

    // History, then the current state if the last history row doesn't already match it.
    let current = snap_from_record(p, &updated);
    let needs_current = history.last().map(|l| !same(l, &current)).unwrap_or(true);
    for s in history.iter().chain(needs_current.then_some(&current)) {
        let reason = "Imported from old bench reports.";
        insert_snapshot(tx, &id, s, &reason).await?;
    }

    if let Some(b) = p.get("benchmark").filter(|b| b.is_object()) {
        insert_benchmark(tx, &id, b, &updated).await?;
    }

    for (i, img) in p["images"].as_array().into_iter().flatten().enumerate() {
        let src = img["rawUrl"].as_str().or(img["src"].as_str()).unwrap_or_default();
        if src.starts_with("http") {
            sqlx::query("INSERT INTO images (build_id,position,url,caption) VALUES (?,?,?,?)")
                .bind(&id).bind(i as i64).bind(src).bind(img["caption"].as_str())
                .execute(&mut *tx).await?;
        }
    }

    if let Some(r) = repo {
        insert_repo(tx, &id, &r).await?;
    }

    Ok(id)
}

async fn insert_repo(tx: &mut sqlx::SqliteConnection, build_id: &str, r: &RepoRef) -> Result<()> {
    sqlx::query("INSERT OR IGNORE INTO repos (key,build_id,host,kind,owner,name,web_url,untracked_reason) VALUES (?,?,?,?,?,?,?,?)")
        .bind(&r.key).bind(build_id).bind(&r.host).bind(r.kind).bind(&r.owner).bind(&r.name).bind(&r.web_url).bind(&r.untracked_reason)
        .execute(tx).await?;
    Ok(())
}

async fn insert_snapshot(tx: &mut sqlx::SqliteConnection, build_id: &str, s: &Snap, reason: &str) -> Result<()> {
    sqlx::query(
        "INSERT INTO snapshots (build_id,recorded_at,source,source_ref,reason,reported_score,status,verified,fps,stability,graphics,story,console_runs)
         VALUES (?,?,'buildwatch-import',?,?,?,?,?,?,?,?,?,?)",
    )
    .bind(build_id).bind(&s.at).bind(&s.source_ref).bind(reason).bind(s.score).bind(&s.status).bind(s.verified as i64)
    .bind(s.fps).bind(s.stability).bind(s.graphics).bind(s.story).bind(&s.runs)
    .execute(tx).await?;
    Ok(())
}

/// `benchmarks.detail`: the parts of a BuildWatch benchmark with no column of their own.
/// Keys come out sorted, so the same benchmark always gives the same text (`sync` compares it).
fn bench_detail(b: &Value) -> String {
    let mut detail = serde_json::Map::new();
    // `otherRuns`: the same bench run by other testers on their own PCs, shown beside ours, never scored.
    // `pair`: the same kit run's other console pass (Series X beside Series S), shown only, never scored.
    for k in ["performance", "vramGrowth", "memory", "memoryTables", "memoryTimeline", "rayTracing", "otherRuns", "pair", "pacingEstimate"] {
        if let Some(v) = b.get(k) {
            detail.insert(k.into(), v.clone());
        }
    }
    if let Some(sub) = b["frameTime"].get("subtitle") {
        detail.insert("frameTimeSubtitle".into(), sub.clone());
    }
    detail.insert("specs".into(), b["specs"].clone());
    Value::Object(detail).to_string()
}

/// BuildWatch used three benchmark shapes; fold them into one.
async fn insert_benchmark(tx: &mut sqlx::SqliteConnection, build_id: &str, b: &Value, at: &str) -> Result<()> {
    let perf = &b["performance"];
    let ft = &b["frameTime"];
    let specs = &b["specs"];
    let mut avg = metric(perf.get("avgFps"));
    let mut median = metric(perf.get("medianFps"));
    let mut max = metric(perf.get("maxFps"));
    let mut min = metric(perf.get("minFps"));
    let mut low1 = None;
    let mut low01 = None;
    for bar in perf["bars"].as_array().into_iter().flatten() {
        let v = metric(bar.get("value"));
        match bar["label"].as_str().unwrap_or("").to_lowercase().as_str() {
            "average" => avg = v,
            "median" => median = v,
            "1% low" => low1 = v,
            "0.1% low" => low01 = v,
            "max fps" | "highest sample" | "peak" => max = v,
            "min fps" | "lowest sample" | "low" | "min equiv" => min = v,
            _ => {}
        }
    }
    let s = |k: &str| specs[k].as_str().map(String::from);
    let duration = perf["duration"].as_str().or(perf["footerRight"].as_str()).map(String::from);

    sqlx::query(
        "INSERT INTO benchmarks (build_id,recorded_at,source,title,verdict,gpu,cpu,ram,resolution,upscaling,frame_gen,ray_tracing,console_profile,
           target_fps,avg_fps,median_fps,low1_fps,low01_fps,min_fps,max_fps,total_frames,median_ms,p90_ms,p95_ms,p99_ms,over50_ms,over100_ms,longest_ms,duration,note,detail)
         VALUES (?,?,'buildwatch',?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?)",
    )
    .bind(build_id).bind(to_utc(at))
    .bind(b["title"].as_str()).bind(b["verdict"].as_str())
    .bind(s("gpu")).bind(s("cpu").or(s("cpuRam"))).bind(s("ram")).bind(s("resolution")).bind(s("upscaling"))
    .bind(s("frameGen")).bind(s("rayTracing")).bind(s("consoleProfile"))
    .bind(metric(perf.get("targetFps"))).bind(avg).bind(median).bind(low1).bind(low01).bind(min).bind(max)
    .bind(ft["totalFrames"].as_i64()).bind(metric(ft.get("medianMs"))).bind(metric(ft.get("p90Ms")))
    .bind(metric(ft.get("p95Ms"))).bind(metric(ft.get("p99Ms")))
    .bind(ft["over50Ms"].as_i64()).bind(ft["over100Ms"].as_i64()).bind(metric(ft.get("longestMs")))
    .bind(duration).bind(b["note"].as_str())
    .bind(bench_detail(b))
    .execute(tx).await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_metrics() {
        assert_eq!(metric(Some(&Value::String("85%".into()))), Some(85.0));
        assert_eq!(metric(Some(&Value::String("N/A".into()))), None);
        assert_eq!(metric(Some(&Value::String("27.3".into()))), Some(27.3));
    }

    #[test]
    fn keeps_integrity_gates() {
        let p = serde_json::json!({"fair": {"integrity": {"gates": {"g1": "fail", "g2": "maybe", "g5": "pass", "g4": "pass"},
            "overall": "reject", "version": " v1 ", "notes": ["x", 2], "other": 1}}});
        let kept: Value = serde_json::from_str(&fair(&p).unwrap()).unwrap();
        assert_eq!(kept, serde_json::json!({"integrity": {"gates": {"g1": "fail", "g4": "pass"}, "overall": "reject", "version": "v1", "notes": ["x"]}}));
        assert_eq!(fair(&serde_json::json!({"fair": {"integrity": {"gates": {"g1": "nope"}}}})), None);
        let p = serde_json::json!({"fair": {"integrity": {"v4": {"gates": {"g0": "fail", "g9": "pass"}}}}});
        let kept: Value = serde_json::from_str(&fair(&p).unwrap()).unwrap();
        assert_eq!(kept["integrity"]["v4"], serde_json::json!({"gates": {"g0": "fail"}}));
    }

    #[test]
    fn keeps_only_fair_notes() {
        let p = serde_json::json!({"fair": {"defaultConfig": ["Renders 540p.", " ", 3], "basis": "our fair run", "points": [], "adjustments": ["Stability 78."], "other": 1}});
        let kept: Value = serde_json::from_str(&fair(&p).unwrap()).unwrap();
        assert_eq!(kept, serde_json::json!({"defaultConfig": ["Renders 540p."], "basis": "our fair run", "adjustments": ["Stability 78."]}));
        assert_eq!(fair(&serde_json::json!({"fair": {"defaultConfig": []}})), None);
        assert_eq!(fair(&serde_json::json!({})), None);
    }

    #[test]
    fn keeps_known_console_fps() {
        let p = serde_json::json!({"consoleFps": [
            {"console": "series-s", "fps": 27.0, "ours": true},
            {"console": "series-z", "fps": 1.0},
            {"console": "series-x", "fps": "fast"}
        ]});
        let kept: Value = serde_json::from_str(&console_fps(&p).unwrap()).unwrap();
        assert_eq!(kept.as_array().unwrap().len(), 1);
        assert_eq!(kept[0]["console"], "series-s");
        assert_eq!(console_fps(&serde_json::json!({"consoleFps": []})), None);
        assert_eq!(console_fps(&serde_json::json!({})), None);
    }

    #[test]
    fn classifies_hosts() {
        assert_eq!(repo_ref("https://github.com/a/b").unwrap().kind, "github");
        assert_eq!(repo_ref("https://git.leonida.now/leonida/mandy/releases").unwrap().key, "git.leonida.now/leonida/mandy");
        assert_eq!(repo_ref("https://discord.gg/xyz").unwrap().kind, "untracked");
        assert_eq!(slug("KLBF Lab"), "klbf-lab");
        let zip = repo_ref("https://fluxerusercontent.com/attachments/1/2/src.zip?ex=1&hm=2").unwrap();
        assert_eq!((zip.kind, zip.host.as_str()), ("untracked", "fluxerusercontent.com"));
        assert!(zip.web_url.ends_with("src.zip?ex=1&hm=2"));
        assert_eq!(repo_ref("https://gofile.io/d/xcniqJn7").unwrap().kind, "untracked");
        assert_eq!(repo_ref("https://git.example.org/o/n").unwrap().kind, "gitea");
        let gl = repo_ref("https://gitgud.io/Jrjy3/ReVIve/-/releases").unwrap();
        assert_eq!((gl.kind, gl.key.as_str(), gl.web_url.as_str()), ("gitlab", "gitgud.io/Jrjy3/ReVIve", "https://gitgud.io/Jrjy3/ReVIve"));
        let nested = repo_ref("https://gitlab.com/group/sub/project.git").unwrap();
        assert_eq!((nested.kind, nested.owner.as_str(), nested.name.as_str()), ("gitlab", "group/sub", "project"));
        assert_eq!(repo_ref("https://gitlab.com/group").unwrap().kind, "untracked");
    }

    #[tokio::test]
    async fn sync_moves_the_build_to_its_new_link() {
        let pool = sqlx::sqlite::SqlitePoolOptions::new().max_connections(1).connect("sqlite::memory:").await.unwrap();
        sqlx::migrate!("./migrations").run(&pool).await.unwrap();
        let mut a = project("alpha", "nvidia".into(), "28", None);
        a["url"] = "https://fluxer.gg/INVITE".into();
        seed(&pool, &file(vec![a.clone()])).await.unwrap();
        a["url"] = "https://gofile.io/d/abc".into();
        let r = sync(&pool, &file(vec![a.clone()])).await.unwrap();
        assert_eq!(r.updated, vec!["alpha"]);
        assert_eq!(count(&pool, "SELECT COUNT(*) FROM repos WHERE build_id='alpha'").await, 1);
        assert_eq!(count(&pool, "SELECT COUNT(*) FROM repos WHERE build_id='alpha' AND key='gofile.io/d/abc'").await, 1);
        assert_eq!(count(&pool, "SELECT COUNT(*) FROM repos").await, 2, "the old repo row stays");
        let again = sync(&pool, &file(vec![a])).await.unwrap();
        assert!(again.updated.is_empty(), "{again:?}");
    }

    fn project(id: &str, vendor: Value, fps: &str, bench: Option<Value>) -> Value {
        serde_json::json!({
            "id": id, "name": id, "author": "a", "vendor": vendor, "os": "windows", "status": "Playable",
            "verified": true, "score": 80, "url": format!("https://github.com/o/{id}"), "updated": "2026-12-01T00:00:00Z",
            "desc": "d", "details": "", "pros": [], "cons": [], "images": [],
            "metrics": {"fps": fps, "stability": "80%", "graphics": "80%", "story": "N/A"},
            "benchmark": bench, "scoreHistory": []
        })
    }

    fn file(projects: Vec<Value>) -> String {
        serde_json::json!({"source": {"commit": "abcdef0123"}, "projects": projects, "removedBuilds": {}, "lowEndRanking": []}).to_string()
    }

    async fn count(pool: &SqlitePool, sql: &'static str) -> i64 {
        sqlx::query_as::<_, (i64,)>(sql).fetch_one(pool).await.unwrap().0
    }

    #[tokio::test]
    async fn sync_appends_and_retires_without_touching_editor_rows() {
        let pool = sqlx::sqlite::SqlitePoolOptions::new().max_connections(1).connect("sqlite::memory:").await.unwrap();
        sqlx::migrate!("./migrations").run(&pool).await.unwrap();
        let bench = serde_json::json!({"title": "Run", "specs": {"gpu": "RTX 5060 Ti"}, "performance": {"avgFps": 28}, "frameTime": {"totalFrames": 2000, "over50Ms": 10}});
        seed(&pool, &file(vec![
            project("alpha", "nvidia".into(), "28", Some(bench.clone())),
            project("beta", "nvidia".into(), "20", None),
        ])).await.unwrap();
        assert_eq!(count(&pool, "SELECT COUNT(*) FROM snapshots").await, 2);

        // An editor change to beta after the seed.
        sqlx::query("INSERT INTO snapshots (build_id,recorded_at,source,editor,reason,status,verified,fps) VALUES ('beta','2026-12-05T00:00:00Z','editor','ed','test','Playable',1,25)")
            .execute(&pool).await.unwrap();

        // New file: alpha loses its benchmark and gets new FPS, beta is on both vendors, gamma is new.
        let next = file(vec![
            project("alpha", "nvidia".into(), "23", None),
            project("beta", serde_json::json!(["nvidia", "amd"]), "20", None),
            project("gamma", "amd".into(), "17.9", None),
        ]);
        let r = sync(&pool, &next).await.unwrap();
        assert_eq!(r.added, vec!["gamma"]);
        assert_eq!(r.updated, vec!["alpha", "beta"]);
        assert_eq!(r.retired_benchmarks, 1);

        assert_eq!(count(&pool, "SELECT COUNT(*) FROM benchmarks").await, 1, "the old benchmark row stays");
        assert_eq!(count(&pool, "SELECT COUNT(*) FROM snapshots WHERE build_id='alpha'").await, 2);
        assert_eq!(count(&pool, "SELECT COUNT(*) FROM snapshots WHERE build_id='alpha' AND fps=23").await, 1);
        assert_eq!(count(&pool, "SELECT COUNT(*) FROM snapshots WHERE build_id='alpha' AND fps=23 AND added_at IS NOT NULL").await, 1, "appended rows say when they went live");
        // beta's record did not change, so the editor's snapshot stays the newest one.
        assert_eq!(count(&pool, "SELECT COUNT(*) FROM snapshots WHERE build_id='beta'").await, 2);
        assert_eq!(count(&pool, "SELECT COUNT(*) FROM builds WHERE id='beta' AND vendors='[\"nvidia\",\"amd\"]'").await, 1);
        assert_eq!(count(&pool, "SELECT COUNT(*) FROM snapshots WHERE build_id='gamma'").await, 1);

        // A changed tag does not date the scores anew, a changed gate verdict does.
        let reset = "UPDATE meta SET value='2026-12-06T00:00:00Z' WHERE key='scores_at'";
        let unmoved = "SELECT COUNT(*) FROM meta WHERE key='scores_at' AND value='2026-12-06T00:00:00Z'";
        assert_eq!(sqlx::query(reset).execute(&pool).await.unwrap().rows_affected(), 1, "the new records set it");
        let mut edited: Value = serde_json::from_str(&next).unwrap();
        edited["projects"][1]["vendor"] = "nvidia".into();
        assert_eq!(sync(&pool, &edited.to_string()).await.unwrap().updated, vec!["beta"]);
        assert_eq!(count(&pool, unmoved).await, 1);
        edited["projects"][1]["fair"] = serde_json::json!({ "integrity": { "v4": { "gates": { "g1": "fail" } } } });
        sync(&pool, &edited.to_string()).await.unwrap();
        assert_eq!(count(&pool, unmoved).await, 0);
        let next = edited.to_string();

        // Running it again changes nothing.
        let again = sync(&pool, &next).await.unwrap();
        assert!(again.added.is_empty() && again.updated.is_empty() && again.retired_benchmarks == 0, "{again:?}");
        assert_eq!(count(&pool, "SELECT COUNT(*) FROM snapshots").await, 5);
    }

    #[tokio::test]
    async fn sync_retires_a_build_moved_to_removed_builds() {
        let pool = sqlx::sqlite::SqlitePoolOptions::new().max_connections(1).connect("sqlite::memory:").await.unwrap();
        sqlx::migrate!("./migrations").run(&pool).await.unwrap();
        seed(&pool, &file(vec![project("alpha", "nvidia".into(), "28", None), project("beta", "nvidia".into(), "20", None)]))
            .await.unwrap();

        // beta leaves `projects` for `removedBuilds`.
        let mut next: Value = serde_json::from_str(&file(vec![project("alpha", "nvidia".into(), "28", None)])).unwrap();
        next["removedBuilds"]["beta"] = serde_json::json!({
            "lastSeenCommit": "abc", "lastSeenAt": "2026-12-10T08:00:00+02:00", "renamedTo": null,
            "note": "Closed source.", "record": project("beta", "nvidia".into(), "20", None), "scoreHistory": []
        });
        let next = next.to_string();
        let r = sync(&pool, &next).await.unwrap();
        assert_eq!(r.retired_builds, vec!["beta"]);
        assert_eq!(count(&pool, "SELECT COUNT(*) FROM builds WHERE id='beta' AND removed_at='2026-12-10T06:00:00Z' AND removed_note='Closed source.'").await, 1);
        assert_eq!(count(&pool, "SELECT COUNT(*) FROM builds WHERE removed_at IS NULL").await, 1);
        assert_eq!(count(&pool, "SELECT COUNT(*) FROM snapshots WHERE build_id='beta'").await, 1, "history stays");

        // Running it again changes nothing.
        let again = sync(&pool, &next).await.unwrap();
        assert!(again.retired_builds.is_empty(), "{again:?}");
    }

    #[tokio::test]
    async fn sync_after_a_fresh_seed_is_a_no_op() {
        let pool = sqlx::sqlite::SqlitePoolOptions::new().max_connections(1).connect("sqlite::memory:").await.unwrap();
        sqlx::migrate!("./migrations").run(&pool).await.unwrap();
        seed(&pool, BUILDWATCH_JSON).await.unwrap();
        let r = sync(&pool, BUILDWATCH_JSON).await.unwrap();
        assert!(r.added.is_empty() && r.updated.is_empty() && r.retired_benchmarks == 0, "{r:?}");
    }

    #[tokio::test]
    async fn sync_mirrors_the_image_list() {
        let pool = sqlx::sqlite::SqlitePoolOptions::new().max_connections(1).connect("sqlite::memory:").await.unwrap();
        sqlx::migrate!("./migrations").run(&pool).await.unwrap();
        let mut a = project("alpha", "nvidia".into(), "28", None);
        a["images"] = serde_json::json!([{"src": "https://i.postimg.cc/x.png"}, {"src": "https://raw.githubusercontent.com/o/r/main/a.webp", "caption": "ours"}]);
        seed(&pool, &file(vec![a.clone()])).await.unwrap();
        assert_eq!(count(&pool, "SELECT COUNT(*) FROM images").await, 2);

        a["images"] = serde_json::json!([{"src": "https://raw.githubusercontent.com/o/r/main/a.webp", "caption": "ours"}]);
        let r = sync(&pool, &file(vec![a.clone()])).await.unwrap();
        assert_eq!(r.updated, vec!["alpha"]);
        assert_eq!(count(&pool, "SELECT COUNT(*) FROM images WHERE url LIKE '%postimg%'").await, 0);
        assert_eq!(count(&pool, "SELECT COUNT(*) FROM images WHERE caption='ours'").await, 1);

        let again = sync(&pool, &file(vec![a])).await.unwrap();
        assert!(again.updated.is_empty(), "{again:?}");
    }

    #[test]
    fn reads_vendor_strings_and_arrays() {
        assert_eq!(vendors(&serde_json::json!(["nvidia", "amd"])), r#"["nvidia","amd"]"#);
        assert_eq!(vendors(&serde_json::json!("both")), r#"["nvidia","amd"]"#);
        assert_eq!(vendors(&serde_json::json!("amd")), r#"["amd"]"#);
        assert_eq!(vendors(&Value::Null), r#"["nvidia"]"#);
    }
}
