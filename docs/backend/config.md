# Server configuration

Every environment variable the server reads, its default and effect, and what each Cargo dependency is for.

> Read this when: you run or deploy the server, add a setting, or wonder why a background feature is not running.

## Key files

| Path | What it does |
|---|---|
| `server/src/main.rs` | The only place env vars are read (helper `var(k)`), plus `RUST_LOG` via `EnvFilter`. |
| `server/.env.example` | Example values with production paths. |
| `README.md` | "Configuration" table (user-facing copy of this list). |
| `server/Cargo.toml` | Dependencies. |

## How variables are read

`main.rs` defines `fn var(k) -> Option<String>`: `std::env::var(k)` with empty or whitespace-only values treated as unset. So `GITHUB_TOKEN=` in a file is the same as not setting it. Nothing loads a `.env` file: export the variables in the shell, or use systemd `Environment=` / `EnvironmentFile=`.

Numbers that fail to parse silently fall back to the default (`.parse().ok()`). An invalid `BIND` or `DATABASE_URL` aborts startup.

## Variables

| Variable | Default (code) | Effect | In `.env.example` | In README |
|---|---|---|---|---|
| `BIND` | `127.0.0.1:8080` | Listen address, parsed as `SocketAddr` (must be `ip:port`, not a hostname). | yes | yes |
| `DATABASE_URL` | `sqlite://activity.db` (relative to working dir) | SQLite file, created if missing, migrated on start. Example uses `sqlite:///var/lib/activity/activity.db`. | yes | yes |
| `WEB_DIR` | `../web/build` (relative to working dir) | Built front end served by `ServeDir`; `og::shell` reads `WEB_DIR/index.html` for every page route. | yes | yes |
| `SITE_URL` | unset | Public origin, e.g. `https://activity.example` (trailing `/` trimmed). Used by `og.rs` for absolute `og:url` / `og:image` URLs in link previews, and by `public_api.rs` for the `url` links in `/api/v1` responses and embeds (`AppState.site_url`). Unset = built from `X-Forwarded-Host` or `Host` plus `X-Forwarded-Proto` (default `http`). | yes | yes |
| `GITHUB_TOKEN` | unset | Bearer token for GitHub API calls in `tracker.rs`. Also changes the `POLL_SECONDS` default. Not sent to Gitea hosts. | yes | yes |
| `POLL_SECONDS` | `300` if `GITHUB_TOKEN` set, else `3600` | Seconds between tracker runs (sleep after each run). Also reported as `sync.intervalSeconds`. | yes | yes |
| `TRACKER` | on | Any value except exactly `off` = on. `off` disables the tracker loop **and** the X and Discord pollers. `sync` subcommand and `POST /api/editor/sync` still work. | yes | yes |
| `EDITOR_TOKEN` | unset | Enables `/api/editor/*` (snapshots, sync, news pins, API keys). Unset = 403 on those routes. Compared exactly against `Authorization: Bearer <token>`. | yes | yes |
| `REVIEW_TOKEN` | unset | Bearer token the Discord bot sends to `PUT /api/editor/review` (the under-review list). `EDITOR_TOKEN` works there too. Neither set = 403. See [../tracking/under-review.md](../tracking/under-review.md). | no | yes |
| `BOT_TOKEN` | unset | Bearer token the tester bot publishes results with: `/api/editor/builds`, `.../benchmarks` and `.../integrity` only. `EDITOR_TOKEN` works there too. Neither set = 403. See [bot-publish.md](bot-publish.md). | no | yes |
| `X_BEARER_TOKEN` | unset | X API v2 app token. Unset = news poller never starts, `/api/news` has `enabled: false` and the site shows editor-pinned posts instead. | no | yes |
| `X_HANDLES` | `nathanRdev,tlafinas` | Comma-separated X handles; whitespace and leading `@` stripped, empties dropped. | no | yes |
| `X_POLL_SECONDS` | `1800` | Seconds between X refreshes. | no | yes |
| `DISCORD_INVITE` | `V3PH3NQwAy` | Invite code for `/api/discord` and the banner. Refresh interval is hard-coded at 1800 s. | no | yes |
| `API_RATE_LIMIT` | `120` | Requests per minute per key on the public `/api/v1` (`public_api::Public`, minimum 1). Non-numbers fall back to 120. Cached embed hits do not count. See [public-api.md](public-api.md#rate-limit). | no | no |
| `RUST_LOG` | `info,sqlx=warn` | `tracing_subscriber::EnvFilter` directives. | yes | no |

Not configurable (hard-coded): DB pool size 8, busy timeout 5 s, Discord refresh 1800 s, HTTP timeouts (tracker 20 s, X 20 s, Discord 15 s), tracker retry (3 attempts, 2 s/4 s backoff), X posts kept (12), `/api/activity` limit max 200, `/api/v1/activity` limit max 100, embed cache 60 s.

Build-time inputs (not env): `research/buildwatch/builds.json` and `research/buildwatch/estimator-model.json` are compiled in via `include_str!`; `server/migrations/` via `sqlx::migrate!`.

## Typical setups

Local development (from `server/`): nothing needed. Defaults give `./activity.db`, `../web/build`, port 8080, tracker on hourly. Set `TRACKER=off` to avoid network calls; set `GITHUB_TOKEN` for 5-minute polling.

Production: `deploy/server-setup.sh` writes a template to `/etc/activity/activity.env` (loaded by `EnvironmentFile=` in `deploy/activity.service`, which also sets `WEB_DIR=/opt/activity/current/web`); fill in `SITE_URL` and tokens there. See [../ops/auto-deploy.md](../ops/auto-deploy.md) and [../ops/deploy.md](../ops/deploy.md).

## Adding a setting

1. Read it in `server/src/main.rs` with `var("NAME")` and a default.
2. Pass it into the struct that needs it (`AppState` in `api.rs`, or a `::new` constructor).
3. Add it to `server/.env.example`, the README "Configuration" table, and this file.

## Dependencies

From `server/Cargo.toml` (package `activity-server` 0.1.0, edition 2024). `server/Cargo.lock` is present in the repo.

| Crate | Version / features | Purpose here |
|---|---|---|
| `anyhow` | 1.0.105 | `Result` and `bail!`/`anyhow!` in main, seed, tracker, news, discord. |
| `axum` | 0.8 | Router, extractors (`State`, `Path`, `Query`, `Json`, `HeaderMap`), `axum::serve`. |
| `chrono` | 0.4.45, `serde` | UTC timestamps, RFC 3339 parsing/formatting, 7-day windows. |
| `reqwest` | 0.13.5, no default features; `json`, `rustls`, `gzip` | Outbound HTTP to GitHub, Gitea/Forgejo, X, Discord. rustls means no OpenSSL needed. |
| `serde` | 1.0.229, `derive` | `Serialize`/`Deserialize` on row structs, query and body structs. |
| `serde_json` | 1.0.157 | `Value`/`json!` for responses and the seed JSON. |
| `sqlx` | 0.9.1, no default features; `runtime-tokio`, `sqlite`, `migrate`, `macros`, `chrono`, `json` | SQLite pool, `query`/`query_as`, `FromRow` derive, `migrate!`. `AssertSqlSafe` wraps the dynamic SQL strings. |
| `tokio` | 1.54.1, `full` | Runtime, `spawn`, `sleep`, `RwLock`, `TcpListener`. |
| `tower-http` | 0.7.1; `fs`, `cors`, `trace`, `compression-gzip`, `set-header` | `ServeDir`/`ServeFile`, `TraceLayer`, `CompressionLayer`, `CorsLayer` (on `/api/v1` only). `set-header` is enabled but unused. |
| `sha2` | 0.11 | SHA-256 of API keys (`public_api::hash_key`). |
| `getrandom` | 0.4 | Random bytes for new API keys (`public_api::generate_key`). |
| `tracing` | 0.1.44 | Log macros. |
| `tracing-subscriber` | 0.3.23, `env-filter` | Log output and `RUST_LOG` filtering. |

No dev-dependencies; tests use only the crate itself.

## Gotchas / known inconsistencies

- `.env.example` says "Copy to .env", but the server never reads `.env`.
- `.env.example` omits `X_BEARER_TOKEN`, `X_HANDLES`, `X_POLL_SECONDS` and `DISCORD_INVITE`; README omits `RUST_LOG`.
- README says `TRACKER=off` "turns the tracker off"; in code it also disables the X and Discord pollers, so `/api/discord` returns only `inviteUrl` and `/api/news` never fills.
- README `DATABASE_URL` default (`sqlite://activity.db`) matches the code; `.env.example` shows a production path instead. Both are fine but differ on purpose.
- README says that without `GITHUB_TOKEN` "the tracker checks hourly"; correct only when `POLL_SECONDS` is unset. `.env.example` sets `POLL_SECONDS=300` with an empty token, which would poll anonymous GitHub every 5 minutes and likely hit the 60/hour limit (each GitHub repo costs up to 5 requests per run).

## Related

- [README.md](README.md) - startup sequence that consumes these
- [api.md](api.md) - editor endpoints gated by `EDITOR_TOKEN`
- [public-api.md](public-api.md) - `API_RATE_LIMIT`, `SITE_URL` links
- [database.md](database.md) - `DATABASE_URL`, backups
- [../tracking/tracker.md](../tracking/tracker.md), [../tracking/x-feed.md](../tracking/x-feed.md), [../tracking/discord-banner.md](../tracking/discord-banner.md)
- [../ops/local-dev.md](../ops/local-dev.md), [../ops/deploy.md](../ops/deploy.md)
