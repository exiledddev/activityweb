# Front-end data and state

The client-side data layer: the API helper and types, the hardware estimator, formatters, navigation helpers, visitor preferences, theme, and the command palette's data.

> Read this when: you are calling the API, adding a type, formatting a number or date, navigating from code, or touching theme/preferences.

## Key files

| Path | What it does |
|---|---|
| `web/src/lib/api.ts` | TypeScript types mirroring `server/src/api.rs` responses; `ApiError`; `api<T>()` fetch helper with preview-snapshot fallback. |
| `web/src/lib/estimator.ts` | `estimate()`: hardware projection computed in the browser from `/api/estimator`'s model. |
| `web/src/lib/format.ts` | Number, FPS, %, relative time, date, label helpers; build icons and links; metric highlighting; progress colour. |
| `web/src/lib/nav.ts` | `navigate()`: `goto()` normally, `location.hash` in the preview build. |
| `web/src/lib/components/app/nav.ts` | Menu data: `home`, `nav`, `allPages`, `isActive()`. |
| `web/src/lib/prefs.svelte.ts` | `prefs.raceLayout` (home list layout) persisted in `localStorage`. |
| `web/src/lib/accent.svelte.ts` | `accent.value` / `accent.set()`: the accent colour, `ACCENTS`, persisted in `localStorage['activity:accent']` and applied as `data-f5-accent` on `<html>`. The inline script in `app.html` applies it before first paint and must list the same names. |
| `web/src/lib/utils.ts` | `cn()` and shadcn helper types. |
| `web/src/lib/ncf-mesh/mesh.ts` | `coverFor`/`coverClass`, `MOTION` constants, `reducedMotion()` (design kit). |
| `web/src/lib/components/app/CommandPalette.svelte` | Palette items (builds, pages, appearance). |

## api.ts

### `api<T>(fetcher, path)`

```ts
export async function api<T>(fetcher: typeof fetch, path: string): Promise<T>
```

- `path` is the API path without `/api`, e.g. `'/overview'`, `'/builds/darner'`, `'/activity?kind=commit&limit=50'`.
- Normal build: fetches `/api${path}` with the given `fetcher` (pass the loader's `fetch` in `load`; components pass the global `fetch`).
- Network failure → `ApiError(0, "Can't reach the actiVIty server. Check your connection and reload.")`.
- Non-2xx → `ApiError(res.status, body.error ?? "The server answered {status}.")` (reads the server's `{ "error": "..." }` JSON if present).
- Returns `res.json()` cast to `T`. There is no runtime validation; the types are trusted.

`ApiError extends Error` with `public status: number`. `/builds/[id]` uses `status` to pass a 404 through to `+error.svelte`.

### Preview build (`__PREVIEW__ === true`)

- `previewFile(path)` maps paths to snapshot files under `./data/`: `/builds?removed...` → `builds-all.json`, `/builds/{id}` → `builds/{id}.json`, otherwise `{path}.json` (`overview.json`, `method.json`, `estimator.json`, `news.json`, `discord.json`).
- `/activity...` goes through `previewActivity()`: loads `./data/activity.json` (a 200-event snapshot) and applies `build`, `kind`, the `(before, beforeId)` cursor, and `limit` (default 50) client-side, computing both next cursor fields like the server.
- The snapshot is produced by `web/scripts/build-preview.sh`; see [../ops/preview-build.md](../ops/preview-build.md).

### Endpoints used by the front end

| Endpoint | Type | Called from |
|---|---|---|
| `GET /api/overview` | `Overview` | `routes/+layout.ts` |
| `GET /api/builds?removed=true` | `{ builds: BuildSummary[] }` | `/builds` `toggleRetired()` |
| `GET /api/builds/{id}` | `BuildDetail` | `builds/[id]/+page.ts`, `compare/+page.ts` |
| `GET /api/activity?build=&kind=&before=&limit=` | `ActivityPage` | `activity/+page.ts`, `/activity` `more()` |
| `GET /api/method` | `Method` | `method/+page.ts` |
| `GET /api/estimator` | `Model` (from `estimator.ts`) | `estimate/+page.ts` |
| `GET /api/news` | local `NewsFeed` interface | `CreatorNews.svelte` |
| `GET /api/discord` | local `DiscordInfo` interface | `DiscordBanner.svelte` |

Not used by the front end: `/api/health` (used by the preview script), `GET /api/builds` without `removed`, and the editor `POST` endpoints. Full API reference: [../backend/api.md](../backend/api.md).

### Types

| Type | Shape (summary) |
|---|---|
| `Basis` | `'measured' \| 'rated' \| 'reported'` |
| `Confidence` | `'high' \| 'medium' \| 'low'` |
| `ScorePart` | `key` (`performance`/`pacing`/`stability`/`graphics`/`story`), `label`, `weight`, `value \| null`, `basis \| null`, `note` |
| `Score` | `value \| null`, `coverage` (0–1), `confidence`, `parts: ScorePart[]` |
| `RepoSummary` | `key`, `kind` (`github`/`gitea`/`gitlab`/`untracked`), `host`, `webUrl`, `untrackedReason`, `unavailableStatus`, `lastCheckedAt`, `lastEventAt`, `eventsLast7d`, `stars`, `forks`, `pushedAt` |
| `Metrics` | `fps`, `stability`, `graphics`, `story` (all `number \| null`) |
| `BuildSummary` | `id`, `rank?`, `name`, `author`, `avatarUrl`, `vendors: ('nvidia'\|'amd')[]`, `os`, `summary`, `status`, `verified`, `reportedScore` (v1 hand score), `metrics`, `score`, `scoreDelta`, `benchmark { gpu, avgFps, totalFrames, referenceRig }`, `lowEnd { rank, score }`, `renderRes` (`"540p"` or null), `consoleFps` (`ConsoleFps[]` or null: `console`, `fps`, `ours`, `note?`), `repo`, `repoUrl`, `releasesUrl`, `repoHost`, `imageCount`, `updatedAt`, `createdAt`, `removedAt`, `removedNote` |
| `ActivityEvent` | `id`, `repoKey`, `kind` (`commit`/`release`/`tag`/`fork`), `actor`, `title`, `body`, `url`, `createdAt`, `seenAt`, `timeIsEstimate`, `buildId`, `buildName` |
| `SyncState` | `enabled`, `intervalSeconds`, `lastRun { startedAt, finishedAt, reposChecked, eventsAdded, errors[] } \| null`, `trackedRepos`, `untrackedRepos`, `seededFrom` |
| `Overview` | `scoresUpdatedAt` (the race's "Updated" line), `counts { builds, verified, estimated, benchmarked, highConfidence, retired, eventsLast7d, reposActiveLast7d }`, `bestVerified: Record<'nvidia'\|'amd', { id, name, score } \| null>`, `progress: Progress` (`days: ProgressDay[]`, `rescores`), `builds: BuildSummary[]` (ranked), `recentActivity`, `sync` |
| `Snapshot` | One history row: `id`, `recordedAt`, `source`, `sourceRef`, `editor`, `reason`, `reportedScore`, `status`, `verified`, `fps`, `stability`, `graphics`, `story`, `derivedScore` |
| `Benchmark` | Rig (`gpu`, `cpu`, `ram`, `resolution`, `upscaling`, `frameGen`, `rayTracing`, `consoleProfile`), FPS (`targetFps`, `avgFps`, `medianFps`, `low1Fps`, `low01Fps`, `minFps`, `maxFps`), frame times (`totalFrames`, `medianMs`, `p90Ms`, `p95Ms`, `p99Ms`, `over50Ms`, `over100Ms`, `longestMs`), `duration`, `note`, `sample` (`full`/`small`/`none`), `referenceRig`, free-form `detail` (`specs`, `vramGrowth`, `memory`, `memoryTables`, `memoryTimeline`, `performance`, `frameTimeSubtitle`, `rayTracing`) |
| `RepoStat` | `observedAt`, `stars`, `forks`, `openIssues`, `watchers`, `pushedAt` |
| `BuildDetail` | `BuildSummary` + `details`, `pros[]`, `cons[]`, `history: Snapshot[]` (oldest first; the page reverses it for the table), `benchmarks[]` (the UI uses `[0]`), `images[]`, `repoDetail` (repo + `owner`, `name`, `lastOkAt`, `lastError`), `repoStats[]`, `events[]` |
| `ActivityPage` | `events[]`, `nextBefore`, `nextBeforeId`, `repos[]` (`key`, `buildId`, `buildName?`, `retired?`, `kind`, `host`, `webUrl`, `untrackedReason`, `lastOkAt`, `lastError`), `sync` |
| `Method` | `weights[] { key, label, weight, how }`, `targetFps`, `minFramesForPacing`, `referenceGpu`, `confidence: Record<Confidence, string>`, `minimumCoverage`, `testRigs { primary, lowEnd }`, `importedFrom { repo, commit, liveSite }`, `sync` |

`BuildDetail.repoStats` is typed and returned but not rendered anywhere. What the fields mean (scores, history, events): [../tracking/scoring.md](../tracking/scoring.md), [../tracking/history-and-events.md](../tracking/history-and-events.md).

## estimator.ts

Client-side only: `/estimate` fetches the model once from `/api/estimator`, and every input change re-runs `estimate()` in the browser. No server call per estimate.

Types: `Gpu { id, name, vendor: 'nvidia'|'amd'|'intel', perf, defaultVram }`, `Cpu { id, name, group, perf }`, `Baseline { avg, low, peak, gpuPerf, cpuPerf, cpuW, gpuW, vramNeed, ramNeed, amdPenalty, nvPenalty, baseStab }`, `Model { gpus, cpus, buildBaselines: Record<buildId, Baseline>, measuredFairFps: Record<buildId, {'series-s'?, 'series-x'?: Record<gpuId, number>}>, consoleProfile } (Baseline also has basis: 'ours'|'tester'|'old')`, `Factor { label, value, why }`, `Estimate { kind: 'measured'|'projected', avg, low, high, onePercent, factors, measuredFps, vramShortGb }`.

```ts
estimate(m: Model, buildId, gpu: Gpu, cpu: Cpu, ramGb: number, vramGb: number, rt: boolean): Estimate | null
```

Summary of the formula (full description and the model's origin: [../tracking/estimator.md](../tracking/estimator.md)):
- Returns `null` if the build has no baseline.
- `avg = base.avg × gpuF × entry-level penalty × cpuF × ramF × vramF × vendorF × rtF`, where `gpuF = (gpu.perf / base.gpuPerf) ^ base.gpuW`; extra penalty for `gpu.perf < 0.66`; CPU, RAM and VRAM shortfall factors with floors; `amdPenalty`/`nvPenalty` from the baseline; ray tracing ×0.66 (AMD) / ×0.74 (NVIDIA).
- Soft cap: above 26 FPS, `avg = 26 + 9 × (1 − e^(−(avg−26)/9))`; then clamped to 1–35.
- Range is `avg × 0.75` to `avg × 1.25`; `onePercent` from the baseline's low/avg ratio. All rounded to 0.1.
- `kind = 'measured'` when RT is off and `measuredFairFps[buildId][profile][gpu.id]` exists (either console profile); the page then shows that number instead of the range.
- Factors equal to 1 are not listed (except GPU and CPU, which are always listed).

## format.ts

| Function | Returns |
|---|---|
| `num(n, digits = 0)` | `–` for null/undefined/NaN; `toFixed(digits)` if `digits`, else an integer grouped for the active language. |
| `fps(n)` | `'Not measured'` or `'19.2 FPS'` (integers without decimals). |
| `pct(n)` | `'Not measured'` or rounded `'82%'`. |
| `ago(iso, now = Date.now())` | `'never'` for null; `Intl.RelativeTimeFormat` (`'3 hours ago'`, `'yesterday'`); `'just now'` under a minute. |
| `date(iso, withTime = false)` | `–` for null; `'7 Dec 2026'` in English (plus `HH:MM` if `withTime`), the active language's style otherwise. |
| `vendorLabel(v[])` | `'NVIDIA + AMD'`. |
| `osLabel(os)` | `'Windows'`, `'Linux'`, else as given. |
| `confidenceLabel(c)` | `'High confidence'` / `'Medium confidence'` / `'Low confidence'` (anything else is Low). |
| `basisLabel(b)` | `'Measured'`, `'Tester rating'`, `'Reported'`, `'Not measured'`. |
| `initials(name)` | First alphanumeric character, upper-cased, or `'?'`. |
| `buildIcons(b)` | Candidate icon URLs: `avatarUrl` if it is `http(s):`, `./` or `/`, then `https://avatars.githubusercontent.com/{owner}?s=96` for GitHub repo URLs. Consumed by `Cover`. |
| `buildLinks(b)` → `BuildLink[]` | GitHub/Gitea/GitLab repos: Download (`releasesUrl` or `{webUrl}/releases`, GitLab `/-/releases`) + GitHub/Source. Other `repoUrl`: Discord / Fluxer community link for `discord.gg`, `discord.com`, `fluxer.gg`, else Download. `kind` is `'download' \| 'source' \| 'community'`. |
| `metricParts(text)` | Splits prose into `{ text, metric }` parts using the `METRIC` regex (ranks, FPS, ms, %, frame counts, resolutions, RTX/RX/Ryzen names, GB, version numbers). Used by `Metrics.svelte`. |
| `progressColor(value)` | `oklch(0.72 0.17 hue)` with hue 25 → 145 as value goes 0 → 100 (red → green). Used by `ScoreBreakdown` (`ScoreBar` uses the fixed `--score-1..5` segment shades instead). |

Convention: a missing value is never shown as 0. Use these helpers rather than formatting inline. Words come from `t()` and Intl formatters from `i18n.intl`, so every helper follows the chosen language (see [i18n.md](i18n.md)); the examples above are the English output.

## Navigation: nav.ts and components/app/nav.ts

`web/src/lib/nav.ts`
```ts
navigate(path: string, opts: { reset?: boolean } = {}): Promise<void>
```
Preview build: sets `location.hash = '#' + path`. Otherwise `goto(path, opts)`. Note `{ reset: false }` is passed by `/activity` and `/compare`; `goto` has no `reset` option in its documented API (unverified what it does in Kit 3).

`web/src/lib/components/app/nav.ts`
- `home = { href: '/', key: 'nav.overview', icon: HomeIcon }`. `key` is an i18n key; render it with `t(n.key)`.
- `nav`: Builds (`/builds`), Activity (`/activity`), Compare (`/compare`), Estimate (`/estimate`), Method (`/method`), each with a Lucide icon. Used by the top bar and mobile menu in `AppShell`.
- `allPages = [home, ...nav]` with Method relabelled "How scoring works". Used by the command palette.
- `isActive(path, href)`: `/` matches only `/`; others match exact or prefix `href + '/'`.

In the preview build, plain `<a href="/x">` clicks are rewritten to `#/x` by `previewLinks` in `routes/+layout.svelte`.

## prefs.svelte.ts

- Exports `prefs` (a singleton `Prefs` class instance) and `type RaceLayout = 'expanded' | 'compact'`.
- One preference: `prefs.raceLayout`, backed by a private `$state`, read from and written to `localStorage['activity:race-layout']` (default `'expanded'`; storage errors are swallowed, so it lasts for the visit only).
- Used by `/` to switch `BuildRow` between expanded (with download/source buttons) and compact.
- The file uses the `.svelte.ts` extension so runes work outside a component.

To add a preference: add a `#field = $state(...)`, a getter/setter pair that writes `localStorage` with a new `activity:<name>` key, and load it in the constructor behind `typeof window !== 'undefined'`.

## Theme (light / dark)

- Theme is **not** in `prefs`. It is handled by `mode-watcher`: `<ModeWatcher defaultMode="system" lightClassNames={['light']} darkClassNames={['dark']} />` in `routes/+layout.svelte` puts `.light` or `.dark` on `<html>`, and the NCF tokens switch on those classes.
- Persistence is mode-watcher's own `localStorage` handling (library default key, not configured in this repo).
- Controls: the sun/moon button in `AppShell` toggles `setMode(mode.current === 'dark' ? 'light' : 'dark')`; the command palette offers light, dark and "Follow the system" (`setMode('system')`).
- Readers of `mode.current`: `AppShell` (icon/label), `sonner.svelte` (toast theme), `CreatorNews` (X embed theme).
- Token values per theme: [../design/tokens-and-theming.md](../design/tokens-and-theming.md).

## utils.ts

- `cn(...inputs: ClassValue[])` = `twMerge(clsx(inputs))`; used by every ui primitive to merge a `class` prop over defaults.
- Types used by shadcn components: `WithElementRef<T, U>` (adds `ref?: U | null`), `WithoutChildren<T>`, `WithoutChild<T>`, `WithoutChildrenOrChild<T>`.

## Command palette data

`CommandPalette.svelte` gets `builds={overview?.builds ?? []}` from `AppShell` (so it reflects the 60 s overview refresh). Items:

| Group | Items | Search value | Action |
|---|---|---|---|
| Builds | every ranked build (no retired builds) with `Cover` and score | `"{name} {author}"` | `navigate('/builds/{id}')` |
| Pages | `allPages` | `t('palette.open')` ("Open {name}") | `navigate(href)` |
| Appearance | Switch to light / Switch to dark / Follow the system | as labelled | `setMode('light' \| 'dark' \| 'system')` |
| Language | each `available` locale (only when there is more than one) | `"Language {name} {code}"` | `i18n.set(code)` |

Opened by Cmd/Ctrl+K (global `svelte:window onkeydown`, toggles) or the search button in the top bar. Filtering and keyboard movement come from bits-ui `Command`.

## Other client state

- Layout data `overview` refreshed by `invalidate('app:overview')` every 60 s (`routes/+layout.svelte`).
- `AppShell` keeps `now` updated every 30 s for the footer "Synced N minutes ago" text.
- Everything else is per-page `$state` (tabs, filters, sort), not persisted and not in the URL, except `/activity` (`?kind`, `?build`) and `/compare` (`?a`, `?b`), which use the URL.
- No stores, no context API, no global state library.

## How to change things

- **Add or change an API type:** edit `web/src/lib/api.ts` to match `server/src/api.rs`; run `pnpm check` to find every consumer that breaks.
- **New endpoint:** add the type, call `api<T>(fetch, '/x')`; for the preview build add a `get` line in `web/scripts/build-preview.sh` and, if the path is not `/{name}`, a case in `previewFile()`.
- **New formatter:** add to `format.ts`, return `'Not measured'` or `'–'` for null.
- **Navigate from code:** `navigate()` from `#lib/nav.js`.

## Gotchas / known inconsistencies

- `api()` has no request timeout and no runtime validation.
- `CreatorNews` and `DiscordBanner` define their response interfaces locally instead of in `api.ts`.
- `BuildDetail.repoStats` is fetched but unused.
- In preview, `previewFile('/builds')` (without `removed`) would map to `builds.json`, which the preview script does not write; nothing currently requests it.
- `navigate(..., { reset: false })`: `reset` is not a documented `goto` option.

## Related

- [README.md](README.md), [routes.md](routes.md), [components.md](components.md), [motion.md](motion.md)
- [../backend/api.md](../backend/api.md)
- [../tracking/estimator.md](../tracking/estimator.md), [../tracking/scoring.md](../tracking/scoring.md), [../tracking/history-and-events.md](../tracking/history-and-events.md)
- [../design/tokens-and-theming.md](../design/tokens-and-theming.md)
- [../ops/preview-build.md](../ops/preview-build.md)
