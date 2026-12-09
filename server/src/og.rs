//! Link previews. The front end is a client-rendered SPA, so every page is the same index.html
//! and link crawlers (Discord, X, Slack) never run its JavaScript. This serves that shell with
//! the Open Graph / Twitter card block (between `<!-- og:start` and `<!-- og:end -->` in
//! web/src/app.html) rewritten for the requested route, with absolute URLs.

use axum::{
    extract::State,
    http::{header, HeaderMap, StatusCode, Uri},
    response::{Html, IntoResponse, Response},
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

async fn route_meta(pool: &SqlitePool, path: &str) -> Meta {
    let segs: Vec<&str> = path.split('/').filter(|s| !s.is_empty()).collect();
    match segs.as_slice() {
        [] => meta("actiVIty · GTA VI PC build tracker", "Track Progress of Translation Layers", "Community GTA VI PC builds, scored and benchmarked.", "og-home"),
        ["builds"] => meta("Builds · actiVIty", "Every build", "Every community GTA VI PC build, ranked by a published score, with benchmarks and repo activity.", "og-builds"),
        ["builds", id] => {
            let row: Option<(String, String)> = sqlx::query_as("SELECT name, summary FROM builds WHERE id = ?")
                .bind(*id)
                .fetch_optional(pool)
                .await
                .unwrap_or_default();
            match row {
                Some((name, summary)) => {
                    let summary = summary.trim();
                    let description = if summary.is_empty() {
                        format!("Score breakdown, benchmarks and history for {name}.")
                    } else {
                        clip(summary, 200)
                    };
                    Meta { page_title: format!("{name} · actiVIty"), title: name, description, image: "og-build-detail" }
                }
                None => not_found(),
            }
        }
        ["review"] => meta("Under review · actiVIty", "Under review", "Builds that are being checked before they get a score: the repos in review right now.", "og-builds"),
        ["activity"] => meta("Activity · actiVIty", "Activity", "Every score change, release and repo update across the tracked builds, newest first.", "og-activity"),
        ["compare"] => meta("Compare · actiVIty", "Compare two builds", "Put two GTA VI PC builds side by side: score parts, benchmarks and stability.", "og-compare"),
        ["estimate"] => meta("Estimate · actiVIty", "Will it run on my PC?", "Estimate how the GTA VI PC builds run on your hardware, with the factors and a range.", "og-estimate"),
        ["method"] => meta("How scoring works · actiVIty", "How scoring works", "The published formula behind every score: weights, confidence and test rigs.", "og-method"),
        _ => not_found(),
    }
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
    let Ok(html) = tokio::fs::read_to_string(format!("{}/index.html", og.web_dir)).await else {
        return (StatusCode::NOT_FOUND, "The front end is not built (see WEB_DIR).").into_response();
    };
    let m = route_meta(&og.pool, uri.path()).await;
    let origin = origin(&og, &headers);
    let url = format!("{origin}{}", uri.path());
    ([(header::CACHE_CONTROL, "no-cache")], Html(render(&html, &m, &origin, &url))).into_response()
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
}
