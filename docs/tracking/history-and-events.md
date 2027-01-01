# History and events

How build changes become `snapshots` history rows, how the imported BuildWatch score history and renamed/removed builds are stored, and how repo `events` become the activity feed.

> Read this when: you work on a build's History tab, the activity feed, the editor API, or anything that reads `snapshots` or `events`.

## Key files

| Path | What it does |
|---|---|
| `server/migrations/0001_init.sql` | `snapshots`, `builds.removed_at/removed_note`, `events`. |
| `server/src/seed.rs` | Imports history: `snap_from_history`, `snap_from_record`, `same`, `insert_snapshot`, rename inheritance, retired builds. |
| `server/src/api.rs` | `add_snapshot` (editor), `build_detail` (history + `derivedScore`), `summary` (`scoreDelta`), `activity`, `overview` (`recentActivity`), `EVENT_SELECT`. |
| `server/src/tracker.rs` | Writes `events` (see [tracker.md](tracker.md)). |
| `web/src/routes/builds/[id]/+page.svelte` | History tab (chart of `derivedScore` vs `reportedScore`, table), Activity tab. |
| `web/src/routes/activity/+page.ts`, `+page.svelte` | Global feed with filters and "load more". |
| `web/src/lib/components/app/EventRow.svelte` | One event row. |

## Snapshots: the history of a build's state

A build's state is never updated in place. Each change is a new `snapshots` row; the newest one (`ORDER BY recorded_at, id`, last) is the current state.

| Column | Meaning |
|---|---|
| `build_id` | `builds.id` |
| `recorded_at` | When the state was recorded (UTC RFC 3339). For imports: the BuildWatch commit time. |
| `source` | `buildwatch-import` (seed) or `editor` (editor API). The schema comment also lists `benchmark`; no code writes it. |
| `source_ref` | Short websiteport commit sha for imported history rows; NULL otherwise. |
| `editor` | Who made the change (editor API only). |
| `reason` | Why it changed. Required (>= 8 chars) for editor changes. |
| `reported_score` | BuildWatch's hand-typed 0-100 score, kept for reference. Not used in scoring. |
| `status` | `Playable`, `In-Game`, `Private`, `Boots`, `Menus`, `Not Booting` |
| `verified` | 1 = tested, 0 = estimated |
| `fps`, `stability`, `graphics`, `story` | Score inputs; NULL = not measured |
| `added_at` | When the row went live, if later than `recorded_at` (migration 0010). `seed::sync` sets it on rows it appends, because `recorded_at` comes from the project's `updated` stamp, which a change can leave as it was (the 11 Dec 2026 fair-test rows are dated 7-8 Dec). NULL = live from `recorded_at`. Read by the home page's daily progress (`server/src/progress.rs`). Benchmarks have the same column. |

The derived score is not stored. `build_detail` adds `derivedScore` to each history row by running `score::compute` on that row plus the build's **newest** benchmark, and `oldTest` (`api::OldTest::row`): true for a result from the old test, which is shown as history and never gives a score or rank.

### Editor changes

`POST /api/editor/builds/{id}/snapshots` (`api.rs` `add_snapshot`), header `Authorization: Bearer $EDITOR_TOKEN`:

```json
{ "editor": "name", "reason": "New 10-minute run on the reference rig", "status": "Playable",
  "verified": true, "reportedScore": null, "fps": 19.2, "stability": 82, "graphics": 85, "story": null }
```

Checks: editing on (`EDITOR_TOKEN` set, else 403), token matches (else 401), `reason` trimmed length >= 8, `status` in `STATUSES`, stability/graphics/story within 0-100, build exists (else 404). Then it inserts with `source='editor'`, `recorded_at=now`, and sets `builds.updated_at=now`. Returns `{ "id", "recordedAt" }`.

Every field is a full replacement: omitted metrics become NULL (not measured), they are not carried over from the previous snapshot. There is no API to edit builds, benchmarks, images or repos.

## Imported score history

`builds.json` gives each project and each removed build a `scoreHistory` array, rebuilt from the websiteport git log: one entry per commit that changed score, status, verified or a metric. Entry fields: `at`, `commit`, `score`, `status`, `verified`, `fps`, `stability`, `graphics`, `story` (metrics as BuildWatch strings like `"85%"`, `"N/A"`).

`seed.rs` turns each entry into a snapshot:

- `recorded_at = to_utc(at)`, `source = 'buildwatch-import'`, `source_ref = commit`, `reported_score = score`, metrics parsed by `metric()` (`"N/A"` -> NULL).
- `reason = "Imported from old bench reports."` (databases seeded before 8 Dec 2026 hold "Imported from actiVIty v1 commit {sha}."; the build page shows those through `oldReportsText` in `web/src/lib/format.ts`)
- After history, the project's current record (`snap_from_record`, timed at the project's `updated`) is added only if it differs from the last history entry (`same()` compares score, status, verified and the four metrics). Its reason is `"Imported from old bench reports."` (for retired builds: `"Last old bench report before removal."`).
- History is sorted by `at` after merging.

Size of the import: 313 history entries (235 for current builds, 78 for removed/renamed ones) from 88 distinct websiteport commits. The "138 commits" in `README.md` and `research/buildwatch/README.md` is the number of commits the research scanned, not the number that changed a score; it cannot be checked from `builds.json`.

## Renamed and removed builds

`builds.json` `removedBuilds` is keyed by the old build name. Each has `lastSeenCommit`, `lastSeenAt`, `record` (the last full record), `scoreHistory`, `renamedTo` (string or null), sometimes `note`.

| Case | What `seed.rs` does |
|---|---|
| `renamedTo` set (GIMZZY -> "GIMZZY (3.0 update)"; gamingwithhomie and larp -> larpcity) | No build row. Its `scoreHistory` is merged into the build whose **`name`** equals `renamedTo`, so the new build's history starts with the old name's history. |
| `renamedTo` null (DexNom, KLBF Lab, Kelvaroq, VIctory-AMD, VIctory-NVIDIA, VIctory-Neymar, asda-nvidia) | Inserted as a retired build: `id = slug(name)` (e.g. `klbf-lab`), `removed_at = updated_at = lastSeenAt`, `removed_note = "Removed from the old bench reports."`, history + last record as snapshots, benchmark if any, repo row (still tracked). |

Builds are never deleted. Retired builds are hidden from `/api/builds` unless `?removed=true`, are always included in `/api/builds/{id}`, sort after active builds and get no `rank`. `overview.counts.retired` counts them.

## Events and the activity feed

`events` rows come only from the tracker (see [tracker.md](tracker.md) for kinds and ids).

| Column | Meaning |
|---|---|
| `id` | Stable id, e.g. `github.com/o/r:commit:<sha>` |
| `repo_key` | `repos.key` |
| `kind` | `commit`, `release`, `tag`, `fork` |
| `actor` | Login or author name; NULL for tags |
| `title`, `body`, `url` | Display text (body max 600 chars) and link |
| `created_at` | When it happened at the source |
| `seen_at` | When the tracker first stored it |
| `time_is_estimate` | 1 for tags: `created_at` is the first-seen time |
| `baseline` | 1 for tags that existed at the repo's first successful sync. Kept, never shown. |

All feed queries filter `baseline = 0` and join `repos` (for `build_id`) and `builds` (for `build_name`) via `EVENT_SELECT`.

| Consumer | Query |
|---|---|
| `GET /api/activity?build=&kind=&before=&beforeId=&limit=` | `baseline=0`, optional `r.build_id = ?`, `e.kind = ?` (`tag`: every tag once, releases' tags included), cursor on `(created_at, id)` descending; `limit` default 50, clamped 1-200; fetches `limit+1` to set `nextBefore` and `nextBeforeId` from the last returned event. Also returns all repos (with `buildName`, `retired`) and `sync`. |
| `GET /api/overview` `recentActivity` | Newest 8 non-baseline events. Plus `counts.eventsLast7d` and `counts.reposActiveLast7d` (by `created_at` within 7 days). |
| `GET /api/builds/{id}` `events` | Newest 100 non-baseline events for the build's repo. |
| Build summaries `repo.lastEventAt`, `repo.eventsLast7d` | `MAX(created_at)` and 7-day count per repo, non-baseline. |

Activity never affects scores.

## Timestamps

- All stored times are UTC RFC 3339 with seconds (`seed::to_utc`, `tracker::now`). Imported BuildWatch times with offsets like `+02:00` are converted. If a time fails to parse, `to_utc` keeps the original string, which can break string ordering.
- Ordering everywhere is by text comparison of these strings, which works because they share one format.

## Common tasks

- **Record a new state:** call the editor endpoint (see above). Check the build's History tab: a new row with your `editor` and `reason`.
- **Correct a mistaken snapshot:** there is no delete or edit API. Either post a new corrective snapshot (keeps history honest) or fix it by SQL in `snapshots`.
- **Retire a build:** no API. `UPDATE builds SET removed_at=?, removed_note=? WHERE id=?`.
- **Hide noisy old events:** `UPDATE events SET baseline=1 WHERE repo_key=? AND created_at < ?`.

## Gotchas / known inconsistencies

- `derivedScore` for old history rows uses today's newest benchmark, so historical scores are not what the score would have been at the time.
- `scoreDelta` (build summaries) is computed the same way, so it can be non-zero only because inputs in the snapshot changed, never because a benchmark changed.
- Rename inheritance matches `renamedTo` against the project `name`, not `id`. If a target name changes in `builds.json`, the old history silently drops.
- Only tags are ever `baseline`; a new repo's older commits/releases/forks appear in the feed (at their real dates).
- The schema comment on `snapshots.source` lists `benchmark`, which is never written.

## Related

- [README.md](README.md), [tracker.md](tracker.md), [scoring.md](scoring.md), [seed-data.md](seed-data.md)
- [../backend/api.md](../backend/api.md), [../backend/database.md](../backend/database.md)
- [../frontend/routes.md](../frontend/routes.md), [../frontend/components.md](../frontend/components.md)
