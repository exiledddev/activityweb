# Known issues

Bugs, doc/code mismatches and design-rule violations found while these docs were written (December 2026). None of them are fixed yet. Verify against current code before acting; delete an entry when you fix it.

> Read this when: something behaves oddly, before trusting the root README or `.env.example`, or when looking for cleanup work.

## Key files

| Path | Why it shows up here |
|---|---|
| `README.md`, `server/.env.example` | Out of date in several places. |
| `server/src/seed.rs`, `tracker.rs`, `api.rs`, `news.rs` | Data and tracker bugs. |
| `web/src/lib/format.ts` (`progressColor`) | Red/green colouring against design rules. |
| `server/src/og.rs` | Link-preview shell: status codes and title coupling. |

## Data and scoring

- **Editor FPS ignored for benchmarked builds.** The newest benchmark's average FPS wins, and no API adds benchmarks, so the README's curl example (darner, fps 19.2) does not change the score.
- **Historical scores use today's benchmark.** `derivedScore` for past snapshots and `scoreDelta` use the newest benchmark, not the one that existed then.
- **Missing GPU disagreement.** A benchmark with no GPU is comparable in `score.rs` but `referenceRig=false` in `api.rs`.
- **Method constants duplicated.** Confidence texts and `minimumCoverage: 0.5` in `api.rs` `method()` are separate literals from `score.rs`.
- **"138 commits" claim.** The imported history has 313 entries from 88 distinct commits; 138 can't be checked from the data.
- Schema comments are stale: `benchmarks.source` is seeded as `buildwatch`; `snapshots.source='benchmark'` is never written.
- `add_snapshot` doesn't range-check `fps`/`reportedScore` or reject an empty `editor`.
- No endpoint can retire a build after the seed.

## Tracker and pollers

- **Anonymous tracking can't finish a run.** About 20 repos x 5 requests = ~100 per run versus GitHub's 60/hour anonymous limit; repos late in key order are never checked. `.env.example` makes it worse with `POLL_SECONDS=300` and an empty token.
- **ETag saved before events are inserted.** A failure mid-repo drops fetched events and the next run gets 304 and skips them.
- **OceanDrive** (`oceanport.site/SpaYco/OceanDrive`) falls into the Gitea catch-all and probably errors every run.
- Gitea tags are not fetched, though `/method` says they are.
- On a repo's first sync only tags are marked baseline; old commits, releases and forks reach the feed.
- `repos.key` isn't updated after a GitHub rename; `INSERT OR IGNORE` means a second build on the same repo gets no repo row.
- `POST /api/editor/sync` has no lock and can overlap a scheduled run.
- `sync_state` decodes `SUM(...)` as `i64`; with no linked repos SQLite returns NULL and the call 500s.
- `/api/activity` pages with `created_at < before`, skipping events that share the boundary timestamp.
- X feed: one failing handle aborts the rest of the refresh; a failed user lookup caches an empty id until restart.
- `repo_stats.size_kb` and `default_branch` are written but never read.

## Server and config

- Nothing loads `.env` (no dotenv), though `.env.example` says "Copy to .env".
- `.env.example` omits `X_BEARER_TOKEN`, `X_HANDLES`, `X_POLL_SECONDS`, `DISCORD_INVITE`. README omits `RUST_LOG`, `/api/health`, `/api/news`, `/api/discord`.
- `TRACKER=off` also stops the X and Discord loops (README says only the tracker).
- README says backups are "copying one file"; unsafe under WAL while running. Use `sqlite3 .backup` or `VACUUM INTO` ([ops/deploy.md](ops/deploy.md)).
- Unknown `/api/...` paths (and unknown pages and build ids) return the `og::shell` HTML with 200 and "Page not found" preview tags instead of a 404.
- Only the HTML shell sets `Cache-Control` (`no-cache`); tower-http `cors` and `set-header` features are enabled but unused.
- `og::render` swaps the tab title only if `app.html` still has the literal `<title>actiVIty</title>`; `og::shell` re-reads `index.html` from disk on every page request.
- `/api/news` now reads `news_pins` from SQLite and can 500; pins accept any handle (no check against `X_HANDLES`) and are ordered by post id, not pin time.

## Front end

- `countUp` (GSAP) sets `node.textContent` and has no `update`, so animated numbers likely go stale after the 60 s overview refresh or build-to-build navigation (not verified in a browser).
- `/activity` "What we follow" cards link to `/builds/null` when `buildId` is null.
- `/activity` `more()` and `/builds` `toggleRetired()` have no `catch`; `/compare` and `/builds` fail silently.
- `/estimate` has `vram` state but no input to change it.
- `BuildDetail.repoDetail` in `api.ts` is typed with fields the server doesn't send; `BuildDetail.repoStats` is fetched but never rendered.
- Values duplicated from server config: X handles in `CreatorNews` and the home credits, the Discord invite in `DiscordBanner`.
- `package.json` maps `#lib` to a missing `src/lib/index.js`; `components.json` names a missing `#lib/hooks`.
- `navigate(..., { reset: false })` passes a non-existent `goto` option.
- `app.html` theme-color metas follow `prefers-color-scheme`, not the manual toggle.
- Preview build: `/builds` without `?removed` has no snapshot; the script uses `npx`, fixed port 8090 and gives up silently.

## Design-rule violations

- `progressColor()` in `format.ts` returns red-to-green `oklch()`; used by `ScoreBreakdown`, `OverallProgress` (against R-002, R-010). `ScoreBar` uses five fixed red-to-green segment shades (`--score-1..5` in `app.css`) instead.
- Home-made gradients in `app.css` (`.wordmark-vi`, `.mesh-section` with off-scale 20px radius, `.race-item`) and `LogoMark.svelte` (R-030, R-077).
- `DiscordBanner` uses hex `#5865F2`, its own gradient and `rounded-[16px]`.
- `CreatorNews` skeleton uses looping `animate-pulse`; `reveal` stagger runs past the 600 ms cap on long lists.
- `SinceRelease` zero-pads numbers (R-085) and uses off-scale text sizes.
- Home hero heading uses Title Case (R-052).
- `/builds/[id]` uses `tag-1`/`tag-2` for verified/estimated status (R-023).
- Some Lucide icons lack `strokeWidth={1.8}`; `OverallProgress` uses `bg-white/80`.

## Naming and brand

- README still says "rebuild of BuildWatch VI" and has a "What is different from BuildWatch" section; the rename commit left an odd phrase ("Hand-ranked by actiVIty on an RTX 5050").
- README licence line omits Unbounded.
- Favicon hard-codes dark-theme mesh colours.
- The home link-preview title from `og.rs` and `app.html` is Title Case ("Track Progress of Translation Layers"), against R-052. Route titles in `og::route_meta` duplicate each page's `<svelte:head>` title and can drift.
- No script exports the OG cards; `brand/og/*.png` masters and `web/static/og/*.jpg` are kept in step by hand.

## Related

- [README.md](README.md)
- [tracking/scoring.md](tracking/scoring.md), [tracking/tracker.md](tracking/tracker.md)
- [backend/config.md](backend/config.md), [backend/api.md](backend/api.md)
- [frontend/routes.md](frontend/routes.md)
- [design/ui-patterns.md](design/ui-patterns.md)
- [ops/brand-assets.md](ops/brand-assets.md)
