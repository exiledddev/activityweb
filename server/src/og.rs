//! Link previews. The front end is a client-rendered SPA, so every page is the same index.html
//! and link crawlers (Discord, X, Slack) never run its JavaScript. This serves that shell with
//! the Open Graph / Twitter card block (between `<!-- og:start` and `<!-- og:end -->` in
//! web/src/app.html) rewritten for the requested route, with absolute URLs.

use axum::{
    extract::State,
    http::{header, HeaderMap, StatusCode, Uri},
    response::{Html, IntoResponse, Response},
    Json,
};
use sqlx::SqlitePool;

#[derive(Clone)]
pub struct Og {
    pub pool: SqlitePool,
    pub web_dir: String,
    /// Public origin such as `https://example.com`. Without it the request's host is used.
    pub site_url: Option<String>,
}

struct Meta {
    /// The tab title, as the page itself sets it once loaded.
    page_title: String,
    title: String,
    description: String,
    image: &'static str,
}

fn meta(page_title: &str, title: &str, description: &str, image: &'static str) -> Meta {
    Meta { page_title: page_title.into(), title: title.into(), description: description.into(), image }
}

/// `Ok(None)` means the page does not exist; a database error is kept apart so it never looks like a 404.
async fn route_meta(pool: &SqlitePool, path: &str) -> Result<Option<Meta>, sqlx::Error> {
    let segs: Vec<&str> = path.split('/').filter(|s| !s.is_empty()).collect();
    Ok(match segs.as_slice() {
        [] => Some(home()),
        ["builds"] => Some(meta("Builds · actiVIty", "Every build", "Every community GTA VI PC build, ranked by a published score, with benchmarks and repo activity.", "og-builds")),
        ["builds", id] => {
            let row: Option<(String, String)> = sqlx::query_as("SELECT name, summary FROM listed_builds WHERE id = ?")
                .bind(*id)
                .fetch_optional(pool)
                .await?;
            match row {
                Some((name, summary)) => {
                    let summary = summary.trim();
                    let description = if summary.is_empty() {
                        format!("Score breakdown, benchmarks and history for {name}.")
                    } else {
                        clip(summary, 200)
                    };
                    Some(Meta { page_title: format!("{name} · actiVIty"), title: name, description, image: "og-build-detail" })
                }
                None => None,
            }
        }
        ["review"] => Some(meta("Under review · actiVIty", "Under review", "Builds that are being checked before they get a score: the repos in review right now.", "og-builds")),
        ["activity"] => Some(meta("Activity · actiVIty", "Activity", "Every score change, release and repo update across the tracked builds, newest first.", "og-activity")),
        ["compare"] => Some(meta("Compare · actiVIty", "Compare two builds", "Put two GTA VI PC builds side by side: score parts, benchmarks and stability.", "og-compare")),
        ["estimate"] => Some(meta("Estimate · actiVIty", "Will it run on my PC?", "Estimate how the GTA VI PC builds run on your hardware, with the factors and a range.", "og-estimate")),
        ["method"] => Some(meta("How scoring works · actiVIty", "How scoring works", "The published formula behind every score: weights, confidence and test rigs.", "og-method")),
        _ => None,
    })
}

fn home() -> Meta {
    meta("actiVIty · GTA VI PC build tracker", "Track Progress of Translation Layers", "Community GTA VI PC builds, scored and benchmarked.", "og-home")
}

fn not_found() -> Meta {
    meta("Page not found · actiVIty", "Page not found", "This page doesn't exist. Browse the tracked GTA VI PC builds instead.", "og-error")
}

fn clip(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        return s.to_string();
    }
    let cut: String = s.chars().take(max - 1).collect();
    format!("{}…", cut.trim_end())
}

fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;").replace('\'', "&#39;")
}

fn origin(og: &Og, headers: &HeaderMap) -> String {
    if let Some(u) = &og.site_url {
        return u.clone();
    }
    let h = |k: &str| headers.get(k).and_then(|v| v.to_str().ok()).map(|v| v.split(',').next().unwrap_or("").trim().to_string()).filter(|v| !v.is_empty());
    let host = h("x-forwarded-host").or_else(|| h("host")).unwrap_or_else(|| "localhost".into());
    let proto = h("x-forwarded-proto").unwrap_or_else(|| "http".into());
    format!("{proto}://{host}")
}

fn render(html: &str, m: &Meta, origin: &str, url: &str) -> String {
    let image = format!("{origin}/og/{}.jpg", m.image);
    let (title, description, image, url) = (esc(&m.title), esc(&m.description), esc(&image), esc(url));
    let block = format!(
        r#"<meta property="og:type" content="website" />
		<meta property="og:site_name" content="actiVIty" />
		<meta property="og:title" content="{title}" />
		<meta property="og:description" content="{description}" />
		<meta property="og:url" content="{url}" />
		<meta property="og:image" content="{image}" />
		<meta property="og:image:type" content="image/jpeg" />
		<meta property="og:image:width" content="1200" />
		<meta property="og:image:height" content="630" />
		<meta name="twitter:card" content="summary_large_image" />
		<meta name="twitter:title" content="{title}" />
		<meta name="twitter:description" content="{description}" />
		<meta name="twitter:image" content="{image}" />"#
    );
    let mut out = html.replacen("<title>actiVIty</title>", &format!("<title>{}</title>", esc(&m.page_title)), 1);
    const START: &str = "<!-- og:start";
    const END: &str = "<!-- og:end -->";
    match (out.find(START), out.find(END)) {
        (Some(a), Some(b)) if a < b => out.replace_range(a..b + END.len(), &block),
        _ => out = out.replacen("</head>", &format!("{block}\n\t</head>"), 1),
    }
    out
}

/// Fallback for every path that is not an API route or a built file.
pub async fn shell(State(og): State<Og>, headers: HeaderMap, uri: Uri) -> Response {
    if uri.path() == "/api" || uri.path().starts_with("/api/") {
        return (
            StatusCode::NOT_FOUND,
            Json(serde_json::json!({"error": "API route not found."})),
        )
            .into_response();
    }
    let Ok(html) = tokio::fs::read_to_string(format!("{}/index.html", og.web_dir)).await else {
        return (StatusCode::NOT_FOUND, "The front end is not built (see WEB_DIR).").into_response();
    };
    let (status, m) = match route_meta(&og.pool, uri.path()).await {
        Ok(Some(m)) => (StatusCode::OK, m),
        Ok(None) => (StatusCode::NOT_FOUND, not_found()),
        Err(error) => {
            // Temporary: crawlers retry a 503, but would drop a real build page on a 404.
            tracing::error!("could not look up {}: {error}", uri.path());
            (StatusCode::SERVICE_UNAVAILABLE, home())
        }
    };
    let origin = origin(&og, &headers);
    let url = format!("{origin}{}", uri.path());
    (
        status,
        [(header::CACHE_CONTROL, "no-cache")],
        Html(render(&html, &m, &origin, &url)),
    )
        .into_response()
}

/// A sitemap for the public routes and every build detail page.
pub async fn sitemap(State(og): State<Og>, headers: HeaderMap) -> Response {
    let ids: Vec<(String,)> = match sqlx::query_as("SELECT id FROM listed_builds ORDER BY id")
        .fetch_all(&og.pool)
        .await
    {
        Ok(ids) => ids,
        Err(error) => {
            tracing::error!("could not build sitemap: {error}");
            return (StatusCode::INTERNAL_SERVER_ERROR, "Could not build sitemap.").into_response();
        }
    };
    let origin = origin(&og, &headers);
    let mut xml = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n",
    );
    for path in ["/", "/builds", "/review", "/activity", "/compare", "/estimate", "/method"] {
        xml.push_str(&format!("  <url><loc>{}</loc></url>\n", esc(&format!("{origin}{path}"))));
    }
    for (id,) in ids {
        let path = format!("/builds/{id}");
        xml.push_str(&format!("  <url><loc>{}</loc></url>\n", esc(&format!("{origin}{path}"))));
    }
    xml.push_str("</urlset>\n");
    (
        [
            (header::CONTENT_TYPE, "application/xml; charset=utf-8"),
            (header::CACHE_CONTROL, "public, max-age=300"),
        ],
        xml,
    )
        .into_response()
}

/// Include the absolute sitemap URL for crawlers.
pub async fn robots(State(og): State<Og>, headers: HeaderMap) -> Response {
    let origin = origin(&og, &headers);
    let body = format!(
        "# allow crawling everything by default\nUser-agent: *\nDisallow:\nSitemap: {origin}/sitemap.xml\n"
    );
    (
        [
            (header::CONTENT_TYPE, "text/plain; charset=utf-8"),
            (header::CACHE_CONTROL, "public, max-age=300"),
        ],
        body,
    )
        .into_response()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn replaces_block_and_title() {
        let html = "<head><title>actiVIty</title>\n<!-- og:start: x -->\n<meta property=\"og:image\" content=\"/og/og-home.jpg\" />\n<!-- og:end -->\n</head>";
        let m = meta("A · actiVIty", "A \"b\" <c>", "d", "og-builds");
        let out = render(html, &m, "https://x.test", "https://x.test/builds");
        assert!(out.contains("<title>A · actiVIty</title>"));
        assert!(out.contains(r#"content="https://x.test/og/og-builds.jpg""#));
        assert!(out.contains("A &quot;b&quot; &lt;c&gt;"));
        assert!(!out.contains("/og/og-home.jpg"));
        assert!(!out.contains("og:start"));
    }

    async fn test_og(name: &str) -> Og {
        let dir = std::env::temp_dir().join(format!("activity-og-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("index.html"), "<head><title>actiVIty</title></head>").unwrap();
        let pool = sqlx::sqlite::SqlitePoolOptions::new().max_connections(1).connect("sqlite::memory:").await.unwrap();
        sqlx::query("CREATE TABLE builds (id TEXT, name TEXT, summary TEXT, fair TEXT)").execute(&pool).await.unwrap();
        sqlx::raw_sql(include_str!("../migrations/0014_listed_builds.sql")).execute(&pool).await.unwrap();
        sqlx::query(r#"INSERT INTO builds VALUES ('gone', 'Gone', '', '{"integrity":{"v4":{"gates":{"g0":"fail"}}}}')"#).execute(&pool).await.unwrap();
        sqlx::query("INSERT INTO builds VALUES ('darner', 'Darner', '', NULL)").execute(&pool).await.unwrap();
        Og { pool, web_dir: dir.to_string_lossy().into_owned(), site_url: Some("https://x.test".into()) }
    }

    async fn status(og: &Og, path: &str) -> StatusCode {
        shell(State(og.clone()), HeaderMap::new(), path.parse().unwrap()).await.status()
    }

    #[tokio::test]
    async fn known_pages_are_200_and_unknown_are_404() {
        let og = test_og("status").await;
        for path in ["/", "/builds", "/builds/darner", "/review", "/activity", "/compare", "/estimate", "/method"] {
            assert_eq!(status(&og, path).await, StatusCode::OK, "{path}");
        }
        for path in ["/nope", "/builds/nope", "/builds/gone", "/api", "/api/nope"] {
            assert_eq!(status(&og, path).await, StatusCode::NOT_FOUND, "{path}");
        }
    }

    #[tokio::test]
    async fn database_error_is_not_a_404() {
        let og = test_og("dberror").await;
        og.pool.close().await;
        assert_eq!(status(&og, "/builds/darner").await, StatusCode::SERVICE_UNAVAILABLE);
    }

    #[tokio::test]
    async fn sitemap_lists_pages_and_builds() {
        let res = sitemap(State(test_og("sitemap").await), HeaderMap::new()).await;
        let body = axum::body::to_bytes(res.into_body(), usize::MAX).await.unwrap();
        let xml = String::from_utf8(body.to_vec()).unwrap();
        for path in ["/review", "/builds/darner"] {
            assert!(xml.contains(&format!("<loc>https://x.test{path}</loc>")), "{path}");
            assert!(!xml.contains("/builds/gone"));
        }
    }
}
