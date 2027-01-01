# Front-end routes

Every route in `web/src/routes/`: its URL, what it loads, which components it uses and how it behaves.

> Read this when: you are changing a page, adding a route, or tracing which endpoint feeds a screen.

## Key files

| Path | What it does |
|---|---|
| `web/src/routes/+layout.ts` | Root loader: `/overview` for every page; re-exports `ssr`/`prerender` from `#lib/page-options.js`. |
| `web/src/routes/+layout.svelte` | App frame: CSS, font preload, `Tooltip.Provider`, `AppShell`, `Toaster`, 60 s refresh, preview link rewriting. |
| `web/src/routes/+error.svelte` | Error page (404 and loader errors). |
| `web/src/routes/+page.{ts,svelte}` | `/` overview / landing page; `+page.ts` loads `/api/review` for the under-review card. |
| `web/src/routes/review/+page.{ts,svelte}` | `/review` repos under review. |
| `web/src/routes/builds/+page.svelte` | `/builds` sortable table of every build. |
| `web/src/routes/builds/[id]/+page.{ts,svelte}` | `/builds/:id` build detail with tabs. |
| `web/src/routes/activity/+page.{ts,svelte}` | `/activity` repo activity feed. |
| `web/src/routes/compare/+page.{ts,svelte}` | `/compare?a=&b=` side-by-side comparison. |
| `web/src/routes/estimate/+page.{ts,svelte}` | `/estimate` hardware estimator. |
| `web/src/routes/method/+page.{ts,svelte}` | `/method` "How scoring works". |

## Summary table

| URL | Loader | Endpoints | Main components |
|---|---|---|---|
| (all) | `+layout.ts` | `GET /api/overview` | `AppShell`, `CommandPalette` |
| `/review` | `review/+page.ts` | `/api/review` | `PageHeader`, `ReviewRow`, `EmptyState` |
| `/` | `+page.ts` (`/api/review`, null on failure) | overview; `/api/news`, `/api/discord` from components | `OverallProgress`, `ProgressChart`, `SinceRelease`, `BuildRow`, `DiscordBanner`, `CreatorNews`, `EventRow`, `ScoreBar`, `Confidence` |
| `/builds` | none (layout data) | overview; `/api/builds?removed=true` on demand | `PageHeader`, `Cover`, `Confidence`, ui `Table`, `Tabs`, `Input` |
| `/builds/:id` | `builds/[id]/+page.ts` | `/api/builds/{id}` | `ScoreBreakdown`, `Facts`, `FpsBars`, `LineChart`, `EventRow`, `Badge`, `Dialog` |
| `/activity` | `activity/+page.ts` | `/api/activity?build=&kind=&limit=50`, then `&before=&beforeId=` | `EventRow`, `EmptyState`, ui `Tabs`, `Select` |
| `/compare` | `compare/+page.ts` | `/api/builds/{a}`, `/api/builds/{b}` | `Cover`, `Confidence`, ui `Select`, `Card` |
| `/estimate` | `estimate/+page.ts` | `/api/estimator` | `estimate()` from `estimator.ts`, ui `Select`, `Tabs` |
| `/method` | `method/+page.ts` | `/api/method` | `Facts`, ui `Card` |

All routes are client-rendered (`ssr = false`). All loaders call `api()` from `web/src/lib/api.ts`, which reads `./data/*.json` in the preview build.

## Root layout

`web/src/routes/+layout.ts`
- `load` calls `depends('app:overview')`, then `api<Overview>(fetch, '/overview')`.
- Returns `{ overview, overviewError: null }` or `{ overview: null, overviewError: message }`. It never throws, so pages must handle `data.overview === null`.

`web/src/routes/+layout.svelte`
- Imports `../app.css`; preloads `#lib/ncf-mesh/fonts/mona-sans-vf.woff2?url` via `<link rel="preload">`.
- No theme watcher: `app.html` sets `class="dark"` and `data-f5-accent="pink"`.
- Wraps everything in `Tooltip.Provider delayDuration={300}` and `AppShell overview={data.overview}`; mounts `<Toaster />`.
- Live refresh: `$effect` with `setInterval(() => invalidate('app:overview'), 60_000)`. The comment cites knowledge/18: values swap in place, no animation.
- Preview only (`__PREVIEW__`): a capturing document click listener `previewLinks` turns left-clicks on `<a href="/...">` (no target, no modifier keys) into `location.hash = '#' + href`.

## `+error.svelte`

- Uses `page.status` and `page.error?.message` from `$app/state`.
- Illustrated page (classes `.error-page*` and `.error-screen*` in `web/src/lib/framework5/site.css`): a plain `.f5-widget` shaped like a monitor (rounded shell, inset `f5-widget__body` screen) with the status code on the screen in the page accent, then eyebrow "Error {status}", title "Page not found" (404) or "Could not load this page", one line (`error.notFoundBody` for 404, otherwise `page.error?.message`), then `Button href="/"` "Go to the overview" and a ghost `Button href="/builds"` "See every build", all centred. The drawing is `aria-hidden`; the title is the `h1`.
- Reached when `/builds/[id]` throws, or for unknown paths.

## `/` Overview (`+page.svelte`)

Data: `data.overview` only (`o`). If `o` is null: `EmptyState` "Could not reach the server" with `data.overviewError` and a Reload button (`location.reload()`).

Sections, top to bottom:
1. `DiscordBanner` (compact, first block of the page, `mb-4`).
2. Creator credit: "Created by" + two `CreatorChip small` (handles `tlafinas`, `nathanRdev`, hard-coded).
3. Hero (`mesh-hero`): date, `o.counts.builds`, heading, links to `/builds` and `/method`.
4. "Overall progress" card: `OverallProgress progress={o.progress}` and `SinceRelease` (time since the EXE release).
5. "Track Progress" card: list layout toggle (expanded/compact, stored in `prefs.raceLayout`), `Tabs` with `all` / `nvidia` / `amd` / `lowend` (counts shown on wide screens). Each tab shows the first 8 of its list as `BuildRow build={b} actions={expanded}`. `lowend` is builds with `lowEnd`, sorted by `lowEnd.rank`, with an explanatory note. Footer link "See all N builds" to `/builds` (N follows the active tab).
6. "Leading the race" (`mesh-section`): `top = o.builds[0]`; summary through `Metrics`; three cards: score (`countUp`, `Confidence`, `ScoreBar`), and best verified NVIDIA / AMD from `o.bestVerified` (each `countUp` + `ScoreBar`, linked to the build).
7. `CreatorNews` ("Latest on X").
8. "Why trust these numbers": three cards with counts from `o.counts.highConfidence`, `o.counts.retired`, `o.sync.trackedRepos`.
9. "Recent activity": `o.recentActivity` as `EventRow`s, or `EmptyState` (message depends on `o.sync.lastRun`); link to `/activity`.
10. Closing CTA to `/method`.

Behaviour: `use:reveal` on the wrapper; nearly every section has `data-reveal`. Tab state `tab` is local (`$state('all')`), not in the URL.

## `/builds` Every build (`builds/+page.svelte`)

Data: `data.overview.builds`; no `+page.ts`.

- Controls: vendor `Tabs` (`all` / `nvidia` / `amd`), `Input` text filter on `name author`, button "Show retired builds (N)".
- `toggleRetired()` fetches `api(fetch, '/builds?removed=true')` once and keeps builds with `removedAt`, appended to the list.
- Sort keys (`SortKey`): `score`, `reported` (old score), `fps` (`benchmark.avgFps ?? metrics.fps`), `stability`, `graphics`, `activity` (`repo.lastEventAt`), `name`. Numeric sorts are descending, missing values as -1; `name` ascending. Clicking a column header sets the sort; there is no ascending/descending toggle. Columns drop out as the screen narrows: stability, graphics and last change show from `xl`, FPS from `lg`, old score from `phone`; phones show rank, name and score in a fixed-layout table.
- Table (`ui/table`): rank, `Cover` + name + meta (Whiplash, `CHAOS_BUILD`, also gets a fake "Source" button under its name that starts chaos mode), score + `Confidence`, then (from `phone:` up) v1, FPS (the Series S `consoleFps` tag, an RTX 4070 average, with "≈"), stability, graphics, last change.
- Whole row is clickable via `navigate('/builds/' + id)`; the name link stops propagation.
- All filter/sort state is local, not in the URL.

## `/builds/:id` Build detail (`builds/[id]/+page.{ts,svelte}`)

Loader: `api<BuildDetail>(fetch, '/builds/' + encodeURIComponent(params.id))`. On failure it calls `error(status || 500, message)` (uses `ApiError.status`), so a missing build shows `+error.svelte` as 404.

Header: `PageHeader` (eyebrow `Builds / {author}`), summary via `Metrics` or the retired note; actions: source link (`repo.webUrl ?? repoUrl`; labelled "Source code" for a source archive such as a `.zip`, `gofile.io` or `fluxerusercontent.com` link, else "Open on {host}" / "Open source on {host}") and "Compare with another build" (`/compare?a={id}`). Whiplash (`CHAOS_BUILD`) has no source, so it gets a fake "Source code" button that switches on chaos mode (`startChaos()`, see `ChaosLayer.svelte` in components.md) until the next page load. A `renderRes` build gets a `PenaltyTag` under the summary (`renderNote` in `format.ts`; `BuildRow` shows the same note in lists): red with a warning icon below the console's 720p ("540p"), green with an up arrow above it ("1080p"). Badges: vendor, OS, status, verified (`tag-1`) / estimated (`tag-2`), Benchmarked, Low-end #N.

Tabs (`view`, local state, default `overview`):

| Tab | Content |
|---|---|
| Overview | Score card (`countUp` on the number, `Confidence`, old score, rank, `ScoreBreakdown`), "About this build" (`details || summary` via `Metrics`), pros/cons lists, "At a glance" with two `Facts` cards (numbers; source host and tracking). |
| Benchmark | Uses `bench = b.benchmarks[0]`. Header card (rig line, reference-rig note, sample size), `FpsBars` (target `bench.targetFps ?? 30`), frame-time `Facts`, optional "Memory over the run" `LineChart` (VRAM and game RAM from `bench.detail.memoryTimeline`, else VRAM alone from `bench.detail.vramGrowth`), test settings `Facts`, notes, then a ray tracing card (`bench.detail.rayTracing`: on/off FPS, cost, median and p99 frame, peak VRAM) and a memory use card (`bench.detail.memory`: VRAM peak/avg/budget, working set peak/avg, private, commit, lowest free RAM); each says "not measured" when its key is missing. `EmptyState` if no benchmark. |
| History | Stepped `LineChart` of `derivedScore` vs `reportedScore` (dashed) over `history[].recordedAt` (only if more than one record), then a table of every snapshot, newest first. Source column maps `buildwatch-import` / `editor` / `benchmark` to labels ("Old bench reports", "Editor", "Benchmark") plus the editor name; `sourceRef` is not shown. The row title is the reason through `oldReportsText`. |
| Activity | `EmptyState` when `repoDetail` is null or `untracked`. Otherwise stat cards (stars, forks, changes this week, last push), an `unavailableStatus` warning (404 / other), `EventRow showBuild={false}` list, last-check line. |
| Images | Thumbnail grid; clicking opens a `Dialog` (`size="wide"`) with Previous/Next buttons over `b.images`. |

Facts conventions: in `Facts`, `null` prints "Not measured" and `undefined` hides the row, which is why some items use `?? undefined`.

## `/activity` Activity (`activity/+page.{ts,svelte}`)

Loader: copies `build` and `kind` from the URL query, sets `limit=50`, calls `api<ActivityPage>(fetch, '/activity?' + params)`. Returns `{ page, error }`.

- Filters live in the URL: kind `Tabs` (`all`, `commit`, `release`, `tag`, `fork`) and a build `Select` (only builds whose `repo.kind` is not `untracked`). `setFilter()` edits `page.url` and calls `navigate(path, { reset: false })`, which re-runs the loader.
- Paging: `next` starts from `data.page.nextBefore` and `nextBeforeId`; "Load older activity" passes both as `before` and `beforeId` to `/activity` (`limit=50`) and appends to `extra`. An `$effect` resets `extra` and `next` whenever `data.page` changes. The button shows the `.spin` spinner while loading.
- "What we follow": one outer widget holding a `race-item` tile per `data.page.repos` entry linking to `/builds/{buildId}`, showing kind (GitHub / Gitea / Not trackable) and last read / error / untracked reason. Interval text uses `sync.intervalSeconds`.

## `/compare` Compare (`compare/+page.{ts,svelte}`)

Loader: `const { overview } = await parent()`. `a` = `?a` or the first build; `b` = `?b` or the first build that is not `a`. Fetches both with `api<BuildDetail>` in parallel; each failure becomes `null` (no error shown). Returns `{ a, b, left, right }`.

- Two `Select`s pick builds; `pick(side, id)` writes `?a`/`?b` (filling in the other side if missing) and calls `navigate`. A swap button exchanges them.
- Warning paragraph when both benchmarks have a GPU and the GPU names differ after stripping a trailing `\d+GB...` (`sameRig === false`).
- Header cards per side (link to the build), then grouped rows: Score (total, five parts, v1), Frame rate (avg, median, 1% low, highest from `benchmarks[0]`), Frame times (median ms, p99 ms, % frames over 50 ms, frames logged). `better(row, side)` bolds the better value; `lowerIsBetter` rows invert.
- Last card: each part's basis and note for both sides.

## `/estimate` Estimate (`estimate/+page.{ts,svelte}`)

Loader: `api<Model>(fetch, '/estimator')` → `{ model, error }`.

- Only builds with `model.buildBaselines[id]` are selectable. Defaults: first such build, GPU `rtx5050m`, CPU `7600x` (or the middle of the list), RAM `32`, Series S, ray tracing `off`.
- Inputs: build, GPU, CPU (grouped by `cpu.group`) `Select`s; RAM `Tabs` 8/16/32/64; RT `Tabs` off/on. VRAM is always the GPU's `defaultVram` (changing GPU resets `vram` to null; there is no control to set it).
- Calls `estimate(m, buildId, gpu, cpu, Number(ram), vramGb, rt === 'on')` reactively (`$derived`).
- Result card: measured FPS (when `measuredFairFps` has this build, console profile and GPU, RT off) with the formula's range for contrast, or the projected `low–high` range and 1% low. A bar shows the value against 30 FPS. Second card lists `factors` (label, `×value`, why).
- Formula: see [data-and-state.md](data-and-state.md#estimatorts) and [../tracking/estimator.md](../tracking/estimator.md).

## `/method` How scoring works (`method/+page.{ts,svelte}`)

Loader: `api<Method>(fetch, '/method')` → `{ method, error }`.

- Sections rendered with a local `sectionHead` snippet: five weight cards (`m.weights`), "Putting it together" (`m.minimumCoverage`), basis labels via `Facts`, confidence cards (`m.confidence.high/medium/low`), pacing threshold (`m.minFramesForPacing`, `m.referenceGpu`), "Where we disagree with v1" (top 5 by `|score - reportedScore|` from `data.overview.builds`), data sources ("imported from old bench reports"; `m.importedFrom` is no longer shown), test rigs (`m.testRigs`), "What we dropped", closing CTA.
- Scoring logic itself: [../tracking/scoring.md](../tracking/scoring.md).

## How to change things

- **Add a route:** see "How to add a page" in [README.md](README.md). Add to `nav` in `components/app/nav.ts` if it belongs in the menu.
- **Change what a page loads:** edit its `+page.ts`; add/adjust the type in `web/src/lib/api.ts`; if it is a new endpoint, add it to `web/scripts/build-preview.sh` too.
- **Put state in the URL:** follow `/activity` (`page.url` + `navigate(path, { reset: false })` + read `url.searchParams` in the loader). Do not use `goto` directly.
- **Change refresh frequency:** the 60 s interval in `+layout.svelte`. Only the overview is refreshed; page loaders are not re-run by it.
- Check with `pnpm check` and by clicking through in `pnpm dev`.

## Gotchas / known inconsistencies

- Home and `/builds` have no loader; if `/overview` fails, `/builds` shows an empty table rather than an error.
- `/activity` "What we follow" links to `/builds/{r.buildId}` even when `buildId` is null (gives `/builds/null`).
- `/activity` `more()` and `/builds` `toggleRetired()` have no `catch`; an API failure becomes an unhandled rejection with no message to the user (the activity button does reset `loading`).
- `/compare` silently shows "Pick a build." if a build id fails to load.
- `/estimate` says "Video memory: N GB, the usual amount for this card" and the `vram` state exists, but there is no input to change it.
- The 60 s `invalidate('app:overview')` re-renders overview figures, but numbers animated with `countUp` may not update (see [motion.md](motion.md)).
- Tab selections (home list tab, build detail tab, `/builds` sort/filter) are not in the URL, so they reset on reload and cannot be linked.

## Related

- [README.md](README.md), [components.md](components.md), [data-and-state.md](data-and-state.md), [motion.md](motion.md)
- [../backend/api.md](../backend/api.md)
- [../tracking/scoring.md](../tracking/scoring.md), [../tracking/estimator.md](../tracking/estimator.md), [../tracking/history-and-events.md](../tracking/history-and-events.md), [../tracking/x-feed.md](../tracking/x-feed.md), [../tracking/discord-banner.md](../tracking/discord-banner.md)
- [../design/ui-patterns.md](../design/ui-patterns.md)
- [../ops/preview-build.md](../ops/preview-build.md)
