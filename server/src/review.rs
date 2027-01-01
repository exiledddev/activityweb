//! Repos under review: the Discord bot on the server sends the names of the review channels
//! ("owner/repo") and the site lists them on /review. The bot always sends the whole list;
//! anything not in it is dropped. See docs/tracking/under-review.md.

use axum::{extract::State, http::{HeaderMap, StatusCode}, Json};
use chrono::{SecondsFormat, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::HashSet;

use crate::api::{ApiError, AppState};

/// Most entries one sync may send.
const MAX_REPOS: usize = 500;

#[derive(sqlx::FromRow, Serialize)]
#[serde(rename_all = "camelCase")]
struct Row {
    name: String,
    owner: String,
    repo: String,
    position: i64,
    opened_at: Option<String>,
    first_seen_at: String,
}

/// GET /api/review: the current list, in channel order.
pub async fn list(State(st): State<AppState>) -> Result<Json<Value>, ApiError> {
    let repos: Vec<Row> = sqlx::query_as(
        "SELECT name, owner, repo, position, opened_at, first_seen_at FROM review_queue ORDER BY position, name",
    )
    .fetch_all(&st.pool)
    .await?;
    // Repos the site already shows as builds (race, /builds, /activity repo list) are left out:
    // some review tickets stay open after a build is added.
    let shown = shown_repos(&st.pool).await?;
    let repos: Vec<Row> = repos.into_iter().filter(|r| !shown.contains(&r.name.to_ascii_lowercase())).collect();
    let synced: Option<(String,)> = sqlx::query_as("SELECT synced_at FROM review_sync WHERE id = 1").fetch_optional(&st.pool).await?;
    Ok(Json(json!({ "repos": repos, "syncedAt": synced.map(|s| s.0) })))
}

/// Lower-case `owner/repo` of every repo the site lists: tracked repos plus each build's repo link.
async fn shown_repos(pool: &sqlx::SqlitePool) -> Result<HashSet<String>, sqlx::Error> {
    let mut out = HashSet::new();
    let repos: Vec<(String, String)> = sqlx::query_as("SELECT owner, name FROM repos").fetch_all(pool).await?;
    for (o, n) in repos {
        out.insert(format!("{o}/{n}").to_ascii_lowercase());
    }
    let urls: Vec<(String,)> = sqlx::query_as("SELECT repo_url FROM builds WHERE repo_url IS NOT NULL").fetch_all(pool).await?;
    out.extend(urls.iter().filter_map(|(u,)| repo_from_url(u)));
    // Builds withdrawn after a takedown must not come back as "under review".
    let withdrawn: Vec<(String,)> = sqlx::query_as("SELECT name FROM withdrawn_repos").fetch_all(pool).await?;
    out.extend(withdrawn.into_iter().map(|(n,)| n.to_ascii_lowercase()));
    Ok(out)
}

/// `https://host/owner/repo[.git][/...]` -> `owner/repo`, lower case.
fn repo_from_url(url: &str) -> Option<String> {
    let path = url.split_once("://").map_or(url, |(_, rest)| rest);
    let mut segs = path.split('/').skip(1).filter(|s| !s.is_empty());
    let owner = segs.next()?;
    let repo = segs.next()?.trim_end_matches(".git");
    Some(format!("{owner}/{repo}").to_ascii_lowercase())
}

#[derive(Deserialize)]
#[serde(untagged)]
enum Entry {
    Name(String),
    Full {
        name: String,
        #[serde(default, rename = "openedAt")]
        opened_at: Option<String>,
    },
}

#[derive(Deserialize)]
pub struct Sync {
    repos: Vec<Entry>,
}

/// `owner/repo` as Discord shows it: GitHub/Gitea-style owner and repo names, nothing else.
pub fn parse_name(raw: &str) -> Option<(String, String)> {
    // Discord may store the slash as a look-alike (division slash, fraction slash, full-width solidus).
    let name: String = raw.trim().to_ascii_lowercase().chars().map(|c| if matches!(c, '\u{2215}' | '\u{2044}' | '\u{FF0F}') { '/' } else { c }).collect();
    let (owner, repo) = name.split_once('/')?;
    let ok_owner = !owner.is_empty()
        && owner.len() <= 39
        && owner.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
        && owner.chars().next().is_some_and(|c| c.is_ascii_alphanumeric());
    let ok_repo = !repo.is_empty()
        && repo.len() <= 100
        && repo.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
        && repo != "."
        && repo != "..";
    (ok_owner && ok_repo).then(|| (owner.to_string(), repo.to_string()))
}

fn check_token(st: &AppState, h: &HeaderMap) -> Result<(), ApiError> {
    let given = h.get("authorization").and_then(|v| v.to_str().ok()).and_then(|v| v.strip_prefix("Bearer "));
    let ok = [&st.review_token, &st.editor_token].into_iter().flatten().any(|t| given == Some(t.as_str()));
    if st.review_token.is_none() && st.editor_token.is_none() {
        return Err(ApiError(StatusCode::FORBIDDEN, "Review sync is turned off. Set REVIEW_TOKEN on the server to turn it on.".into()));
    }
    if !ok {
        return Err(ApiError(StatusCode::UNAUTHORIZED, "That token is not right. Check it and try again.".into()));
    }
    Ok(())
}

/// PUT /api/editor/review: replace the whole list. Body `{"repos": ["owner/repo", ...]}` or
/// `{"repos": [{"name": "owner/repo", "openedAt": "<RFC 3339>"}, ...]}`, in channel order.
pub async fn replace(State(st): State<AppState>, h: HeaderMap, Json(body): Json<Sync>) -> Result<Json<Value>, ApiError> {
    check_token(&st, &h)?;
    if body.repos.len() > MAX_REPOS {
        return Err(ApiError(StatusCode::BAD_REQUEST, format!("Send at most {MAX_REPOS} repos at once.")));
    }
    let now = Utc::now().to_rfc3339_opts(SecondsFormat::Secs, true);
    let mut seen = HashSet::new();
    let mut keep = Vec::new();
    let mut skipped = Vec::new();
    for e in body.repos {
        let (raw, opened) = match e {
            Entry::Name(n) => (n, None),
            Entry::Full { name, opened_at } => (name, opened_at),
        };
        let Some((owner, repo)) = parse_name(&raw) else {
            skipped.push(raw);
            continue;
        };
        let opened = opened
            .and_then(|o| chrono::DateTime::parse_from_rfc3339(&o).ok())
            .map(|d| d.with_timezone(&Utc).to_rfc3339_opts(SecondsFormat::Secs, true));
        if seen.insert(format!("{owner}/{repo}")) {
            keep.push((owner, repo, opened));
        }
    }

    let mut tx = st.pool.begin().await?;
    let before: Vec<(String,)> = sqlx::query_as("SELECT name FROM review_queue").fetch_all(&mut *tx).await?;
    let before: HashSet<String> = before.into_iter().map(|r| r.0).collect();
    sqlx::query("CREATE TEMP TABLE IF NOT EXISTS review_keep (name TEXT PRIMARY KEY COLLATE NOCASE)").execute(&mut *tx).await?;
    sqlx::query("DELETE FROM review_keep").execute(&mut *tx).await?;
    for (i, (owner, repo, opened)) in keep.iter().enumerate() {
        let name = format!("{owner}/{repo}");
        sqlx::query("INSERT INTO review_keep (name) VALUES (?)").bind(&name).execute(&mut *tx).await?;
        sqlx::query(
            "INSERT INTO review_queue (name, owner, repo, position, opened_at, first_seen_at, updated_at) VALUES (?,?,?,?,?,?,?)
             ON CONFLICT(name) DO UPDATE SET position = excluded.position,
                 opened_at = COALESCE(excluded.opened_at, review_queue.opened_at), updated_at = excluded.updated_at",
        )
        .bind(&name).bind(owner).bind(repo).bind(i as i64).bind(opened).bind(&now).bind(&now)
        .execute(&mut *tx)
        .await?;
    }
    let removed = sqlx::query("DELETE FROM review_queue WHERE name NOT IN (SELECT name FROM review_keep)").execute(&mut *tx).await?.rows_affected();
    sqlx::query("DELETE FROM review_keep").execute(&mut *tx).await?;
    sqlx::query("INSERT INTO review_sync (id, synced_at, count) VALUES (1, ?, ?) ON CONFLICT(id) DO UPDATE SET synced_at = excluded.synced_at, count = excluded.count")
        .bind(&now).bind(keep.len() as i64)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;

    let added = keep.iter().filter(|(o, r, _)| !before.contains(&format!("{o}/{r}"))).count();
    if added > 0 || removed > 0 {
        tracing::info!(count = keep.len(), added, removed, "review list synced");
    }
    Ok(Json(json!({ "count": keep.len(), "added": added, "removed": removed, "skipped": skipped, "syncedAt": now })))
}

#[cfg(test)]
mod tests {
    use super::{parse_name, repo_from_url};

    #[test]
    fn urls() {
        assert_eq!(repo_from_url("https://github.com/JRJY3/Revive"), Some("jrjy3/revive".into()));
        assert_eq!(repo_from_url("https://git.example.org/a/b.git/releases"), Some("a/b".into()));
        assert_eq!(repo_from_url("https://github.com/a"), None);
    }

    #[test]
    fn names() {
        assert_eq!(parse_name("jrjy3/revive"), Some(("jrjy3".into(), "revive".into())));
        assert_eq!(parse_name(" Iceboerg00/LARP-amd "), Some(("iceboerg00".into(), "larp-amd".into())));
        assert_eq!(parse_name("dazacode/portwatch-vi"), Some(("dazacode".into(), "portwatch-vi".into())));
        assert_eq!(parse_name("general"), None);
        assert_eq!(parse_name("a/b/c"), None);
        assert_eq!(parse_name("/repo"), None);
        assert_eq!(parse_name("owner/"), None);
        assert_eq!(parse_name("-x/repo"), None);
        assert_eq!(parse_name("owner/.."), None);
        assert_eq!(parse_name("ticket-12"), None);
        assert_eq!(parse_name("prime1997\u{2215}xel"), Some(("prime1997".into(), "xel".into())));
    }
}
