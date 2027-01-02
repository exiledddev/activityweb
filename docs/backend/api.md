# HTTP API

Every route registered in `server/src/api.rs` (`router()`), with parameters, response JSON, tables read and the front-end caller. These `/api/*` routes are the site's own and change with the front end. The stable external API for other sites and apps is `/api/v1` (key-protected, `server/src/public_api.rs`), documented in [public-api.md](public-api.md).

> Read this when: you change or call an endpoint, add a field to a response, or need to know what the front end expects from the server.

## Key files

| Path | What it does |
|---|---|
| `server/src/api.rs` | All handlers, row structs, `load_world`, `summary`, `ranked`, `sync_state`, `check_editor`. |
| `server/src/score.rs` | `Score` / `Part` JSON shape and the `/api/method` constants. |
| `server/src/news.rs`, `server/src/discord.rs` | `snapshot()` methods behind `/api/news` and `/api/discord`. |
| `server/src/public_api.rs`, `server/src/embed.rs` | The public `/api/v1` routes, embeds and `/api/editor/keys`, merged into `router()`. See [public-api.md](public-api.md). |
| `server/src/og.rs` | SPA fallback with per-route link-preview tags and crawler routes (`/robots.txt`, `/sitemap.xml`). |
| `web/src/lib/api.ts` | TypeScript types for these responses and the `api<T>(fetch, path)` helper every caller uses. |

## Conventions

- All JSON keys are camelCase (`#[serde(rename_all = "camelCase")]` or literal keys in `json!`).
- Timestamps are strings. DB-sourced ones are UTC RFC 3339 with second precision and `Z` (e.g. `2026-12-07T17:39:00Z`); `news`/`discord` use `chrono::Utc::now().to_rfc3339()` (sub-second, `+00:00`).
- Errors: `{"error": "<sentence for the user>"}` with the status code. Any internal error becomes 500 with a fixed message. Exception: Axum extractor rejections (bad query string, bad/missing JSON body fields) return Axum's plain-text body with 400/415/422, not `{"error"}`.
- `/api/overview` and `/api/builds` are cached in memory (`JsonCache` in `AppState`, `CACHE_TTL` 10 s) and sent with `Cache-Control: public, max-age=10`. One request computes a key at a time; the others wait on the lock and get its answer, so a burst never starts a second computation. There is no invalidation: database changes (seed sync, tracker run, editor writes) show within 10 s. Other `/api/*` routes set no `Cache-Control` or `ETag` and recompute from the DB every request (the `/api/v1` routes set their own headers, see [public-api.md](public-api.md)). Responses are gzip-compressed by the global `CompressionLayer` when the client sends `Accept-Encoding: gzip`.
- No CORS headers on `/api/*` (`/api/v1` allows `GET` from any origin). Front end and API are same-origin (dev uses the Vite proxy in `web/vite.config.ts`).
- Front-end callers pass the path without `/api`: `api<T>(fetch, '/overview')` fetches `/api/overview`. In the static preview build (`__PREVIEW__`) the same helper reads `./data/*.json` instead.
- Scores are never stored. Every read endpoint that shows a score calls `score::compute` on the latest snapshot plus the latest benchmark of each build.

## Route table

| Method | Path | Handler | Auth | Front-end caller |
|---|---|---|---|---|
| GET | `/api/health` | closure | none | none |
| GET | `/api/overview` | `overview` | none | `web/src/routes/+layout.ts` (`load`) |
| GET | `/api/builds` | `list_builds` | none | `web/src/routes/builds/+page.svelte` (`toggleRetired`, with `?removed=true`) |
| GET | `/api/builds/{id}` | `build_detail` | none | `web/src/routes/builds/[id]/+page.ts`, `web/src/routes/compare/+page.ts` |
| GET | `/api/activity` | `activity` | none | `web/src/routes/activity/+page.ts` (`load`), `web/src/routes/activity/+page.svelte` (`more`) |
| GET | `/api/method` | `method` | none | `web/src/routes/method/+page.ts` |
| GET | `/api/estimator` | `estimator` | none | `web/src/routes/estimate/+page.ts` |
| GET | `/api/news` | `news` | none | `web/src/lib/components/app/CreatorNews.svelte` |
| GET | `/api/discord` | `discord` | none | `web/src/lib/components/app/DiscordBanner.svelte` |
| GET | `/api/review` | `review::list` | none | `web/src/routes/review/+page.ts`, `web/src/routes/+page.ts` |
| PUT | `/api/editor/review` | `review::replace` | review or editor token | the Discord bot on the server, see [../tracking/under-review.md](../tracking/under-review.md) |
| POST | `/api/editor/builds/{id}/snapshots` | `add_snapshot` | editor token | none (curl / scripts) |
| POST | `/api/editor/builds` | `bot_publish::create_build` | bot or editor token | the tester bot, see [bot-publish.md](bot-publish.md) |
| POST | `/api/editor/builds/{id}/benchmarks` | `bot_publish::add_benchmarks` | bot or editor token | the tester bot |
| PUT | `/api/editor/builds/{id}/integrity` | `bot_publish::set_integrity` | bot or editor token | the tester bot |
| POST | `/api/editor/sync` | `sync_now` | editor token | none |
| POST | `/api/editor/news` | `pin_post` | editor token | none (curl) |
| DELETE | `/api/editor/news/{id}` | `unpin_post` | editor token | none (curl) |
| POST | `/api/editor/keys` | `public_api::create_key` | editor token | none (curl), see [public-api.md](public-api.md#key-management-site-owner) |
| GET | `/api/editor/keys` | `public_api::list_keys` | editor token | none (curl) |
| DELETE | `/api/editor/keys/{id}` | `public_api::revoke_key` | editor token | none (curl) |
| GET | `/api/v1` | `public_api::index` | API key | external, see [public-api.md](public-api.md) |
| GET | `/api/v1/summary` | `public_api::summary` | API key | external |
| GET | `/api/v1/builds` | `public_api::builds` | API key | external |
| GET | `/api/v1/builds/{id}` | `public_api::build` | API key | external |
| GET | `/api/v1/activity` | `public_api::activity` | API key | external |
| GET | `/api/v1/embed/top.svg` | `public_api::embed_top_svg` | API key (`?key=`) | external `<img>` |
| GET | `/api/v1/embed/top.html` | `public_api::embed_top_html` | API key (`?key=`) | external `<iframe>` |
| GET | `/api/v1/embed/builds/{id}.svg` | `public_api::embed_build_svg` | API key (`?key=`) | external `<img>` |

The `/api/v1` routes and the key routes are documented in [public-api.md](public-api.md), not below.

## SPA and crawler routes

| Method | Path | Response |
|---|---|---|
| GET | `/robots.txt` | Allows crawling and points to the absolute sitemap URL. The origin comes from `SITE_URL`, or forwarded host/protocol headers. |
| GET | `/sitemap.xml` | Sitemap XML for the public page routes and every build detail page, with a five-minute cache. |

Unknown `/api/...` paths return `404` JSON (`{"error":"API route not found."}`). Unknown page paths and unknown build slugs return the HTML shell with `404` and the not-found link-preview tags. Existing page routes still return the shell with `200`. See [README.md](README.md#startup-sequence-serversrcmainrs) and [../ops/brand-assets.md](../ops/brand-assets.md#open-graph-link-preview-images).

## Shared shapes

### `load_world` (used by overview, builds, build detail)

Reads, per request:

| Table | Query | Kept as |
|---|---|---|
| `builds` | all rows | `builds: Vec<BuildRow>` |
| `snapshots` | all rows ordered by `recorded_at, id` | grouped per build; last = current state |
| `benchmarks` | latest per build (`recorded_at DESC, id DESC`), skipping ids in `benchmark_retirements` | `bench`; each row's `detail` JSON is parsed once on load (`BenchRow::parsed`, giving `scored`, `fair_run`, `pacing_runs`) |
| `repos` | all rows with a `build_id` | keyed by `build_id` (one repo per build) |
| `repo_stats` | latest row per repo (`MAX(observed_at)`) | `stats` |
| `events` | `MAX(created_at)` per repo where `baseline=0` | `last_event` |
| `events` | count per repo, `baseline=0` and `created_at >=` now minus 7 days | `events_7d` |
| `images` | count per build | `images` |

### BuildSummary (`summary()`)

```ts
{
  id: string, name: string, author: string, avatarUrl: string | null,
  vendors: string[],            // parsed from builds.vendors JSON, e.g. ["nvidia","amd"]
  os: string, summary: string,
  status: string | null,        // latest snapshot
  verified: boolean,            // latest snapshot, false if none
  reportedScore: number | null, // BuildWatch hand-typed score, latest snapshot
  metrics: { fps, stability, graphics, story: number | null } | null,
  score: Score | null,          // score::compute(latest snapshot, latest benchmark)
  scoreDelta: number | null,    // current score minus the last different historic derived score; never against an old-test row
  oldTestScore: number | null,  // what the old test gave a build with no fair run yet (its score.value, rank and metrics are null)
  benchmark: { gpu: string|null, avgFps: number|null, totalFrames: number|null, referenceRig: boolean } | null,
  lowEnd: { rank: number, score: number | null } | null,
  repo: {
    key, kind, host, webUrl, untrackedReason, unavailableStatus, lastCheckedAt,
    lastEventAt: string | null, eventsLast7d: number,
    stars: number|null, forks: number|null, pushedAt: string|null
  } | null,
  repoUrl, releasesUrl, repoHost: string | null,
  imageCount: number,
  updatedAt: string, createdAt: string, removedAt: string | null, removedNote: string | null,
  rank?: number                 // only on active builds with a non-null score
}
```

`Score` (from `score::Score`, serialised with Rust field names, which are already single words):

```ts
{ value: number | null, coverage: number, confidence: "high"|"medium"|"low",
  parts: { key, label, weight: number, value: number | null, basis: "measured"|"rated"|"reported"|null, note: string }[] }
```

See [../tracking/scoring.md](../tracking/scoring.md) for how these are computed.

### Ranking (`ranked()`)

Sort key, descending: active before retired, then `score.value` (null = -1), then `coverage * 100` as integer; ties by `name` ascending. `rank` is 1..n over active builds that have a score.

### Event (`EventRow`, from `EVENT_SELECT`)

```ts
{ id: string, repoKey: string, kind: "commit"|"release"|"tag"|"fork", actor: string|null,
  title: string, body: string|null, url: string|null, createdAt: string, seenAt: string,
  timeIsEstimate: boolean, buildId: string|null, buildName: string|null }
```

`EVENT_SELECT` joins `events e JOIN repos r ON r.key = e.repo_key LEFT JOIN builds b ON b.id = r.build_id`. Every event query also filters `e.baseline = 0`.

### SyncState (`sync_state()`)

```ts
{ enabled: boolean,            // AppState.tracker_enabled
  intervalSeconds: number,     // AppState.poll_secs
  lastRun: { startedAt, finishedAt, reposChecked, eventsAdded, errors: string[] } | null, // newest finished tracker_runs row
  trackedRepos: number, untrackedRepos: number,   // repos joined to active builds, by kind
  seededFrom: string | null }  // meta.seeded_from
```

Reads `tracker_runs`, `repos` + `builds`, `meta`.

## Endpoints

### `GET /api/health`

Returns plain text `ok` (not JSON). Touches no tables. Use for load-balancer checks.

### `GET /api/overview`

No params. Response:

```ts
{
  scoresUpdatedAt: string | null,  // when a score last changed on the site (meta `scores_at`, or a newer snapshot/benchmark)
  counts: { builds, verified, estimated, benchmarked, highConfidence, retired, eventsLast7d, reposActiveLast7d: number },
  bestVerified: { nvidia: {id, name, score: number|null} | null, amd: {...} | null },
  progress: { days: {date, nvidia: {score, id, name} | null, amd: ... | null}[], rescores: {date, key}[] },
  builds: BuildSummary[],          // ranked, active only
  recentActivity: Event[],         // 8 newest non-baseline events
  sync: SyncState
}
```

- `counts.builds/verified/estimated/benchmarked/highConfidence` are over active builds only; `retired` is `COUNT(*) FROM listed_builds WHERE removed_at IS NOT NULL`.
- `eventsLast7d` / `reposActiveLast7d`: non-baseline events with `created_at` in the last 7 days.
- `bestVerified[vendor]`: highest `score.value` among verified active builds whose `vendors` contains the vendor.
- `progress` (`server/src/progress.rs` `daily`): for each of the last 14 UTC days (oldest first, today last), the best verified score per vendor at the end of that day. Each build counts with its newest snapshot and newest unretired benchmark that were live by then (`added_at`, else `recorded_at`; a benchmark retired before then does not count) and only if it was not removed by then. Scored with today's `score.rs`; vendors are the build's current ones. `rescores` lists the days in the window from `progress::RESCORES` (11 Dec 2026, `fairTest`) on which every build was rescored; the home chart breaks its line there.
- Tables: everything in `load_world`, plus `events`, `builds`, `tracker_runs`, `repos`, `meta`.

### `GET /api/builds`

| Query | Type | Default | Effect |
|---|---|---|---|
| `removed` | bool | false | `true` includes retired builds (sorted after active ones). |

Response: `{ builds: BuildSummary[] }`. Tables: `load_world`. Note the front end only calls this with `removed=true` (to show retired builds); the default list comes from `/api/overview`.

### `GET /api/builds/{id}`

`id` is the build slug (`builds.id`). Retired builds are included. 404 `{"error": "No build called \"<id>\". Check the link or pick one from the list."}` if unknown.

Response: BuildSummary (with `rank` if any) plus:

| Field | Type | Source |
|---|---|---|
| `details` | string | `builds.details` |
| `pros`, `cons` | string[] | `builds.pros`/`cons` JSON |
| `history` | Snapshot[] | all `snapshots` rows for the build, oldest first. Each is `SnapRow` (`id, buildId, recordedAt, source, sourceRef, editor, reason, reportedScore, status, verified, fps, stability, graphics, story`) plus `derivedScore: number|null` computed with the current latest benchmark. |
| `benchmarks` | Benchmark[] | all `benchmarks` rows, newest first. `BenchRow` fields in camelCase (`id, buildId, recordedAt, source, title, verdict, gpu, cpu, ram, resolution, upscaling, frameGen, rayTracing, consoleProfile, targetFps, avgFps, medianFps, low1Fps, low01Fps, minFps, maxFps, totalFrames, medianMs, p90Ms, p95Ms, p99Ms, over50Ms, over100Ms, longestMs, duration, note`) plus `detail` (parsed JSON or null), `sample` (`"full"` if `totalFrames >= 1000`, `"small"` if > 0, else `"none"`), `referenceRig` (gpu contains `"5060 Ti"`). |
| `images` | `{url, caption}[]` | `images` ordered by `position` |
| `repoDetail` | object or null | the `repos` row as `RepoRow`: `key, buildId, host, kind, owner, name, webUrl, untrackedReason, lastCheckedAt, lastOkAt, lastError, unavailableStatus` |
| `repoStats` | `{repoKey, observedAt, stars, forks, openIssues, watchers, pushedAt}[]` | all `repo_stats` rows for the repo, oldest first |
| `events` | Event[] | up to 100 newest non-baseline events for the repo |

### `GET /api/activity`

| Query | Type | Default | Effect |
|---|---|---|---|
| `build` | string | none | Only events whose repo belongs to this build id (`r.build_id = ?`). |
| `kind` | string | none | `commit`, `release`, `tag` or `fork` (`e.kind = ?`, not validated). `tag` is the exception: every tag once, including those of releases, as its newest event. A release's event then has `kind: "tag"` and the tag as its title. |
| `before` | string | none | Cursor timestamp. Pair with `beforeId` to page safely across events with the same timestamp. |
| `beforeId` | string | none | Cursor event ID; when paired with `before`, selects rows where `created_at < before` or where timestamps match and `id < beforeId`. |
| `limit` | int | 50 | Clamped to 1..200. |

Response:

```ts
{ events: Event[],              // newest first, baseline=0
  nextBefore: string | null,    // createdAt of the last returned event when more exist (fetches limit+1 to know)
  nextBeforeId: string | null, // id of the last returned event when more exist
  repos: (RepoRow & { buildName: string, retired: boolean })[],  // every repo with a build, active builds first, then by LOWER(name)
  sync: SyncState }
```

Tables: `events`, `repos`, `builds`, `tracker_runs`, `meta`.

Paging gotcha: the cursor is a timestamp with strict `<`, so events sharing the boundary `created_at` on the next page are skipped.

### `GET /api/method`

No params. Response:

```ts
{ weights: { key, label, weight, how }[],   // score::WEIGHTS
  targetFps: 30, minFramesForPacing: 1000, referenceGpu: "5060 Ti",
  confidence: { high: string, medium: string, low: string },   // hard-coded sentences in api.rs
  minimumCoverage: 0.5,                     // hard-coded literal, mirrors the 0.5 in score::compute
  testRigs: { primary, lowEnd },            // builds.json siteConstants.testRigPrimary / testRigLowEnd
  importedFrom: object,                     // builds.json "source" (repo, commit, file, extractedAt, liveSite, activityFeed)
  sync: SyncState }
```

Parses the compiled-in `seed::BUILDWATCH_JSON` on every request. Tables: only those in `sync_state`.

### `GET /api/estimator`

Returns `research/buildwatch/estimator-model.json` verbatim (compiled in via `include_str!`) with `Content-Type: application/json`. No DB access. Shape documented in [../tracking/estimator.md](../tracking/estimator.md).

### `GET /api/news`

`News::snapshot()` (in memory) plus `pinned` from the `news_pins` table:

```ts
{ enabled: boolean,           // X_BEARER_TOKEN set
  handles: string[],
  lastFetchedAt: string | null,
  posts: { id, handle, name, avatarUrl: string|null, text, createdAt, url, likes, reposts, replies: number }[], // max 12, newest first
  pinned: { id, handle, url: string }[] }  // all pins, newest post id first
```

When `enabled` is false (or there are no posts) the front end shows up to 6 pins as X single-post embeds, else follow cards. Since pins are read from SQLite, this handler now returns `ApiResult` and can 500. See [../tracking/x-feed.md](../tracking/x-feed.md).

### `GET /api/discord`

`Discord::snapshot()`, in memory, no DB:

```ts
{ inviteUrl: string,  // "https://discord.gg/<DISCORD_INVITE>"
  name: string|null, iconUrl: string|null, members: number|null, online: number|null }
```

All but `inviteUrl` are null until the first successful refresh (and stay null if `TRACKER=off`, since the poller is not started). See [../tracking/discord-banner.md](../tracking/discord-banner.md).

### `GET /api/review`, `PUT /api/editor/review`

The repos under review and the bot's sync that replaces them. Shapes, the name rule and the token are in [../tracking/under-review.md](../tracking/under-review.md#contract).

### `POST /api/editor/builds/{id}/snapshots`

Header `Authorization: Bearer <EDITOR_TOKEN>`. Body (camelCase, `NewSnapshot`):

| Field | Type | Required | Validation |
|---|---|---|---|
| `editor` | string | yes | trimmed, not checked for empty |
| `reason` | string | yes | trimmed length >= 8, else 400 |
| `status` | string | yes | one of `Playable`, `In-Game`, `Private`, `Boots`, `Menus`, `Not Booting` (`STATUSES`), else 400 |
| `verified` | bool | yes | |
| `reportedScore` | int | no | not validated |
| `fps` | number | no | not validated |
| `stability`, `graphics`, `story` | number | no | 0..=100, else 400 |

Effects: inserts one `snapshots` row with `source='editor'` and `recorded_at=now`, then sets `builds.updated_at=now`. Response `{ id: number, recordedAt: string }`.

Errors: 403 if `EDITOR_TOKEN` is unset ("Editing is turned off..."), 401 if the token does not match, 404 if the build does not exist, 400 for validation. The JSON body is extracted before the handler runs, so a malformed body gets Axum's 4xx rejection even without a valid token.

### `POST /api/editor/sync`

Header `Authorization: Bearer <EDITOR_TOKEN>`, no body. Spawns `tracker.run_once()` in the background and immediately returns `{ "started": true }`. Works even when `TRACKER=off`. No lock against an already-running scheduled run.

### `POST /api/editor/news`

Header `Authorization: Bearer <EDITOR_TOKEN>`. Body `{ "url": string }` (`NewPin`). `parse_post_url` accepts `x.com` / `twitter.com` (optional scheme, `www.`, `mobile.`) in the form `/<handle>/status/<id>`; handle 1-15 chars `[A-Za-z0-9_]`, id 1-25 digits. Otherwise 400 "Paste a post link like ...". Inserts into `news_pins` with `INSERT OR IGNORE` (re-pinning is a no-op). Response `{ id, handle }`.

### `DELETE /api/editor/news/{id}`

Header `Authorization: Bearer <EDITOR_TOKEN>`. Deletes the pin with that post id. Response `{ "removed": number }` (0 if absent, not 404). See [../tracking/x-feed.md](../tracking/x-feed.md#pinned-posts-editor-api).

## How to change things

- Add a field to build summaries: edit `summary()` in `server/src/api.rs`, add it to `BuildSummary` in `web/src/lib/api.ts`, update this file.
- Add a route: see [README.md](README.md#add-a-read-endpoint).
- Check a response locally: `cargo run` in `server/`, then `curl -s http://127.0.0.1:8080/api/builds/<id> | jq`.

## Gotchas / known inconsistencies

- `web/src/lib/api.ts` types `BuildDetail.repoDetail` as `RepoSummary & {...}`, but the server sends a plain `RepoRow`: there is no `lastEventAt`, `eventsLast7d`, `stars`, `forks` or `pushedAt` on `repoDetail` (those are on `repo`).
- `Method.importedFrom` in `api.ts` is typed `{repo, commit, liveSite}`; the server sends the whole `source` object (also `file`, `extractedAt`, `activityFeed`).
- Snapshot and benchmark objects also carry `buildId`, which the TS types omit (harmless).
- `README.md`'s API table does not list `/api/health`, `/api/news` or `/api/discord` (it does list the two `editor/news` routes).
- `minimumCoverage: 0.5` in `/api/method` is a literal, not shared with the `0.5` threshold inside `score::compute`; change both together.
- `/api/builds/{id}` and the `/api/v1` routes read every row of `snapshots` on each request (`load_world`), uncached. `/api/overview` and `/api/builds` do too, at most once per 10 s. Never call `serde_json::from_str` on `BenchRow::detail` in a scoring path: read `BenchRow::parsed()` (15 Dec 2026 outage: parsing `detail` inside every `score::compute` call pushed `/api/overview` past the server's single core).
- `api::tests::overview_from_real_seed_is_fast` times `overview_value` on the real `builds.json` seed and fails above 100 ms in release mode (`cargo test --release overview -- --nocapture` prints the time).

## Related

- [README.md](README.md) - server overview, startup, adding endpoints
- [public-api.md](public-api.md) - the stable, key-protected `/api/v1` and embeds
- [database.md](database.md) - tables referenced above
- [config.md](config.md) - `EDITOR_TOKEN`, `TRACKER` and friends
- [../frontend/data-and-state.md](../frontend/data-and-state.md) - how the front end loads these
- [../tracking/scoring.md](../tracking/scoring.md), [../tracking/history-and-events.md](../tracking/history-and-events.md), [../tracking/estimator.md](../tracking/estimator.md), [../tracking/x-feed.md](../tracking/x-feed.md), [../tracking/discord-banner.md](../tracking/discord-banner.md)
- [../ops/preview-build.md](../ops/preview-build.md) - static JSON snapshot of these endpoints
