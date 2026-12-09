# Architecture

How the front end, server, database and background pollers fit together, and how a request flows through them.

> Read this when: you are new to the repo, or a change crosses the web/server boundary.

## Key files

| Path | What it does |
|---|---|
| `server/src/main.rs` | Config from env, DB open + migrate, seed, spawns background loops, builds the router, serves `web/build`. |
| `server/src/api.rs` | All `/api/*` handlers. Loads data and computes scores per request. |
| `server/src/score.rs` | Pure scoring function. |
| `server/src/tracker.rs` | GitHub / Gitea polling loop. |
| `server/src/news.rs`, `server/src/discord.rs` | In-memory X and Discord pollers. |
| `server/src/og.rs` | HTML shell with per-route Open Graph / Twitter tags for link previews. |
| `server/migrations/0001_init.sql` | SQLite schema. |
| `web/src/lib/api.ts` | Typed fetch wrapper and the TS mirror of the API JSON. |
| `web/src/routes/+layout.ts` | Loads `/api/overview` for every page. |

## Shape

```
                    browser (client-only SvelteKit app, ssr = false)
                         |  GET /, /builds/x -> index.html with per-route OG tags (og.rs)
                         |  GET /robots.txt, /sitemap.xml -> crawler routes (og.rs)
                         |  GET /_app/..., /og/*.jpg -> static files
                         |  GET /api/...     -> JSON
                         v
   nginx (planned, TLS) -> activity-server  (one Rust binary, BIND=127.0.0.1:8080)
                            |-- Axum router: /api/* (api.rs), crawler routes, static WEB_DIR, fallback og::shell
                            |-- tracker loop (tracker.rs)  every POLL_SECONDS  -> GitHub / Gitea APIs
                            |-- news loop    (news.rs)     every X_POLL_SECONDS -> X API (in memory)
                            |-- discord loop (discord.rs)                       -> Discord invite API (in memory)
                            v
                         SQLite file (WAL), DATABASE_URL
                            builds, snapshots, benchmarks, images, repos, repo_stats,
                            events, http_cache, tracker_runs, meta, news_pins
```

`TRACKER=off` disables all three background loops.

## Lifecycle

1. **Build time.** `sqlx::migrate!` embeds `server/migrations/`; `include_str!` embeds `research/buildwatch/builds.json` and `estimator-model.json`. `pnpm build` writes `web/build`.
2. **Start.** Open DB in WAL mode, run migrations, `seed::seed_if_empty` imports `builds.json` if `builds` is empty, otherwise `seed::sync_if_changed` applies a changed `builds.json`, spawn loops, serve.
3. **Background.** The tracker appends `events`, `repo_stats` and `tracker_runs` rows and caches ETags in `http_cache`. Repo activity never changes scores.
4. **Page request.** `og::shell` reads `WEB_DIR/index.html`, rewrites `<title>` and the og block for the route (build pages look up `builds.name/summary`), and returns it. Unknown routes/builds keep the not-found card and use HTTP 404. Unknown `/api/...` paths return JSON 404s. The browser app then calls the API.
5. **API request.** A handler loads rows, picks each build's newest `snapshots` row and newest `benchmarks` row, runs `score::compute`, and returns JSON. Scores are never stored.
6. **Edits.** The only writes from outside are the `/api/editor/*` routes behind `EDITOR_TOKEN`: new snapshots (append-only history), a manual sync, pinning/unpinning X posts (`news_pins`), and creating/revoking public API keys (`api_keys`). Other sites read data through the key-protected `/api/v1` (see [backend/public-api.md](backend/public-api.md)).

## Front-end data flow

- `routes/+layout.ts` fetches `/api/overview` for every page and refreshes it every 60 s via `invalidate('app:overview')`.
- `/activity`, `/builds/[id]`, `/compare`, `/estimate`, `/method` have their own `+page.ts` loaders.
- `CreatorNews` (`/api/news`, API posts or editor-pinned posts) and `DiscordBanner` (`/api/discord`) fetch on mount.
- The hardware estimator runs entirely in the browser (`web/src/lib/estimator.ts`) from the `/api/estimator` model.
- In the preview build (`PREVIEW=1`) `api()` reads `./data/*.json` snapshots instead, and routing is hash-based.

Details: [frontend/data-and-state.md](frontend/data-and-state.md), [backend/api.md](backend/api.md), [tracking/README.md](tracking/README.md).

## Related

- [README.md](README.md) (index)
- [backend/README.md](backend/README.md)
- [frontend/README.md](frontend/README.md)
- [tracking/README.md](tracking/README.md)
- [ops/deploy.md](ops/deploy.md)
