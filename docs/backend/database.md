# Database

The SQLite schema in `server/migrations/` (`0001_init.sql` through `0013_gitlab_repos.sql`), table by table, with which code writes and reads each table.

> Read this when: you query or change the schema, add a migration, debug data on a live server, or set up backups.

## Key files

| Path | What it does |
|---|---|
| `server/migrations/0001_init.sql` | First migration: 10 tables and 4 indexes. |
| `server/migrations/0002_news_pins.sql` | Adds `news_pins` (editor-pinned X posts). |
| `server/migrations/0003_benchmark_retirements.sql` | Adds `benchmark_retirements` (benchmarks that stopped counting). |
| `server/migrations/0004_render_res.sql` | Adds `builds.render_res`. |
| `server/migrations/0005_console_fps.sql` | Adds `builds.console_fps`. |
| `server/migrations/0006_api_keys.sql` | Adds `api_keys` (keys for the public `/api/v1`). |
| `server/migrations/0007_first_partner_key.sql` | Inserts one `api_keys` row (hash only) for the first partner key, handed out before the server could mint keys. An ordinary migration: it runs when the server starts, like the others. |
| `server/migrations/0008_review_queue.sql` | Adds `review_queue` and `review_sync` (repos under review, sent by the Discord bot). |
| `server/migrations/0010_added_at.sql` | Adds `snapshots.added_at` and `benchmarks.added_at`: when a row went live, when that is later than its `recorded_at`. `seed::sync` sets it on rows it appends; the migration backfills rows synced since 9 Dec 2026 from the builds.json git history, matched by content. Read by `server/src/progress.rs`. |
| `server/migrations/0011_bot_bundles.sql` | Adds `bot_bundles`: what the tester bot published (new builds, testers' runs, integrity checks). |
| `server/migrations/0014_listed_builds.sql` | Adds the `listed_builds` view: `builds` without those that fail gate 0. Everything public reads this, not `builds`. |
| `server/migrations/0015_console_runs.sql` | Adds `snapshots.console_runs`: the fair runs a score came from, as JSON. |
| `server/migrations/0016_release_tags.sql` | Adds `events.tag`, filled for older releases from their link. |
| `server/migrations/0017_mothercore_owner.sql` | Moves mothercore's repo row, stats and events to its new GitHub owner (a transferred repo keeps its history). |
| `server/src/main.rs` | Opens the DB (WAL, foreign keys, busy timeout) and runs `sqlx::migrate!`. |
| `server/src/seed.rs` | Fills `builds`, `snapshots`, `benchmarks`, `images`, `repos`, `meta` on first start; `sync` adds rows (and `benchmark_retirements`) when `builds.json` changes. |
| `server/src/tracker.rs` | Writes `repos` status, `repo_stats`, `events`, `http_cache`, `tracker_runs`. |
| `server/src/api.rs` | Reads everything; the editor API inserts `snapshots` and bumps `builds.updated_at`. |
| `server/src/public_api.rs` | Writes and reads `api_keys`; the `/api/v1` routes read the same tables as `api.rs`. |

## Engine settings

Set in `main.rs` on every connection: `create_if_missing(true)`, `journal_mode = WAL`, `foreign_keys = ON`, `busy_timeout = 5s`, pool of 8. The file is `DATABASE_URL` (default `sqlite://activity.db` in the working directory). WAL creates `activity.db-wal` and `activity.db-shm` next to it.

Types: SQLite has no date type. All times are `TEXT` in UTC RFC 3339 (`2026-12-07T17:39:00Z`), written by `seed::to_utc` or `Utc::now().to_rfc3339_opts(SecondsFormat::Secs, true)`, so string comparison and `ORDER BY` sort chronologically. Booleans are `INTEGER` 0/1. JSON is stored as `TEXT`.

## Relationships

```mermaid
erDiagram
    builds ||--o{ snapshots : "build_id"
    builds ||--o{ benchmarks : "build_id"
    builds ||--o{ images : "build_id"
    builds |o--o| repos : "repos.build_id (nullable)"
    repos ||--o{ repo_stats : "repo_key"
    repos ||--o{ events : "repo_key"
```

`http_cache`, `tracker_runs`, `meta`, `news_pins` and `api_keys` stand alone. No foreign key has `ON DELETE`; the only DELETEs in the code are `unpin_post` on `news_pins` and `seed::sync` replacing a build's `images` rows when the file's list changes (images are display content from `builds.json`, not history).

## Tables

### `builds`

One row per build (community PC port). Primary key is a stable slug.

| Column | Type | Notes |
|---|---|---|
| `id` | TEXT PK | Slug, e.g. `larpcity`. From BuildWatch `id`, or `seed::slug(name)` for removed builds. |
| `name`, `author` | TEXT NOT NULL | |
| `avatar_url` | TEXT | Normalised by `seed::avatar`. |
| `vendors` | TEXT NOT NULL | JSON array, `["nvidia"]`, `["amd"]` or `["nvidia","amd"]`. |
| `os` | TEXT NOT NULL | `windows` or `linux`. |
| `repo_url`, `releases_url`, `repo_host` | TEXT | `repo_url` NULL when private. |
| `summary`, `details` | TEXT NOT NULL DEFAULT `''` | |
| `pros`, `cons` | TEXT NOT NULL DEFAULT `'[]'` | JSON arrays of strings. |
| `low_end_score`, `low_end_rank` | INTEGER | BuildWatch's hand-ranked low-end list. |
| `render_res` | TEXT | Internal render size by default when below the game's own, e.g. `540p` (migration 0004). From `builds.json` `renderRes`; shown as a graphics penalty note. |
| `console_fps` | TEXT | JSON array of `{console: "series-s"\|"series-x", fps, ours, note}`: average FPS per console profile (migration 0005). From `builds.json` `consoleFps`; shown as chips under the build's name. `ours` false = another tester's PC (dashed chip). |
| `origin` | TEXT NOT NULL DEFAULT `'buildwatch-import'` | Only value used today. |
| `created_at` | TEXT NOT NULL | Time of the oldest history entry. |
| `updated_at` | TEXT NOT NULL | Last change to the build's own data; bumped by the editor API. |
| `removed_at`, `removed_note` | TEXT | Set = retired. Builds are never deleted. |

Writes: `seed::seed` (INSERT, active and retired), `api::add_snapshot` (UPDATE `updated_at`). Reads: `api::load_world` (`SELECT *` into `BuildRow`), `overview` (retired count), `activity` (names), `sync_state` (join), `add_snapshot` (existence).

### `snapshots`

Every change to a build's reported state. The newest row (by `recorded_at, id`) is the current state. Append-only.

| Column | Type | Notes |
|---|---|---|
| `id` | INTEGER PK AUTOINCREMENT | |
| `build_id` | TEXT NOT NULL FK `builds(id)` | |
| `recorded_at` | TEXT NOT NULL | |
| `source` | TEXT NOT NULL | `buildwatch-import` (seed) or `editor` (API). Schema comment also lists `benchmark`, not used by code. |
| `source_ref` | TEXT | websiteport commit sha for imported history. |
| `editor`, `reason` | TEXT | Who and why. Editor API requires both; import sets `reason` to "Imported from old bench reports." (older DBs: "Imported from actiVIty v1 commit ..."). |
| `reported_score` | INTEGER | BuildWatch's hand-typed score, reference only (not used in `score::compute`). |
| `status` | TEXT NOT NULL | `Playable`, `In-Game`, `Boots`, `Menus`, `Not Booting`, `Private`. |
| `verified` | INTEGER NOT NULL | 1 = tested by the lab, 0 = estimated. |
| `fps`, `stability`, `graphics`, `story` | REAL | NULL = not measured. Score inputs. |

Index: `snapshots_build (build_id, recorded_at)`.
Writes: `seed::insert_snapshot`, `api::add_snapshot`. Reads: `api::load_world` (all rows).

### `benchmarks`

One normalised schema for all benchmark runs; raw extra structure in `detail`. The newest row per build feeds the score.

| Column | Type | Notes |
|---|---|---|
| `id` | INTEGER PK AUTOINCREMENT | |
| `build_id` | TEXT NOT NULL FK | |
| `recorded_at` | TEXT NOT NULL | |
| `source` | TEXT NOT NULL | Seed writes `buildwatch`. Schema comment says `lab | developer | community`. |
| `title`, `verdict` | TEXT | |
| `gpu`, `cpu`, `ram`, `resolution`, `upscaling`, `frame_gen`, `ray_tracing`, `console_profile` | TEXT | Rig and settings. `gpu` containing `5060 Ti` = reference rig. |
| `target_fps`, `avg_fps`, `median_fps`, `low1_fps`, `low01_fps`, `min_fps`, `max_fps` | REAL | FPS figures. |
| `total_frames` | INTEGER | Frame-time log size; >= 1000 needed for pacing. |
| `median_ms`, `p90_ms`, `p95_ms`, `p99_ms`, `longest_ms` | REAL | Frame times. |
| `over50_ms`, `over100_ms` | INTEGER | Frame counts over the threshold. |
| `duration`, `note` | TEXT | |
| `detail` | TEXT NOT NULL DEFAULT `'{}'` | JSON: `performance`, `vramGrowth`, `memory`, `memoryTables`, `memoryTimeline`, `rayTracing`, `frameTimeSubtitle`, `specs`. |

Index: `benchmarks_build (build_id, recorded_at)`.
Writes: `seed::insert_benchmark` only (no API writes benchmarks). Reads: `api::load_world` (latest per build), `api::build_detail` (all). Both skip benchmarks listed in `benchmark_retirements`.

### `images`

| Column | Type | Notes |
|---|---|---|
| `build_id` | TEXT NOT NULL FK | PK part 1 |
| `position` | INTEGER NOT NULL | PK part 2, display order |
| `url` | TEXT NOT NULL | Only `http...` URLs are imported. |
| `caption` | TEXT | |

Writes: `seed`, and `seed::sync`, which replaces a build's rows when the file's list changes. Reads: `load_world` (count), `build_detail` (list).

### `repos`

Source repositories the tracker watches. At most one per build (the API assumes this): when a build's link changes, `seed::sync` sets the old row's `build_id` to NULL (its stats and events stay) and points the new row at the build. Source archives (a `.zip` link, `gofile.io`, `fluxerusercontent.com`) are `untracked`.

| Column | Type | Notes |
|---|---|---|
| `key` | TEXT PK | `host/owner/name`, e.g. `github.com/owner/name`. For untracked hosts, `host/<rest of path>`. Not changed when the repo is renamed. |
| `build_id` | TEXT FK, nullable | |
| `host` | TEXT NOT NULL | |
| `kind` | TEXT NOT NULL | `github`, `gitlab`, `gitea` (any other host with owner/name, includes Forgejo) or `untracked`. Migration 0013 moved GitLab hosts from `gitea`. |
| `owner`, `name`, `web_url` | TEXT NOT NULL | Updated by the tracker when GitHub reports a rename. |
| `untracked_reason` | TEXT | Shown to users for `untracked`. |
| `last_checked_at`, `last_ok_at`, `last_error` | TEXT | Per tracker run. `last_ok_at` NULL = never synced (first run marks tags as baseline). |
| `unavailable_status` | INTEGER | 404 / 451 when the repo went away; reset to NULL when it answers again. |

Writes: `seed::insert_repo` (INSERT OR IGNORE, so a second build pointing at the same repo gets none), `tracker` (UPDATEs). Reads: `tracker::run_once` (`kind != 'untracked'`), `api::load_world`, `activity`, `sync_state`.

### `repo_stats`

Point-in-time repo numbers. A row is only added when stars/forks/issues/watchers/pushed_at differ from the previous row.

| Column | Type | Notes |
|---|---|---|
| `repo_key` | TEXT NOT NULL FK `repos(key)` | PK part 1 |
| `observed_at` | TEXT NOT NULL | PK part 2 |
| `stars`, `forks`, `open_issues`, `watchers` | INTEGER | |
| `size_kb` | INTEGER | Written, never read by the API. |
| `default_branch` | TEXT | Written, never read by the API. |
| `pushed_at` | TEXT | GitHub `pushed_at`, or Gitea `updated_at`. |

Writes: `tracker::record_stats` (INSERT OR IGNORE). Reads: `load_world` (latest), `build_detail` (all).

### `events`

Repo activity: commits, releases, tags, forks. Insert-only, de-duplicated by `id`.

| Column | Type | Notes |
|---|---|---|
| `id` | TEXT PK | Stable per source: `<repo_key>:commit:<sha>`, `:release:<id>`, `:tag:<name>:<sha>`, `:fork:<id>`. |
| `repo_key` | TEXT NOT NULL FK | |
| `kind` | TEXT NOT NULL | `commit`, `release`, `tag`, `fork`. |
| `actor`, `title`, `body`, `url` | TEXT | `title` NOT NULL. `body` capped at 600 chars. |
| `tag` | TEXT | The tag's name, for tags and releases. NULL for other kinds. |
| `created_at` | TEXT NOT NULL | When it happened at the source. For tags: first-seen time. |
| `seen_at` | TEXT NOT NULL | When the tracker first saw it. |
| `time_is_estimate` | INTEGER NOT NULL DEFAULT 0 | 1 for tags (no date available). |
| `baseline` | INTEGER NOT NULL DEFAULT 0 | 1 = existed before tracking began; kept but every API query filters `baseline=0`. Only tags found on a repo's first run are marked. |

Indexes: `events_created (created_at DESC)`, `events_repo (repo_key, created_at DESC)`, `events_tag (repo_key, tag)` for rows with a tag.
Writes: `tracker::insert_events` (INSERT OR IGNORE). Reads: `api::load_world`, `overview`, `build_detail`, `activity`. Details: [../tracking/history-and-events.md](../tracking/history-and-events.md).

### `http_cache`

| Column | Type | Notes |
|---|---|---|
| `url` | TEXT PK | Full request URL. |
| `etag` | TEXT | Sent back as `If-None-Match`. |
| `updated_at` | TEXT NOT NULL | |

Writes/reads: `tracker::Tracker::get` only. Safe to empty: the next run refetches everything.

### `tracker_runs`

| Column | Type | Notes |
|---|---|---|
| `id` | INTEGER PK AUTOINCREMENT | |
| `started_at` | TEXT NOT NULL | Inserted at run start. |
| `finished_at` | TEXT | NULL while running (or if the run crashed). |
| `repos_checked`, `events_added` | INTEGER NOT NULL DEFAULT 0 | |
| `errors` | TEXT NOT NULL DEFAULT `'[]'` | JSON array of `"<repo_key>: <message>"`. |

Writes: `tracker::run_once`. Reads: `api::sync_state` (newest finished row).

### `meta`

Key/value. Keys in use: `seeded_from` (`Traizeryt/websiteport@<7-char sha>`), `seeded_at`, `seed_hash` (FNV-1a of the `builds.json` the DB last took in), `synced_at`. Written by `seed::seed` and `seed::sync`; `seeded_from` read by `sync_state`, `seed_hash` by `seed::sync_if_changed`. A DB seeded before `seed_hash` existed has no such key, so its first start with the new binary runs a sync.

### `benchmark_retirements`

Added by `0003_benchmark_retirements.sql`. A benchmark that no longer describes its build. The `benchmarks` row stays; this row says it stopped counting.

| Column | Type | Meaning |
|---|---|---|
| `benchmark_id` | INTEGER PK FK `benchmarks(id)` | |
| `retired_at` | TEXT NOT NULL | |
| `reason` | TEXT NOT NULL | Shown nowhere yet; for people reading the DB. |

Writes: `seed::sync` (when a build's `benchmark` is gone from `builds.json`, its `source='buildwatch'` benchmarks are retired). Reads: `api::load_world`, `api::build_detail` (both leave retired benchmarks out). Insert-only.

### `news_pins`

Added by `0002_news_pins.sql`. Creator posts pinned by an editor, shown with X's single-post embed when the X API is off.

| Column | Type | Meaning |
|---|---|---|
| `id` | TEXT PK | X post id from `x.com/<handle>/status/<id>` |
| `handle` | TEXT NOT NULL | X handle from the same URL |
| `added_at` | TEXT NOT NULL | RFC 3339 UTC, second precision |

Writes: `api::pin_post` (`INSERT OR IGNORE`), `api::unpin_post` (`DELETE`). Reads: `api::news` (all rows, sorted in Rust by id length then value). Not append-only: pins are config, not history. See [../tracking/x-feed.md](../tracking/x-feed.md).

### `api_keys`

Added by `0006_api_keys.sql`. Keys for the public data API (`/api/v1`). Only a hash of each key is stored; the key itself is shown once, when it is created.

| Column | Type | Meaning |
|---|---|---|
| `id` | INTEGER PK AUTOINCREMENT | Used by `keys revoke <id>` and `DELETE /api/editor/keys/{id}`. |
| `name` | TEXT NOT NULL | Who the key was given to (1 to 80 characters). |
| `scope` | TEXT NOT NULL DEFAULT `'data'`, CHECK `data`/`embed` | `embed` keys only load `/api/v1/embed/*`. |
| `prefix` | TEXT NOT NULL | First 12 characters of the key (`act_` + 8 hex), to tell keys apart. |
| `key_hash` | TEXT NOT NULL UNIQUE | Hex SHA-256 of the full key (`public_api::hash_key`). |
| `created_at` | TEXT NOT NULL | |
| `revoked_at` | TEXT | Set = the key no longer works. |
| `last_used_at` | TEXT | Time of the last accepted request (written about once a minute). |
| `uses` | INTEGER NOT NULL DEFAULT 0 | Accepted requests, cached embed hits included; counted in memory, added about once a minute. |

Writes: `public_api::create` (INSERT, from `POST /api/editor/keys` and `activity-server keys new`), `public_api::revoke` (UPDATE `revoked_at` once), `Public::flush` (UPDATE `last_used_at`, `uses` once a minute from the in-memory counts that `public_api::authorize` keeps). Reads: `public_api::authorize` (by `key_hash`), `public_api::list`. Not append-only history: rows are updated in place, but never deleted, so a revoked key keeps its row. See [public-api.md](public-api.md).

### `review_queue`

Repos under review, one row per Discord review channel. Written only by `review::replace`, which replaces the whole list (rows are updated and deleted: a live list, not history). See [../tracking/under-review.md](../tracking/under-review.md).

| Column | Type | Notes |
|---|---|---|
| `name` | TEXT PK COLLATE NOCASE | `owner/repo`, lower case. |
| `owner`, `repo` | TEXT NOT NULL | The two halves of `name`. |
| `position` | INTEGER NOT NULL | Order the bot sent (channel order). |
| `opened_at` | TEXT | Channel creation time, if the bot sent it. |
| `first_seen_at` | TEXT NOT NULL | First sync that listed it. |
| `updated_at` | TEXT NOT NULL | Last sync that listed it. |

### `review_sync`

One row (`id = 1`): `synced_at` and `count` of the last bot sync.

### `bot_bundles`

One row per bundle the tester bot sent, written only by `bot_publish.rs`, append-only. `add_to_detail` reads the newest row per build and kind for the build page. Never read by the score or by `seed::sync`. See [bot-publish.md](bot-publish.md).

| Column | Type | Notes |
|---|---|---|
| `sha256` | TEXT PK | Canonical hash of the bundle, also its `Idempotency-Key`. |
| `kind` | TEXT NOT NULL | `build_entry`, `benchmark` or `integrity`. |
| `build_id` | TEXT NOT NULL | FK `builds(id)`. |
| `generated_at` | INTEGER NOT NULL | Unix seconds, from the bundle. Decides which row is newest. |
| `received_at` | TEXT NOT NULL | |
| `shown` | TEXT NOT NULL | JSON of what the build page shows. The bundle itself is not kept: it holds testers' Discord ids and logs. |

## Append-only conventions

- History tables are `bot_bundles`, `snapshots`, `benchmarks`, `benchmark_retirements`, `repo_stats`, `events`, `tracker_runs`. Code only INSERTs into them (plus `tracker_runs` finishing its own row). A change to a build is a new `snapshots` row with `source`, `editor`, `reason`, never an UPDATE.
- Builds are retired (`removed_at`, `removed_note`), never deleted. No code currently retires a build after the seed; do it with a manual SQL UPDATE or add an editor endpoint.
- The one exception is a withdrawn build (a takedown): migration `0012_withdraw_vodka.sql` moves its rows to `withdrawn_*` tables that no code reads. `withdrawn_repos` lists its repos (`owner/repo`): `/api/review` hides them and the tester bot cannot add them again.
- Scores are derived on read (`score::compute`), never stored, so changing the formula re-scores all history.
- `INSERT OR IGNORE` + stable ids make tracker runs idempotent.
- Mutable state lives only in `builds` (descriptive fields, `updated_at`), `repos` (sync status, rename), `http_cache`, `meta`, `news_pins`, `api_keys` (`revoked_at`, `last_used_at`, `uses`).

## Backup and inspection

- WAL mode: the live data may sit in `activity.db-wal` until a checkpoint. Copying only `activity.db` while the server runs can miss recent writes or catch a torn file. Use one of:
  - `sqlite3 /var/lib/activity/activity.db ".backup '/backups/activity-$(date +%F).db'"`
  - `sqlite3 /var/lib/activity/activity.db "VACUUM INTO '/backups/activity.db'"`
  - or stop the service, then copy `activity.db` (plus `-wal`/`-shm` if present).
- Restoring: stop the server, replace the file, remove stale `-wal`/`-shm`, start. Migrations run on start.
- Reset to a fresh seed: stop the server, delete the DB file(s), start. `seed_if_empty` reimports `builds.json`. Tracker history (events, stats) is lost. Usually not needed: a changed `builds.json` is applied by `seed::sync_if_changed` on the next start.
- Inspect: `sqlite3 activity.db` then e.g. `SELECT * FROM tracker_runs ORDER BY id DESC LIMIT 5;`.

## How to change the schema

1. Add the next numbered file, e.g. `server/migrations/0008_<name>.sql`. Do not edit an existing migration such as `0001_init.sql` (sqlx checksums applied migrations and will refuse to start).
2. Backfill existing rows inside the migration if needed; the seed only runs on an empty `builds` table and `sync` does not backfill new columns.
3. Update the writers (`seed.rs`, `tracker.rs`, `api.rs`) and the row structs in `api.rs` if the API should expose the column.
4. `cargo build && cargo run` against a copy of a real DB to check the migration applies; `cargo test`.
5. Update this file and [api.md](api.md).

## Gotchas / known inconsistencies

- `sqlx::migrate!` embeds `server/migrations/` at compile time. `server/build.rs` (`cargo:rerun-if-changed=migrations`) makes Cargo rebuild when a migration is added, changed or removed; don't remove it, or a commit that only adds a `.sql` file reuses the cached binary and the migration never runs.
- `benchmarks.source` comment says `lab | developer | community`; the seed writes `buildwatch`.
- `snapshots.source` comment lists `benchmark`; nothing writes it.
- `README.md` says SQLite "backs up by copying one file". With WAL that is only safe after a checkpoint or with the server stopped; prefer `.backup`.
- `repos.key` keeps the original owner/name after a GitHub rename, while `owner`/`name`/`web_url` change.
- Tag events get `created_at = now()` at first sight, so on a repo's later runs a newly seen old tag appears as fresh activity (flagged with `time_is_estimate=1`).

## Related

- [README.md](README.md) - server overview and adding a migration
- [api.md](api.md) - which endpoint reads which table
- [config.md](config.md) - `DATABASE_URL`
- [public-api.md](public-api.md) - `api_keys` and the public API
- [../tracking/tracker.md](../tracking/tracker.md), [../tracking/history-and-events.md](../tracking/history-and-events.md), [../tracking/seed-data.md](../tracking/seed-data.md), [../tracking/scoring.md](../tracking/scoring.md)
- [../ops/deploy.md](../ops/deploy.md)
