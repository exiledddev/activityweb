# Seed data

The BuildWatch VI data set in `research/buildwatch/`, how `server/src/seed.rs` imports it into an empty database, and how a changed file reaches a database that already exists.

> Read this when: you need the shape of `builds.json` or `estimator-model.json`, want to re-seed, add a build, or change the importer.

## Key files

| Path | What it does |
|---|---|
| `research/buildwatch/README.md` | Research notes on BuildWatch VI (source site, tracking, scoring critique, table of all builds). |
| `research/buildwatch/builds.json` | Every build, removed/renamed builds, score history, low-end ranking, site constants. Embedded as `seed::BUILDWATCH_JSON`. |
| `research/buildwatch/estimator-model.json` | Hardware estimator model. Embedded in `api.rs` `estimator()`. |
| `server/src/seed.rs` | `seed_if_empty`, `seed`, `sync_if_changed`, `sync`, `SyncReport`, `data_hash`, `insert_project`, `insert_repo`, `insert_snapshot`, `insert_benchmark`, helpers `to_utc`, `metric`, `slug`, `repo_ref`, `avatar`, `vendors`. |
| `server/src/main.rs` | Calls `seed::seed_if_empty(&pool)` after migrations on every start, and `seed::sync_if_changed(&pool)` when it did not seed. |
| `server/src/api.rs` `method()` | Also reads `BUILDWATCH_JSON` at request time for `siteConstants.testRigPrimary/testRigLowEnd` and `source`. |

## `builds.json` schema

Extracted read-only from `Traizeryt/websiteport` `builds.js` at commit `ac74f71...` (2026-12-07). Inspect with `python3 -I -c "import json; d=json.load(open('research/buildwatch/builds.json')); print(d.keys())"` rather than printing it (it is large).

### Top level

| Key | Type | Used by seed? |
|---|---|---|
| `_about` | string | no |
| `source` | `{repo, commit, file, extractedAt, liveSite, activityFeed}` | `commit` (first 7 chars) -> snapshot reasons and `meta.seeded_from`; whole object -> `/api/method` `importedFrom` |
| `siteUpdated` | ISO time | no |
| `siteConstants` | `{playablePredictionLabel, playableEtaTarget, exeReleasedAt, testRigPrimary, testRigLowEnd, readinessBarRule, readiness, statusValues, mirrorsEnabled}` | not by seed; `testRigPrimary`/`testRigLowEnd` by `/api/method` |
| `summary` | counts (`totalBuilds`, `verified`, `byVendor`, `offGitHub` ...) | no |
| `projects[].renderRes` | string, optional: the default render size when below the console's 720p (`"540p"`, red note), or the fair run's when above it (`"1080p"`, green note) | yes -> `builds.render_res`, synced like the other descriptive fields |
| `projects[].consoleFps` | array, optional: `{console: "series-s"\|"series-x", fps, ours, note}` | yes -> `builds.console_fps` (JSON text; unknown consoles and non-numbers dropped), synced like the other descriptive fields |
| `lowEndRanking` | `[{rank, url, score, name}]` (5) | yes, matched to projects by `url` -> `builds.low_end_rank/low_end_score` |
| `projects` | array (23) | yes |
| `removedBuilds` | object keyed by old name (11) | yes; `sync` retires the ones still active |

### `projects[]`

| Field | Type | Seed target |
|---|---|---|
| `id` | string slug | `builds.id` (required) |
| `name` | string | `builds.name` (default: id) |
| `author` | string | `builds.author` |
| `avatar` | URL or relative path | `builds.avatar_url` via `avatar()` (GitHub `.png` -> `avatars.githubusercontent.com`, relative -> raw websiteport URL) |
| `score` | int | `snapshots.reported_score` (current record) |
| `status` | string | `snapshots.status` (default `Playable`) |
| `vendor` | `"nvidia"`, `"amd"`, `"both"`, `"nvidia+amd"`, or an array | `builds.vendors` (JSON array) via `vendors()` |
| `os` | `windows` / `linux` | `builds.os` |
| `verified` | bool | `snapshots.verified` |
| `url` | URL or `#` | `builds.repo_url` (only if it starts with `http`), and `repos` via `repo_ref()` |
| `releasesUrl` | URL, optional | `builds.releases_url` |
| `updated` | ISO time | `builds.updated_at`; time of the current-record snapshot and the benchmark |
| `desc` | string | `builds.summary` |
| `details` | string | `builds.details` |
| `metrics` | `{fps, stability, graphics, story}` as strings (`"85%"`, `"27.3"`, `"N/A"`) | snapshot metrics via `metric()` |
| `pros`, `cons` | string arrays | `builds.pros/cons` (JSON text) |
| `images` | `[{src, caption, rawUrl?}]` | `images` rows (`rawUrl` else `src`, only `http...`), `position` = index |
| `benchmark` | object or null | `benchmarks` row via `insert_benchmark` |
| `scoreHistory` | `[{at, commit, score, status, verified, fps, stability, graphics, story}]` | `snapshots` rows |
| `rankOverall`, `rankByVendor`, `derived`, `repoPopup`, `gimzzyPopup` | various | ignored (`derived` holds research-computed values such as `metricsNumeric`, `githubRepo`) |

### `projects[].benchmark`

Three shapes exist; `insert_benchmark` folds them into one `benchmarks` row.

| Part | Fields |
|---|---|
| top | `title`, `verdict`, `note`, `specs`, `performance`, `frameTime`, `vramGrowth`, optional `memory` (`peakVramMb`, `avgVramMb`, `budgetVramMb`, `peakRamMb`, `avgRamMb`, `privateRamMb`, `commitPeakMb`, `minFreeRamMb`, `note`), `memoryTables` (foxhound, VIctory-MA), `memoryTimeline` (`subtitle`, `budgetGb`, `points` of `{label, vramGb, ramGb}`), `rayTracing` (`mode`, `onFps`, `offFps`, `onMedianMs`, `offMedianMs`, `onP99Ms`, `offP99Ms`, `onVramMb`, `offVramMb`, `note`) |
| `specs` | `gpu`, `cpu` or `cpuRam`, `ram`, `resolution`, `upscaling`, `frameGen`, `rayTracing`, `consoleProfile`, `runtime` |
| `performance` | Either `bars: [{label, value}]` (labels: Average, Median, 1% Low, 0.1% Low, Max FPS / Highest Sample / Peak, Min FPS / Lowest Sample / Low / Min Equiv) or flat `avgFps`, `medianFps`, `maxFps`, `minFps`; plus `targetFps`, `footerLeft`, `footerRight`, `duration`, `activeReadings` |
| `frameTime` | `totalFrames`, `medianMs`, `p90Ms`, `p95Ms`, `p99Ms`, `over50Ms`, `over100Ms`, `longestMs`, `subtitle`, `windows` |

Mapping notes: `duration` = `performance.duration` else `footerRight`. `detail` (JSON) keeps `performance`, `vramGrowth`, `memory`, `memoryTables`, `memoryTimeline`, `rayTracing`, `frameTimeSubtitle`, `specs`. `source` is set to `'buildwatch'`. `recorded_at` = the project's `updated` (not the real run date).

### `removedBuilds.{oldName}`

| Field | Meaning |
|---|---|
| `lastSeenCommit`, `lastSeenAt` | Last websiteport commit/time the build was present |
| `record` | Last full project record (same fields as `projects[]`, minus ranks/derived/history) |
| `scoreHistory` | As in projects |
| `renamedTo` | New name, or null if removed |
| `note` | Optional explanation (e.g. the `larp` repo rename) |

See [history-and-events.md](history-and-events.md) for how renames and removals are stored.

## `estimator-model.json` schema

| Key | Shape |
|---|---|
| `_about` | string |
| `gpus` | 42 x `{id, name, vendor: "nvidia"|"amd", perf (RTX 5060 Ti = 1.0), defaultVram (GB)}` |
| `cpus` | 57 x `{id, name, group, perf}` |
| `buildBaselines` | `{buildId: {avg, low, peak, gpuPerf, cpuPerf, cpuW, gpuW, vramNeed, ramNeed, amdPenalty, nvPenalty, baseStab}}` for 10 builds |
| `consoleProfile` | `{baseline, seriesXOverS, _basis}`: baselines are Series X; Series X / Series S FPS ratio on the same PC |
| `measuredRtOffMedianFpsByGpu` | `{buildId: {gpuId: fps}}` for 6 builds |
| `fallbackBaseline` | string (BuildWatch's rule for builds without a baseline; not implemented) |
| `formula` | object of strings documenting BuildWatch's formula (`measuredPath`, `modelPath`, `sub4060Penalty`, `cpuAdj`, `ramPenalty`, `vramPenalty`, `rtMult`, `softCap`, `low`, `peak`, `low01`, `medianFrameMs`, `stability`, `verdict`, `bottleneck`, `stutterRisk`, `uiTheatre`) |

Not imported into SQLite. Served as is by `/api/estimator`. See [estimator.md](estimator.md).

## How the import runs

`seed_if_empty(pool)`: `SELECT COUNT(*) FROM builds`; if 0, `seed(pool, BUILDWATCH_JSON)` and log "seeded the database from the BuildWatch import".

`seed()` in one transaction:

1. Parse JSON; `source_commit` = first 7 chars of `source.commit`.
2. Collect `inherited` history: for each removed build with `renamedTo`, its `scoreHistory` under the new name.
3. Build the low-end map by URL.
4. For each project: insert `builds` (`origin='buildwatch-import'`, `created_at` = first history time or `updated`); insert history snapshots (inherited + own, sorted), plus the current record if it differs; insert benchmark; insert images; insert repo (`INSERT OR IGNORE`).
5. For each removed build without `renamedTo`: insert a retired build (`id = slug(name)`, `removed_at`, `removed_note`), its snapshots, benchmark and repo.
6. `INSERT OR REPLACE INTO meta`: `seeded_from = "Traizeryt/websiteport@{sha7}"`, `seeded_at = now`, `seed_hash = data_hash(builds.json)`.
7. Commit.

Result with the current file (checked 2026-12-08 by seeding an empty database): 30 builds (23 current, 7 retired), 310 snapshot rows (imported history plus current-record rows where they differ), 15 benchmarks (retired builds without a rename have none), 686 images (images of retired builds are not imported), 28 repos (20 `github`, 4 `gitea`, 4 `untracked`).

### Idempotency of `seed`

- The guard is only "is `builds` empty". If any build exists, `seed` does not run; a changed `builds.json` goes through `sync` instead (next section).
- `seed()` itself is not idempotent: `builds`, `snapshots`, `benchmarks`, `images` use plain `INSERT` (a second run fails on the `builds` primary key and the transaction rolls back). Only `repos` uses `INSERT OR IGNORE` and `meta` `INSERT OR REPLACE`.
- Because everything is in one transaction, a failed seed leaves the DB empty and it is retried on the next start.

## Syncing a changed `builds.json`

`sync_if_changed(pool)` runs on every start that did not seed. It compares `data_hash(BUILDWATCH_JSON)` (FNV-1a, 64-bit) with `meta.seed_hash` and, if they differ, runs `sync(pool, BUILDWATCH_JSON)` in one transaction. With the auto-deploy, that means a push that edits `builds.json` reaches the live DB on the deploy's restart. Log line: `synced the database with builds.json added=[...] updated=[...] retired_benchmarks=N`.

For each `projects[]` entry:

| Case | What `sync` does |
|---|---|
| No build with that `id` | `insert_project`, exactly as `seed` would (history, current record, benchmark, images, repo). |
| Descriptive fields differ (name, author, avatar, vendors, os, links, desc, details, pros, cons, low-end score/rank, render size) | `UPDATE builds` (these are mutable, not history). |
| Record (score, status, verified, fps, stability, graphics, story) differs from the build's newest `source='buildwatch-import'` snapshot | Appends a snapshot at the project's `updated` (never earlier than that snapshot), reason "Updated from the actiVIty data file (builds.json) at ...". Editor snapshots are not compared, so an unchanged record never overrides an editor's change. |
| `benchmark` present and different from the newest non-retired benchmark (title, note, total frames, `detail`) | Appends a benchmark. |
| `benchmark` missing or null | Retires the build's non-retired `source='buildwatch'` benchmarks (`benchmark_retirements`). The rows stay; scores and build pages stop using them, as if the build had been seeded without one. |
| Image list (position, URL, caption of each `http` image) differs from the build's `images` rows | Deletes the build's `images` rows and inserts the file's. Images come only from `builds.json` and are not history, so the file is the source: a picture taken out of the file leaves the site. |
| Repo | `INSERT OR IGNORE`, as in `seed`. When the build's link changed, the old repo row is detached (`build_id` NULL, history kept) and the new one points at the build. |

`updated_at` becomes `MAX(updated_at, project.updated)` for builds that changed. Then `meta.seed_hash` and `meta.synced_at` are written.

A `removedBuilds` entry with `renamedTo` null whose build (`slug(name)`) is still active and no longer in `projects` is retired: `removed_at` = its `lastSeenAt`, `removed_note` = its `note` (default "Removed from the old bench reports."). Its rows stay; it leaves `/api/builds`. Log field `retired_builds`. To take a build off the site, move its entry from `projects` to `removedBuilds` (Vesper, 10 Dec 2026). A retired build keeps its page and history. To withdraw one completely (a takedown), delete it from `projects` instead and move its rows out with a migration, as `0012_withdraw_vodka.sql` does.

Not synced: renames in `removedBuilds` (`renamedTo` set), `scoreHistory` of existing builds, `lowEndRanking` entries whose URL matches no project, and builds that disappear from `projects` (left as they are).

Tests: `sync_appends_and_retires_without_touching_editor_rows` and `sync_after_a_fresh_seed_is_a_no_op`. Checked by hand on 7 Dec 2026: a DB seeded by the pre-sync binary (`d2d0f7e`), then started with the new one, gave the same overview (counts, scores, vendors, benchmarks, order) as a fresh seed of the same file.

## Common tasks

### Re-seed from scratch

1. Stop the server.
2. Delete the SQLite file (`DATABASE_URL`, default `sqlite://activity.db` relative to where the server runs; also delete `-wal` and `-shm` files).
3. Rebuild if `builds.json` changed (`cargo build --release`), since it is compiled in.
4. Start the server. All tracker data (`events`, `repo_stats`, `tracker_runs`, `http_cache`) and editor snapshots are lost; the tracker repopulates events on its next runs.

### Add a build to a running site by hand (keeps history)

Only for builds that should not go into `builds.json`. There is no API to create builds. Use SQL, then the editor API for its state:

```sql
INSERT INTO builds (id, name, author, vendors, os, repo_url, repo_host, summary, created_at, updated_at, origin)
VALUES ('newbuild', 'NewBuild', 'someone', '["nvidia"]', 'windows', 'https://github.com/o/r', 'github.com', 'One line.', '2026-12-07T00:00:00Z', '2026-12-07T00:00:00Z', 'manual');
INSERT INTO repos (key, build_id, host, kind, owner, name, web_url)
VALUES ('github.com/o/r', 'newbuild', 'github.com', 'github', 'o', 'r', 'https://github.com/o/r');
```

Then `POST /api/editor/builds/newbuild/snapshots` with status, verified and metrics. Until a snapshot exists the build has no status and no score. Benchmarks and images also need SQL (`benchmarks`, `images`).

### Add or change a build through the seed file (preferred)

Add an entry to `projects` in `builds.json` with at least `id`, `name`, `author`, `vendor`, `os`, `status`, `verified`, `metrics`, `updated`, `url`; rebuild and restart (or push and let the deploy run). New databases get it from the seed, existing ones from `sync`.

### Change the importer

Edit `server/src/seed.rs`, add a test next to `parses_metrics` / `classifies_hosts`, run `cargo test`, then re-seed a scratch DB (`DATABASE_URL=sqlite:///tmp/t.db TRACKER=off cargo run`) and check `/api/builds?removed=true`.

## Tests in `seed.rs`

| Test | Checks |
|---|---|
| `parses_metrics` | `"85%"` -> 85, `"N/A"` -> None, `"27.3"` -> 27.3 |
| `classifies_hosts` | github URL -> `github`; `git.leonida.now/leonida/mandy/releases` -> key `git.leonida.now/leonida/mandy`; `discord.gg` -> `untracked`; `slug("KLBF Lab") == "klbf-lab"` |

## Gotchas / known inconsistencies

- `benchmarks.source` is written as `'buildwatch'`, but the schema comment lists `lab | developer | community`.
- `benchmarks.recorded_at` is the project's `updated` time, not when the benchmark was run.
- Whiplash's URL is `#`, so it gets `repo_url` NULL and no `repos` row (not even `untracked`).
- `oceanport.site/SpaYco/OceanDrive` is classified as `gitea` by `repo_ref`'s catch-all (see [tracker.md](tracker.md)).
- If `pros`/`cons` were missing, `p["pros"].to_string()` would store the text `null` rather than `[]` (all current projects have them).
- Names: UI text says "old bench reports"; research and `README.md` say "BuildWatch VI"; older DB rows say "actiVIty v1".
- The research README says history was "rebuilt from 138 git commits"; the file contains 313 entries from 88 distinct commits (the rest of the 138 changed nothing score-related, presumably).

## Related

- [README.md](README.md), [history-and-events.md](history-and-events.md), [tracker.md](tracker.md), [estimator.md](estimator.md), [scoring.md](scoring.md)
- [../backend/database.md](../backend/database.md), [../backend/config.md](../backend/config.md)
- [../ops/local-dev.md](../ops/local-dev.md)
