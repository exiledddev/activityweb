//! actiVIty server: JSON API, repo tracker and the static SvelteKit build, in one binary.

mod api;
mod bot_publish;
mod discord;
mod embed;
mod news;
mod og;
mod progress;
mod public_api;
mod review;
mod score;
mod seed;
mod tracker;

use anyhow::Result;
use axum::Router;
use sqlx::sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions};
use std::{env, net::SocketAddr, str::FromStr, time::Duration};
use tower_http::{
    compression::CompressionLayer,
    services::ServeDir,
    trace::TraceLayer,
};

fn var(k: &str) -> Option<String> {
    env::var(k).ok().filter(|v| !v.trim().is_empty())
}

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info,sqlx=warn".into()))
        .init();

    let db_url = var("DATABASE_URL").unwrap_or_else(|| "sqlite://activity.db".into());
    let opts = SqliteConnectOptions::from_str(&db_url)?
        .create_if_missing(true)
        .journal_mode(SqliteJournalMode::Wal)
        .foreign_keys(true)
        .busy_timeout(Duration::from_secs(5));
    let pool = SqlitePoolOptions::new().max_connections(8).connect_with(opts).await?;
    sqlx::migrate!("./migrations").run(&pool).await?;
    if seed::seed_if_empty(&pool).await? {
        tracing::info!("seeded the database from the BuildWatch import");
    } else if let Some(r) = seed::sync_if_changed(&pool).await? {
        tracing::info!(added = ?r.added, updated = ?r.updated, retired_benchmarks = r.retired_benchmarks, retired_builds = ?r.retired_builds, "synced the database with builds.json");
    }

    let github_token = var("GITHUB_TOKEN");
    // Without a token GitHub allows 60 requests an hour, so poll far less often.
    let poll_secs: u64 = var("POLL_SECONDS").and_then(|v| v.parse().ok()).unwrap_or(if github_token.is_some() { 300 } else { 3600 });
    let tracker_enabled = var("TRACKER").map(|v| v != "off").unwrap_or(true);
    let tracker = tracker::Tracker::new(pool.clone(), github_token.clone());

    if env::args().nth(1).as_deref() == Some("keys") {
        return keys_cli(&pool, env::args().skip(2).collect()).await;
    }
    if env::args().nth(1).as_deref() == Some("sync") {
        tracker.run_once().await?;
        return Ok(());
    }
    if tracker_enabled {
        if github_token.is_none() {
            tracing::warn!("GITHUB_TOKEN is not set: polling GitHub every {poll_secs}s within the anonymous rate limit");
        }
        tracker.clone().spawn(Duration::from_secs(poll_secs));
    }

    // Creator news from X. Off unless X_BEARER_TOKEN is set (the X API charges per post read).
    let handles: Vec<String> = var("X_HANDLES")
        .unwrap_or_else(|| "nathanRdev,tlafinas".into())
        .split(',')
        .map(|h| h.trim().trim_start_matches('@').to_string())
        .filter(|h| !h.is_empty())
        .collect();
    let news = news::News::new(var("X_BEARER_TOKEN"), handles);
    let news_secs: u64 = var("X_POLL_SECONDS").and_then(|v| v.parse().ok()).unwrap_or(1800);
    if tracker_enabled {
        news.clone().spawn(Duration::from_secs(news_secs));
    }

    let discord = discord::Discord::new(var("DISCORD_INVITE").unwrap_or_else(|| "V3PH3NQwAy".into()));
    if tracker_enabled {
        discord.clone().spawn(Duration::from_secs(1800));
    }

    let web_dir = var("WEB_DIR").unwrap_or_else(|| "../web/build".into());
    let og = og::Og { pool: pool.clone(), web_dir: web_dir.clone(), site_url: var("SITE_URL").map(|u| u.trim_end_matches('/').to_string()) };
    let site_url = var("SITE_URL").map(|u| u.trim_end_matches('/').to_string());
    let public = public_api::Public::new(var("API_RATE_LIMIT").and_then(|v| v.parse().ok()).unwrap_or(120));
    public.clone().spawn_flusher(pool.clone());
    let state = api::AppState { pool, tracker, news, discord, editor_token: var("EDITOR_TOKEN"), review_token: var("REVIEW_TOKEN"), bot_token: var("BOT_TOKEN"), poll_secs, tracker_enabled, site_url, public, cache: Default::default() };
    // Built files as they are; every page route gets index.html with its link-preview tags (og.rs).
    let spa = ServeDir::new(&web_dir)
        .append_index_html_on_directories(false)
        .fallback(axum::routing::get(og::shell).with_state(og));

    let app = Router::new()
        .merge(api::router(state))
        .fallback_service(spa)
        .layer(CompressionLayer::new())
        .layer(TraceLayer::new_for_http());

    let addr: SocketAddr = var("BIND").unwrap_or_else(|| "127.0.0.1:8080".into()).parse()?;
    tracing::info!("listening on http://{addr}");
    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;
    Ok(())
}

/// `activity-server keys new [--embed] <name>` / `keys list` / `keys revoke <id>`: manage /api/v1 keys.
async fn keys_cli(pool: &sqlx::SqlitePool, args: Vec<String>) -> Result<()> {
    match args.first().map(String::as_str) {
        Some("new") if args.len() > 1 => {
            let embed = args[1] == "--embed";
            let name = args[if embed { 2 } else { 1 }..].join(" ");
            let scope = if embed { "embed" } else { "data" };
            if let Err(m) = public_api::check_new_key(name.trim(), scope) {
                anyhow::bail!(m);
            }
            let (id, key) = public_api::create(pool, name.trim(), scope).await?;
            println!("Key {id} ({scope}) for {name}:\n{key}\nCopy it now; only its hash is stored.");
        }
        Some("list") => {
            for k in public_api::list(pool).await? {
                println!("{}", serde_json::to_string(&k)?);
            }
        }
        Some("revoke") if args.len() == 2 => {
            let id: i64 = args[1].parse()?;
            println!("{}", if public_api::revoke(pool, id).await? { "Revoked." } else { "No active key with that id." });
        }
        _ => eprintln!("Usage: activity-server keys new [--embed] <name> | keys list | keys revoke <id>"),
    }
    Ok(())
}
