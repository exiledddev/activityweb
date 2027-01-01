//! Daily overall progress: the best verified score per GPU vendor at the end of each of the last
//! `DAYS` UTC days, rebuilt from the append-only history (snapshots, benchmarks and their
//! retirements, `builds.removed_at`). A row counts from when it went live: `added_at` when set
//! (migration 0010), else `recorded_at`. Nothing here is stored. Scores use today's `score.rs`, so
//! a day before a formula change shows that day's inputs scored the current way. Vendors are the
//! build's current ones.

use chrono::{Duration, NaiveDate, Utc};
use serde_json::{json, Value};
use sqlx::SqlitePool;
use std::collections::HashMap;

use crate::api::{inputs, BenchRow, World};
use crate::score;

pub const DAYS: i64 = 14;

/// Days on which every build was rescored, so the line breaks there instead of joining the days
/// either side. 11 Dec 2026: the fair test (commit 658e798).
pub const RESCORES: &[(&str, &str)] = &[("2026-12-11", "fairTest")];

/// The day the console formula went live: the first row scored from console runs (1 Jan 2027 or later).
fn consoles_day(w: &World) -> Option<String> {
    w.snaps.values().flatten().filter(|s| s.console_runs.is_some()).map(|s| live(&s.recorded_at, &s.added_at))
        .filter(|d| *d >= "2027-01-01").min().map(|d| d[..10].to_string())
}

pub(crate) async fn daily(pool: &SqlitePool, w: &World) -> Result<Value, sqlx::Error> {
    let today = Utc::now().date_naive();
    let rows: Vec<BenchRow> = sqlx::query_as("SELECT * FROM benchmarks ORDER BY recorded_at, id").fetch_all(pool).await?;
    let retired: HashMap<i64, String> = sqlx::query_as::<_, (i64, String)>("SELECT benchmark_id, retired_at FROM benchmark_retirements")
        .fetch_all(pool).await?.into_iter().collect();
    let mut bench: HashMap<&str, Vec<(&BenchRow, Option<&String>)>> = HashMap::new();
    for b in &rows {
        b.parsed();
        bench.entry(b.build_id.as_str()).or_default().push((b, retired.get(&b.id)));
    }
    let days: Vec<NaiveDate> = (0..DAYS).rev().map(|k| today - Duration::days(k)).collect();
    Ok(json!({
        "days": days.iter().map(|d| day(w, &bench, *d)).collect::<Vec<_>>(),
        "rescores": consoles_day(w).map(|d| (d, "consoles")).into_iter().chain(RESCORES.iter().map(|(d, k)| (d.to_string(), *k)))
            .filter(|(d, _)| days.iter().any(|x| x.to_string() == *d))
            .map(|(d, k)| json!({"date": d, "key": k})).collect::<Vec<_>>(),
    }))
}

fn day(w: &World, bench: &HashMap<&str, Vec<(&BenchRow, Option<&String>)>>, d: NaiveDate) -> Value {
    let cut = format!("{}T00:00:00Z", d + Duration::days(1));
    let mut best: HashMap<&str, (i64, &str, &str)> = HashMap::new();
    for b in &w.builds {
        // No rank without gate 0, so it is never the best either.
        if b.fair.as_deref().and_then(|f| serde_json::from_str(f).ok()).is_some_and(|f: Value| !crate::gates::can_rank(&f)) {
            continue;
        }
        if b.removed_at.as_deref().is_some_and(|r| r < cut.as_str()) {
            continue;
        }
        let Some(snap) = w.snaps.get(&b.id).and_then(|h| h.iter().rev().find(|s| live(&s.recorded_at, &s.added_at) < cut.as_str())) else { continue };
        if !snap.verified {
            continue;
        }
        let run = bench.get(b.id.as_str()).and_then(|list| {
            list.iter().rev().find(|(r, gone)| live(&r.recorded_at, &r.added_at) < cut.as_str() && gone.is_none_or(|g| g.as_str() >= cut.as_str())).map(|(r, _)| *r)
        });
        let Some(value) = score::compute(&inputs(snap, run)).value else { continue };
        let vendors: Vec<String> = serde_json::from_str(&b.vendors).unwrap_or_default();
        for v in ["nvidia", "amd"] {
            if vendors.iter().any(|x| x == v) && best.get(v).is_none_or(|(s, _, _)| value > *s) {
                best.insert(v, (value, b.id.as_str(), b.name.as_str()));
            }
        }
    }
    let pick = |v: &str| best.get(v).map(|(s, id, name)| json!({"score": s, "id": id, "name": name}));
    json!({ "date": d.to_string(), "nvidia": pick("nvidia"), "amd": pick("amd") })
}

fn live<'a>(recorded: &'a str, added: &'a Option<String>) -> &'a str {
    added.as_deref().unwrap_or(recorded)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn counts_rows_from_when_they_went_live() {
        let pool = sqlx::sqlite::SqlitePoolOptions::new().max_connections(1).connect("sqlite::memory:").await.unwrap();
        sqlx::migrate!("./migrations").run(&pool).await.unwrap();
        let day = |k: i64| format!("{}T12:00:00Z", Utc::now().date_naive() - Duration::days(k));
        sqlx::query("INSERT INTO builds (id,name,author,vendors,os,created_at,updated_at) VALUES ('a','A','x','[\"nvidia\"]','windows',?1,?1), ('b','B','x','[\"amd\"]','windows',?1,?1)")
            .bind(day(20)).execute(&pool).await.unwrap();
        let snap = "INSERT INTO snapshots (build_id,recorded_at,added_at,source,status,verified,fps,stability,graphics) VALUES (?,?,?,'buildwatch-import','Playable',?,?,80,80)";
        // A: 30 FPS for a long time, then a lower score dated 10 days back but live only 3 days ago.
        sqlx::query(snap).bind("a").bind(day(20)).bind(None::<String>).bind(true).bind(30.0).execute(&pool).await.unwrap();
        sqlx::query(snap).bind("a").bind(day(10)).bind(Some(day(3))).bind(true).bind(15.0).execute(&pool).await.unwrap();
        // B: estimated only, never counts.
        sqlx::query(snap).bind("b").bind(day(20)).bind(None::<String>).bind(false).bind(30.0).execute(&pool).await.unwrap();

        let w = crate::api::load_world(&pool).await.unwrap();
        let v = daily(&pool, &w).await.unwrap();
        let days = v["days"].as_array().unwrap();
        assert_eq!(days.len(), DAYS as usize);
        let nv = |k: usize| days[DAYS as usize - 1 - k]["nvidia"]["score"].as_i64();
        assert!(nv(4) > nv(3), "{days:?}");
        assert_eq!(nv(3), nv(0));
        assert!(days.iter().all(|d| d["amd"].is_null()));
    }
}
