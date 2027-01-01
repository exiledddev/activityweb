# Backend (Rust server)

One Rust binary (`activity-server`) that serves the JSON API under `/api` (plus the key-protected public API under `/api/v1`), runs the repo tracker, X feed and Discord poller as background tasks, owns the SQLite database, and serves the built SvelteKit front end.

> Read this when: you need to change anything in `server/`, add an endpoint or migration, or understand how the server starts and what runs inside it.

## Key files

| Path | What it does |
|---|---|
| `server/Cargo.toml` | Crate `activity-server`, edition 2024, dependency list (see [config.md](config.md#dependencies)). |
| `server/build.rs` | Tells Cargo to rebuild when `migrations/` changes (`sqlx::migrate!` embeds them). Don't remove it. |
| `server/.env.example` | Example environment (production paths). Not loaded automatically, see [config.md](config.md). |
| `server/src/main.rs` | Entry point: logging, config from env, DB open + migrate + seed, background tasks, router, static files, `sync` subcommand. |
| `server/src/api.rs` | Every HTTP route, response shaping, ranking, editor auth, `AppState`, `ApiError`. |
| `server/src/score.rs` | The weighted score (`compute`, `WEIGHTS`, constants). Unit tests. |
| `server/src/seed.rs` | Import of `research/buildwatch/builds.json`: first run (`seed_if_empty`, `seed`) and later changes (`sync_if_changed`, `sync`). Unit tests. |
| `server/src/tracker.rs` | GitHub / Gitea / Forgejo repo tracker (`Tracker::run_once`, `Tracker::spawn`). |
| `server/src/news.rs` | X (Twitter) creator posts, in memory only (`News`). |
| `server/src/discord.rs` | Discord invite info for the banner, in memory only (`Discord`). |
| `server/src/public_api.rs` | Public data API `/api/v1`, embeds, API keys and `/api/editor/keys`, per-key rate limit. Unit tests. See [public-api.md](public-api.md). |
| `server/src/bot_publish.rs` | Results the tester bot publishes (`/api/editor/builds...`), shown but never scored. HTTP tests. See [bot-publish.md](bot-publish.md). |
| `server/src/embed.rs` | Renders the embed cards (SVG leaderboard, SVG build card, iframe HTML). Unit tests. |
| `server/src/og.rs` | Link previews: serves the SPA shell (`index.html`) with Open Graph / Twitter tags rewritten per route (`og::shell`). Unit test. |
| `server/migrations/0001_init.sql` ... `0008_review_queue.sql` | The schema (see [database.md](database.md)). |
| `research/buildwatch/builds.json` | Seed data, compiled into the binary with `include_str!` (`seed::BUILDWATCH_JSON`). |
| `research/buildwatch/estimator-model.json` | Served verbatim by `GET /api/estimator`, also compiled in with `include_str!`. |

## Stack

| Piece | Used for |
|---|---|
| Axum 0.8 | HTTP router and handlers (`api::router`). Path params use the `{id}` syntax. |
| sqlx 0.9 (SQLite) | Pool, runtime-checked queries (`query`, `query_as`, `FromRow`), `sqlx::migrate!` embedded migrations. No compile-time `query!` macros are used, so no `DATABASE_URL` is needed at build time. |
| SQLite in WAL mode | Single file DB. Opened with `create_if_missing(true)`, `journal_mode(Wal)`, `foreign_keys(true)`, `busy_timeout(5s)`, pool `max_connections(8)`. |
| tokio | Runtime (`#[tokio::main]`), `tokio::spawn` loops for background work, `RwLock` for in-memory feeds. |
| tower-http | `ServeDir` for built front-end files (the HTML shell comes from `og::shell`), `CompressionLayer` (gzip), `TraceLayer`. |
| reqwest (rustls) | Outbound HTTP for tracker, X and Discord. |
| tracing / tracing-subscriber | Logging, filter from `RUST_LOG` (default `info,sqlx=warn`). |

## Module map

| Module | Responsibility | Key items |
|---|---|---|
| `main.rs` | Wiring only. Helper `var(k)` reads an env var and treats empty/whitespace as unset. | `main`, `keys_cli` |
| `api.rs` | Routes and JSON shaping. Loads all tables into a `World` per request and computes scores on the fly (scores are never stored). | `AppState`, `ApiError`, `router`, `load_world`, `summary`, `ranked`, `sync_state`, `bench_json`, `check_editor`, handlers `overview`, `list_builds`, `build_detail`, `activity`, `method`, `estimator`, `news`, `discord`, `add_snapshot`, `sync_now`, `pin_post`, `unpin_post`; helper `parse_post_url`; row structs `BuildRow`, `SnapRow`, `BenchRow`, `RepoRow`, `StatRow`, `EventRow`; constant `EVENT_SELECT`, `STATUSES` |
| `score.rs` | Pure scoring function, no I/O. | `compute(&Inputs) -> Score`, `Inputs`, `BenchInput`, `Score`, `Part`, `WEIGHTS`, `TARGET_FPS`, `MIN_FRAMES_FOR_PACING`, `REFERENCE_GPU`, `fmt_int`. Details: [../tracking/scoring.md](../tracking/scoring.md) |
| `seed.rs` | Import when `builds` is empty, and append-only sync when `builds.json` changed; also helpers reused elsewhere. | `seed_if_empty`, `seed`, `sync_if_changed`, `sync`, `SyncReport`, `data_hash`, `BUILDWATCH_JSON`, `to_utc` (used by tracker), `metric`, `slug`, `repo_ref`/`RepoRef`, `avatar`, `insert_benchmark`, `insert_snapshot`, `insert_repo`. Details: [../tracking/seed-data.md](../tracking/seed-data.md) |
| `tracker.rs` | Polls repos, writes `events`, `repo_stats`, `repos` status, `http_cache`, `tracker_runs`. | `Tracker::new`, `spawn`, `run_once`, private `get` (ETag + retry), `github`, `gitea`, `record_stats`, `insert_events`, `mark_gone`. Details: [../tracking/tracker.md](../tracking/tracker.md) |
| `news.rs` | Polls X API v2 for a few handles, keeps the newest 12 posts in memory. Off without `X_BEARER_TOKEN`. | `News::new`, `spawn`, `snapshot`, `Post`. Details: [../tracking/x-feed.md](../tracking/x-feed.md) |
| `discord.rs` | Polls Discord's public invite endpoint every 30 min, in memory. | `Discord::new`, `spawn`, `snapshot`. Details: [../tracking/discord-banner.md](../tracking/discord-banner.md) |
| `public_api.rs` | Read-only, key-protected `/api/v1` (summary, builds, build, activity) and embeds; every item carries `url` back to the site. Keys stored as SHA-256 in `api_keys`. Own router merged by `api::router`, with a `CorsLayer` (GET, any origin) on the `/api/v1` routes. | `router`, `Public` (`hit`, embed cache, `EMBED_TTL`), `authorize`, `given_key`, `hash_key`, `generate_key`, `create`, `list`, `revoke`, `public_build`, `public_event`, `origin`, handlers `index`, `summary`, `builds`, `build`, `activity`, `embed_top_svg`, `embed_top_html`, `embed_build_svg`, `create_key`, `list_keys`, `revoke_key`. Details: [public-api.md](public-api.md) |
| `bot_publish.rs` | Stores the tester bot's bundles and adds their runs and integrity check to the build page. Own router merged by `api::router`, 16 MB body limit. | `router`, `create_build`, `add_benchmarks`, `set_integrity`, `add_to_detail`. Details: [bot-publish.md](bot-publish.md) |
| `embed.rs` | Pure card rendering, no I/O. | `top_svg`, `build_svg`, `top_html`, `Theme`, `CardRow` |
| `og.rs` | HTML shell with per-route link-preview tags. Reads `WEB_DIR/index.html` on every request, picks `Meta` per path (`route_meta`: `/`, `/builds`, `/builds/{id}` from `builds.name/summary`, `/activity`, `/compare`, `/estimate`, `/method`, else `not_found`), and replaces the `<!-- og:start ... -->`...`<!-- og:end -->` block and `<title>`. Absolute URLs from `SITE_URL` or `X-Forwarded-Host`/`Host` + `X-Forwarded-Proto`. | `Og`, `shell`, `route_meta`, `render`, `origin`, `esc`, `clip`. Details: [../ops/brand-assets.md](../ops/brand-assets.md#open-graph-link-preview-images) |

## Startup sequence (`server/src/main.rs`)

1. Init `tracing_subscriber` with `EnvFilter` from `RUST_LOG`, fallback `info,sqlx=warn`.
2. Read `DATABASE_URL` (default `sqlite://activity.db`, relative to the working directory), build `SqliteConnectOptions` (create if missing, WAL, foreign keys on, 5 s busy timeout), open a pool of 8.
3. `sqlx::migrate!("./migrations").run(&pool)`: migrations are embedded at compile time from `server/migrations/`.
4. `seed::seed_if_empty(&pool)`: if `builds` has zero rows, import `builds.json` in one transaction and log "seeded the database from the BuildWatch import". Otherwise `seed::sync_if_changed(&pool)`: if `meta.seed_hash` differs from the embedded file's hash, run `seed::sync` and log "synced the database with builds.json" with the added/updated build ids.
5. Read `GITHUB_TOKEN`, `POLL_SECONDS` (default 300 with token, 3600 without), `TRACKER` (anything except `off` = on). Build `tracker::Tracker`.
6. If `argv[1] == "keys"`: run `keys_cli` and exit (see [CLI](#cli)). If `argv[1] == "sync"`: run `tracker.run_once()` and exit. (Steps 1-4 still ran, so `sync` also migrates and seeds.)
7. If tracker enabled: warn if no token, then `tracker.clone().spawn(poll_secs)`. The first run starts immediately.
8. Build `news::News` from `X_BEARER_TOKEN` and `X_HANDLES` (default `nathanRdev,tlafinas`, `@` stripped). If tracker enabled, `news.spawn(X_POLL_SECONDS or 1800)`; `spawn` itself returns immediately if there is no token.
9. Build `discord::Discord` from `DISCORD_INVITE` (default `V3PH3NQwAy`). If tracker enabled, `discord.spawn(1800 s)` (fixed, not configurable).
10. Read `WEB_DIR` (default `../web/build`) and `SITE_URL` (trailing `/` trimmed), build `og::Og { pool, web_dir, site_url }`, `public_api::Public::new(API_RATE_LIMIT or 120)`, then `api::AppState { pool, tracker, news, discord, editor_token, poll_secs, tracker_enabled, site_url, public }`.
11. Static files: `ServeDir::new(WEB_DIR).append_index_html_on_directories(false)` with fallback `get(og::shell)`. Real files (`/_app/...`, `/og/*.jpg`, `/favicon.svg`) are served as-is; every other path, including `/`, gets `index.html` from `og::shell` with that route's link-preview tags, status 200 and `Cache-Control: no-cache`, and the SvelteKit client router takes over.
12. `Router::new().merge(api::router(state)).fallback_service(spa).layer(CompressionLayer).layer(TraceLayer)`.
13. Parse `BIND` (default `127.0.0.1:8080`), bind a `TcpListener`, `axum::serve`.

There is no graceful shutdown handler. Only the `/api/v1` routes have a CORS layer (`public_api::router`); the site's own `/api/*` routes have none (the dev front end uses Vite's `/api` proxy instead, see `web/vite.config.ts`).

## CLI

| Command | Effect |
|---|---|
| `cargo run --release` | Start the server. |
| `cargo run --release -- sync` | Migrate, seed if empty, run the tracker once (`Tracker::run_once`), exit. Runs even when `TRACKER=off`. Does not touch X or Discord. |
| `./activity-server sync` | Same, with the release binary. |
| `./activity-server keys new [--embed] <name>` | Migrate, seed if empty, create a public API key (`data` scope, or `embed` with `--embed`) for `<name>` (rest of the arguments joined with spaces), print it once, exit. |
| `./activity-server keys list` | Print every key's id, name, prefix, dates and uses as one JSON object per line (never the key). |
| `./activity-server keys revoke <id>` | Revoke a key (`revoked_at`), prints `Revoked.` or `No active key with that id.` |

Other `keys` arguments print the usage line. Any other first argument is ignored and the server starts normally. Production command for `keys`: [public-api.md](public-api.md#with-the-cli-on-the-server).

## Error handling style

- Startup and background code use `anyhow::Result` and `?`. Startup errors abort the process. Background loops (`spawn` in tracker, news, discord) log `tracing::warn!` and keep looping.
- Handlers return `ApiResult<T> = Result<Json<T>, ApiError>`. `ApiError(StatusCode, String)` serialises as `{"error": "<message>"}`.
- A blanket `impl<E: Display> From<E> for ApiError` means `?` on any error (sqlx, serde_json) logs it with `tracing::error!` and returns 500 with the fixed text "Something went wrong on the server. Try again in a minute." Internal details never reach the client.
- Deliberate errors (404, 400, 401, 403) are built explicitly with user-facing sentences. Keep that tone: say what happened and what to do.
- The front end reads `error` from non-2xx JSON bodies (`ApiError` class in `web/src/lib/api.ts`).
- SQL: only constant fragments are concatenated (`EVENT_SELECT`, the optional `AND ...` filters in `activity`), wrapped in `sqlx::AssertSqlSafe`; all values are bound with `?`.

## Tests

- Run `cargo test` in `server/`. There is no `server/tests/` directory; all tests are inline `#[cfg(test)] mod tests` blocks:
  - `server/src/score.rs`: `leaves_out_unmeasured_parts`, `small_logs_do_not_count_for_pacing`, `too_little_data_gives_no_score`, `formats_thousands`.
  - `server/src/seed.rs`: `parses_metrics`, `classifies_hosts`.
  - `server/src/og.rs`: `replaces_block_and_title`.
  - `server/src/public_api.rs`: `keys_are_random_and_hash_stable`, `rate_limit_per_key`, `key_from_header_or_query`, `urls_are_encoded`.
  - `server/src/embed.rs`: `theme_parse`, `escapes_everything`, `truncation_is_char_safe`, `empty_top_svg`, `top_svg_grows_and_scores`, `build_svg_fields`, `top_html_links_rows`.
- No tests for `api.rs` (including `parse_post_url`), `tracker.rs`, `news.rs`, `discord.rs`, migrations or the full seed run. To check a handler, run the server and `curl http://127.0.0.1:8080/api/...`.

## Common tasks

### Add a read endpoint

1. In `server/src/api.rs` write `async fn my_thing(State(st): State<AppState>, ...) -> ApiResult<Value>`. Use `Query<T>` with a `#[derive(Deserialize)]` struct for query params, `Path<String>` for path params.
2. Register it in `router()`: `.route("/api/my-thing", get(my_thing))`. Must be before `.with_state(state)`.
3. Return camelCase JSON. Either `json!({...})` with camelCase keys, or a `#[derive(Serialize)] #[serde(rename_all = "camelCase")]` struct (the existing row structs do this).
4. Add the TypeScript type and call site in the front end: types live in `web/src/lib/api.ts`, calls are `api<T>(fetch, '/my-thing')` (path without `/api`).
5. If the static preview build should support it, the preview reads `./data/<path>.json` (see `previewFile` in `web/src/lib/api.ts` and [../ops/preview-build.md](../ops/preview-build.md)).
6. Document it in [api.md](api.md).

### Add an editor (write) endpoint

Same as above with `post(...)`, take `h: HeaderMap`, and call `check_editor(&st, &h)?` first. Validate inputs and return 400 with a clear sentence. Keep history append-only: insert a new row rather than updating old ones (see [database.md](database.md#append-only-conventions)).

### Add a migration

1. Create the next numbered file, e.g. `server/migrations/0007_<what>.sql` (sqlx orders by the numeric prefix). Never edit `0001_init.sql`: sqlx stores a checksum per applied migration and refuses to start if an applied file changed.
2. Migrations are embedded at compile time by `sqlx::migrate!`, so rebuild (`cargo build`); `server/build.rs` makes Cargo notice a changed `migrations/` folder. They run automatically at startup, including for `sync`.
3. Update the row structs in `api.rs` if you add columns that endpoints read. Note `load_world` uses `SELECT *` into `BuildRow`/`SnapRow`/`BenchRow`/`RepoRow`; `sqlx::FromRow` ignores extra columns, so adding columns is safe, removing or renaming one breaks those queries at runtime.
4. If the seed should fill the new column, update `server/src/seed.rs`. The seed only fills an empty DB and `sync` (`seed::sync_if_changed`) only adds rows and refreshes descriptive `builds` fields, so existing databases need a backfill in the migration itself.
5. Update [database.md](database.md).

### Change the seed data or estimator model

Both JSON files are compiled in with `include_str!`. Edit them in `research/buildwatch/`, then rebuild. An empty database is seeded from `builds.json`; an existing one picks up a changed file on the next start through `seed::sync_if_changed` (see [seed-data.md](../tracking/seed-data.md)).

## Gotchas / known inconsistencies

- `.env.example` says "Copy to .env", but nothing loads a `.env` file (no dotenv crate). Set variables in the shell or a systemd `EnvironmentFile=`.
- `TRACKER=off` also stops the X news poller and the Discord poller (both spawns are inside `if tracker_enabled`). The README only says it turns the tracker off.
- Unknown `/api/...` paths are not 404: they fall through to `og::shell` and return `index.html` with status 200 and "Page not found" preview tags. Unknown page routes and unknown build ids are also 200. Only a missing `WEB_DIR/index.html` gives a 404 (plain text).
- `og::shell` re-reads `index.html` from disk on every page request (no cache); fine at this traffic, but a hot path if it grows.
- The `<title>` swap in `og::render` only matches the literal `<title>actiVIty</title>`; if `app.html`'s title changes, page titles stop being rewritten (the og block still is).
- `POST /api/editor/sync` spawns `run_once` without any lock, so it can overlap a scheduled run.
- `sync_state` decodes `SUM(...)` into `(i64, i64)`; with no repos linked to an active build, SQLite returns NULL and the decode would fail (500 on `/api/overview`, `/api/activity`, `/api/method`). Not reachable with the shipped seed.
- `README.md`'s API table omits `GET /api/health`, `GET /api/news` and `GET /api/discord`.
- `tower-http` feature `set-header` is enabled in `Cargo.toml` but unused (`cors` is used by `public_api::router`).

## Related

- [api.md](api.md) - every route and its JSON
- [public-api.md](public-api.md) - the public `/api/v1`, embeds and API keys
- [database.md](database.md) - schema and who reads/writes each table
- [config.md](config.md) - environment variables and dependencies
- [../architecture.md](../architecture.md)
- [../tracking/README.md](../tracking/README.md), [../tracking/scoring.md](../tracking/scoring.md), [../tracking/tracker.md](../tracking/tracker.md), [../tracking/history-and-events.md](../tracking/history-and-events.md), [../tracking/x-feed.md](../tracking/x-feed.md), [../tracking/discord-banner.md](../tracking/discord-banner.md), [../tracking/seed-data.md](../tracking/seed-data.md)
- [../frontend/data-and-state.md](../frontend/data-and-state.md)
- [../ops/local-dev.md](../ops/local-dev.md), [../ops/deploy.md](../ops/deploy.md), [../ops/preview-build.md](../ops/preview-build.md)
