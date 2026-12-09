# Tracking and data logic

How build stats get into actiVIty, how scores are worked out, how repo activity is followed, and how all of it reaches the pages.

> Read this when: you need the big picture of the stat pipeline (seed data, database, tracker, scoring, history, API, pages) before touching any part of it.

## Key files

| Path | What it does |
|---|---|
| `research/buildwatch/builds.json` | The BuildWatch VI data set (23 builds, 10 removed/renamed, score history). Compiled into the server binary. |
| `research/buildwatch/estimator-model.json` | Hardware estimator model (GPUs, CPUs, baselines, measured FPS). Compiled into the server binary. |
| `server/src/main.rs` | Startup: migrate, seed, spawn tracker / news / Discord loops, `sync` subcommand, env vars. |
| `server/src/seed.rs` | Import of `builds.json` into SQLite: first run (`seed_if_empty`, `seed`), later changes (`sync_if_changed`, `sync`). |
| `server/migrations/0001_init.sql` | Schema: `builds`, `snapshots`, `benchmarks`, `images`, `repos`, `repo_stats`, `events`, `http_cache`, `tracker_runs`, `meta`. |
| `server/migrations/0002_news_pins.sql` | `news_pins`: X posts pinned by an editor. |
| `server/migrations/0003_benchmark_retirements.sql` ... `0005_console_fps.sql` | `benchmark_retirements`, `builds.render_res`, `builds.console_fps` (see [database.md](../backend/database.md)). |
| `server/src/tracker.rs` | `Tracker`: polls GitHub and Gitea/Forgejo, writes `events`, `repo_stats`, `tracker_runs`. |
| `server/src/score.rs` | `compute()`: the five-part weighted score, coverage and confidence. Pure function, no DB. |
| `server/src/api.rs` | `/api/*` handlers. Computes scores on every request from the newest snapshot + newest non-retired benchmark. |
| `server/src/news.rs` | Creator posts from the X API (in memory only; editor pins live in `news_pins`, read in `api.rs`). |
| `server/src/discord.rs` | Discord invite name/icon/member counts (in memory only). |
| `web/src/lib/api.ts` | TypeScript types for the API (`Score`, `ScorePart`, `Method`, `ActivityPage` ...). |
| `web/src/lib/estimator.ts` | Client-side hardware estimator (`estimate()`). |

## Pipeline

```
research/buildwatch/builds.json ──(include_str!, compile time)──┐
                                                                v
                       server start: sqlx::migrate! -> seed::seed_if_empty (only if `builds` is empty), else seed::sync_if_changed
                                                                |
                                                                v
   ┌────────────────────────── SQLite (activity.db, WAL) ─────────────────────────────┐
   │ builds  snapshots  benchmarks  images  repos  │ repo_stats  events  http_cache    │
   │ (seeded once; snapshots also from editor API) │ tracker_runs (written by tracker) │
   └──────────────────────────────────────────────────────────────────────────────────┘
        ^                                  ^
        | POST /api/editor/builds/{id}/    | Tracker::run_once  (every POLL_SECONDS, or
        |      snapshots (EDITOR_TOKEN)    |  `activity-server sync`, or POST /api/editor/sync)
        |                                  |   GitHub API / Gitea-Forgejo /api/v1
        |
   api.rs load_world() reads everything per request
        |
        +--> score::compute(inputs(newest snapshot, newest benchmark))  -> Score {value, coverage, confidence, parts}
        +--> ranked(): sort by score, coverage, name; assign rank
        |
        v
   /api/overview  /api/builds  /api/builds/{id}  /api/activity  /api/method  /api/estimator  /api/news  /api/discord
        |
        v
   web/ pages: / (home), /builds, /builds/[id], /activity, /compare, /method, /estimate

   Side feeds: news.rs (X API, X_POLL_SECONDS, memory) + news_pins (DB) -> /api/news -> CreatorNews.svelte
                                 discord.rs (invite API, 1800 s)  -> /api/discord -> DiscordBanner.svelte
```

Steps in order:

1. **Seed data.** `builds.json` is embedded with `include_str!` as `seed::BUILDWATCH_JSON`. On start, `seed_if_empty` imports it into an empty DB; on later starts `sync_if_changed` applies a changed file, append-only. See [seed-data.md](seed-data.md#syncing-a-changed-buildsjson).
2. **DB.** Everything that changes is append-only: a build's state is its newest `snapshots` row; benchmarks are rows in `benchmarks`; repo numbers are rows in `repo_stats`; activity is rows in `events`.
3. **Tracker syncs.** `Tracker::run_once` walks `repos` (all except `kind='untracked'`), fetches repo metadata, commits, releases, tags (GitHub only) and forks, and writes `repo_stats`, `events` and one `tracker_runs` row. See [tracker.md](tracker.md).
4. **Score computation.** Not stored. `api.rs` calls `score::compute` on every request from the newest snapshot and the newest non-retired benchmark for that build. See [scoring.md](scoring.md).
5. **History and events.** Each snapshot in history gets a recomputed `derivedScore`; events feed the activity pages. See [history-and-events.md](history-and-events.md).
6. **API.** Endpoints in `api::router`. The editor endpoints need `Authorization: Bearer $EDITOR_TOKEN`.
7. **Pages.** The SvelteKit app fetches the API (root layout loads `/api/overview` for every page). `/estimate` runs the estimator in the browser. See [estimator.md](estimator.md).

Repo activity is shown but never used in the score.

## What lives where

| Data | Stored in | Written by | Read by |
|---|---|---|---|
| Build identity, text, pros/cons, low-end rank | `builds` | `seed.rs` only | `api.rs` |
| Score inputs (status, verified, fps, stability, graphics, story, reported score) | `snapshots` | `seed.rs`, `POST /api/editor/builds/{id}/snapshots` | `api.rs` -> `score::compute` |
| Benchmark (avg FPS, frames, frames over 50 ms, GPU ...) | `benchmarks` | `seed.rs` only (no API writes benchmarks) | `api.rs` |
| Screenshots | `images` | `seed.rs` | `api.rs` |
| Repo to follow per build | `repos` | `seed.rs` (`insert_repo`), renames by `tracker.rs` | `tracker.rs`, `api.rs` |
| Stars, forks, issues, watchers, pushed time over time | `repo_stats` | `tracker.rs` `record_stats` | `api.rs` |
| Commits, releases, tags, forks | `events` | `tracker.rs` `insert_events` | `api.rs` |
| ETags | `http_cache` | `tracker.rs` `get` | `tracker.rs` |
| Sync log | `tracker_runs` | `tracker.rs` `run_once` | `api.rs` `sync_state` |
| Seed provenance | `meta` (`seeded_from`, `seeded_at`) | `seed.rs` | `api.rs` `sync_state` |
| Creator X posts | memory (`news::Feed`) | `news.rs` | `/api/news` |
| Pinned X posts | `news_pins` | `api.rs` `pin_post` / `unpin_post` | `/api/news` (`pinned`) |
| Discord invite info | memory (`discord::Discord.info`) | `discord.rs` | `/api/discord` |

## Background loops (all started in `server/src/main.rs`)

| Loop | Interval | Enabled when |
|---|---|---|
| `Tracker::spawn` | `POLL_SECONDS`, default 300 with `GITHUB_TOKEN`, 3600 without | `TRACKER` is not `off` |
| `News::spawn` | `X_POLL_SECONDS`, default 1800 | `TRACKER` is not `off` and `X_BEARER_TOKEN` set |
| `Discord::spawn` | 1800 s (hard-coded) | `TRACKER` is not `off` |

Each loop runs once immediately, then sleeps the interval after each run.

## Files in this folder

| File | Covers |
|---|---|
| [scoring.md](scoring.md) | `score.rs`: parts, weights, renormalisation, provenance, confidence, reference GPU, rounding, worked example, tests. |
| [tracker.md](tracker.md) | `tracker.rs`: hosts, API calls, ETags, rate limits, renames, stats, sync log, untrackable sources, `sync`. |
| [history-and-events.md](history-and-events.md) | Snapshots as history, imported score history, renamed/removed builds, activity feed. |
| [estimator.md](estimator.md) | `/estimate` page, `estimator.ts`, the model file, and the home-page release timer (`SinceRelease`). |
| [x-feed.md](x-feed.md) | `news.rs` and `CreatorNews` / `CreatorChip`. |
| [discord-banner.md](discord-banner.md) | `discord.rs` and `DiscordBanner`. |
| [under-review.md](under-review.md) | `review.rs`, the Discord bot's sync and `/review`. |
| [seed-data.md](seed-data.md) | `builds.json` / `estimator-model.json` schemas and the importer. |

## Common tasks

| Task | Where |
|---|---|
| Change a weight or threshold | `server/src/score.rs` (`WEIGHTS`, constants), and the hard-coded texts in `api.rs` `method()`. See [scoring.md](scoring.md). |
| Record a new state for a build | `POST /api/editor/builds/{id}/snapshots`. See [history-and-events.md](history-and-events.md). |
| Force a tracker run | `cargo run --release -- sync` in `server/`, or `POST /api/editor/sync`. |
| Add a build or repo | No API. See [seed-data.md](seed-data.md) and [tracker.md](tracker.md). |
| Update the estimator model | Edit the JSON, rebuild the server. See [estimator.md](estimator.md). |
| Run the tests | `cargo test` in `server/` (score.rs and seed.rs tests). |

## Gotchas / known inconsistencies (area-wide)

- `builds.json` and `estimator-model.json` are compiled in with `include_str!`. Editing them has no effect until the server is rebuilt. An empty database is seeded from `builds.json`; an existing one gets the changes on the next start through `seed::sync_if_changed` (append-only).
- Scores are never stored. Changing `score.rs` changes every current and historical score shown on the site at once.
- The UI calls the imported BuildWatch VI data "old bench reports" and never names the old site or its repo. Older databases still store reasons like `Imported from actiVIty v1 commit ...`; `oldReportsText` in `web/src/lib/format.ts` rewrites them for display. The root `README.md` and `research/buildwatch/README.md` call the source BuildWatch.
- Per-area bug list: see the "Gotchas" section of each file.

## Related

- [scoring.md](scoring.md), [tracker.md](tracker.md), [history-and-events.md](history-and-events.md), [estimator.md](estimator.md), [x-feed.md](x-feed.md), [discord-banner.md](discord-banner.md), [seed-data.md](seed-data.md)
- [../README.md](../README.md), [../architecture.md](../architecture.md), [../glossary.md](../glossary.md)
- [../backend/api.md](../backend/api.md), [../backend/database.md](../backend/database.md), [../backend/config.md](../backend/config.md)
- [../frontend/routes.md](../frontend/routes.md), [../frontend/data-and-state.md](../frontend/data-and-state.md)
