# Front-end components

Every app component in `web/src/lib/components/app/` (props, purpose, where used) and the shadcn-svelte primitives in `web/src/lib/components/ui/`.

> Read this when: you need to reuse, change or add a component, or want to know what a ui primitive supports before using it.

## Key files

| Path | What it does |
|---|---|
| `web/src/lib/components/app/*.svelte` | App components (below). |
| `web/src/lib/components/app/nav.ts` | Menu data (`home`, `nav`, `allPages`, `isActive`). See [data-and-state.md](data-and-state.md). |
| `web/src/lib/components/app/motion.ts` | `reveal` and `countUp` actions. See [motion.md](motion.md). |
| `web/src/lib/components/app/brand/VendorIcon.svelte` | NVIDIA / AMD marks. |
| `web/src/lib/components/ui/<name>/` | shadcn-svelte primitives, each with an `index.ts` barrel. |
| `web/components.json` | shadcn-svelte CLI config. |
| `web/src/lib/framework5/` | The Framework5 CSS the ui/ files are styled with. |

All components use Svelte 5 runes: props are an inline-typed `$props()` destructure. "Snippet" props are rendered with `{@render}`.

## App components

### Shell and navigation

| Component | Props | Purpose | Used in |
|---|---|---|---|
| `AppShell.svelte` | `overview: Overview \| null`, `children: Snippet` | Headless Framework5 frame (no top bar). Above everything, centred: the "Built on Framework5" link button (`shell.builtOn`; "Framework5" in it is drawn as F5's logo + wordmark, `.credit-logo` on `--f5-credit-logo`; opens nativecompute.net/framework5). Corner row: logo + wordmark link (left); `LanguageSwitcher`, `AccentSwitcher` and `.f5-crumbs` breadcrumbs from `nav.ts` plus the build name on `/builds/[id]` (right, hidden on phones). `<main>`, footer as a flush `.f5-widget` (link columns, counts from `overview`, legal line, sync status). Floating `.f5-navbar` at the bottom: home + every `nav` page (review/estimate/method hidden below `md`), separator, search (opens the palette), and a phone-only "more" button opening the menu `Dialog`. Owns `paletteOpen` / `menuOpen`. Sync text refreshes every 30 s. | `routes/+layout.svelte` |
| `CommandPalette.svelte` | `open` (`$bindable`, default false), `builds: BuildSummary[]` | Cmd/Ctrl+K palette in a `Dialog` + `Command`. Groups: Builds (each `overview.builds`, value `"name author"`), Pages (`allPages`), Language (each `available` locale, shown when there is more than one; calls `i18n.set`). Selecting calls `navigate()`. Global `keydown` toggles it. The site is dark only, so there is no appearance group. | `AppShell` |
| `Icon.svelte` | `name: string` (Material Symbols Rounded ligature, e.g. `home`, `balance`), `size?: number` (px), `class?` | `<span class="f5-icon">` glyph, `aria-hidden`. Size can also come from a parent's `--f5-icon-size`. Replaces Lucide. | everywhere |
| `IconTip.svelte` | `text: string`, `children: Snippet<[props]>`, `side?: 'top'\|'bottom'\|'left'\|'right'` (default `top`) | Wraps a trigger in a `Tooltip`, passing the trigger props to the child snippet (`{#snippet children(props)}<Button {...props}>`). | `AppShell` |
| `LanguageSwitcher.svelte` | none | Top-bar icon button (`languages` icon, `IconTip` "Language: {name}", `aria-label`) opening a radio `DropdownMenu` of the `available` locales, each named in its own language. Selecting calls `i18n.set()`. See [i18n.md](i18n.md). | `AppShell` |
| `AccentSwitcher.svelte` | none | Top-bar icon button (`palette` icon, `IconTip` "Accent colour: {name}") next to the language one, opening a radio `DropdownMenu` of the 12 `ACCENTS` from `#lib/accent.svelte.js`, each with a `.accent-swatch` dot. Selecting calls `accent.set()`, which sets `data-f5-accent` on `<html>` and saves it in this browser (`localStorage['activity:accent']`; pink is the default and clears the key). | `AppShell` |
| `LogoMark.svelte` | `class?: string` | Inline SVG "AV" monogram: Λ in `--f5-text`, V in `--f5-accent`. | `AppShell`, `DiscordBanner` fallback |
| `PageHeader.svelte` | `eyebrow: string`, `title: string`, `children?: Snippet`, `actions?: Snippet` | Centred page opening: eyebrow, `h1.f5-h1`, `.f5-lead` intro (max 820px), action row in `.f5-btn-group`. Has `data-reveal`. `w-full` so a long child can never widen the page on phones. | `/builds`, `/builds/[id]`, `/activity`, `/compare`, `/estimate`, `/method` |
| `EmptyState.svelte` | `title: string`, `body: string`, `icon?: Snippet`, `action?: Snippet`, `tone?: 'empty' \| 'warning' \| 'critical'` (default `empty`), `small?: boolean` | Framework5 `.f5-errorstate` (icon circle melted into the text pill). Default icon per tone. | `/`, `/activity`, `/builds/[id]` |

### Build display

| Component | Props | Purpose | Used in |
|---|---|---|---|
| `ChaosLayer.svelte` | none | Easter egg sticker layer: when `chaos.on` (`#lib/chaos.svelte.ts`) it renders meme stickers from `web/static/chaos/*.webp` over the page plus a bouncing fixed "Subscribe" sticker, and imports `#lib/chaos.css` (all rules under `html.chaos`). `startChaos()` sets `chaos.on`, adds the `chaos` class to `<html>` and scrolls to the top; nothing is stored, so a page load ends it. Triggered only by the Source button that `BuildRow` (expanded), the `/builds` table and the build page show for `CHAOS_BUILD` (`whiplash`, which has no public source). `BuildRow` sets `data-rank` on the row and avatar so chaos mode can add crowns and pictures to ranks 1-3. The layer is absolutely positioned against `<body>` (chaos mode makes it `position: relative`) so it spans the whole page; `chaos.css` targets Framework5 markup (`body`, `.type-hero` / `.f5-h1`, `.f5-btn-group .f5-btn`, `[data-slot='card']`, `.race-item`, `footer`). | `AppShell.svelte` |
| `BuildRow.svelte` | `build: BuildSummary`, `showRank?` (true), `actions?` (false) | One build in the home "race" list (`race-item` card). Compact (`actions=false`): whole row is an `<a>` to the build. Expanded (`actions=true`): a full-card overlay link plus a row of outbound links from `buildLinks()` (first one primary), and icon-only Details / Compare links (no background, `IconTip` names them) from `phone:` up. Shows `Cover` with the rank as a small round badge on its bottom-right corner (the `avatar` snippet; Cover gets `cutout` so the badge looks cut out of it; no badge and no cutout when `showRank` is false or the build is unranked), meta line, last-activity text, score with `scoreDelta`, `ScoreBar`. | `/` |
| `ReviewRow.svelte` | `repo: ReviewRepo` | One repo under review, same `race-item` card as `BuildRow` but not a link and with no rank, score, stats or links: `Cover` (owner's GitHub avatar, letter tile fallback), repo name, `owner · added …`, and an hourglass "In review" tag (icon only below `phone:`). See [../tracking/under-review.md](../tracking/under-review.md). | `/review`, `/` |
| `ConsoleFps.svelte` | `list: ConsoleFps[] \| null`, `compact?: boolean` | Chips with each build's console FPS (`compact`: smaller chips on the same line as the name in `BuildRow`): `Series S · 28.2 FPS`, `Series X · …`, S in `text-chart-1`, X in `text-chart-2`; another tester's number (their own PC) gets a dashed border; the `note` is the tooltip. Used in `BuildRow` and the `/builds` table. Nothing when the list is empty. |
| `Cover.svelte` | `id: string`, `name: string`, `icons?: string[]`, `class?: string`, `cutout?` (false) | Round build icon: tries each URL in `icons` in turn (`onerror` advances `failed`), then falls back to a neutral surface circle with the build's initial. Size defaults to 40px unless `class` contains `!h-`. `cutout` adds `.cover-cutout`, a mask that hides a circle at the bottom-right for `BuildRow`'s rank badge (reads `--rank-size`, `--rank-overhang`, `--rank-gap`). | `BuildRow`, `CommandPalette`, `/builds`, `/compare` |
| `ScoreBar.svelte` | `value: number \| null`, `label?` ('Score'), `class?` Progressbar of five equal segments (0-20 ... 80-100), each with a fixed shade `--score-1..5` (red to green, `app.css`); full segments solid, the partial one filled proportionally, the rest empty `--sunken` track. `aria-valuetext` "Not measured" when null. | `/`, `BuildRow` |
| `ScoreBreakdown.svelte` | `score: Score` | Five score parts: label, weight %, value or "Not measured", coloured bar, basis label + note (via `Metrics`). | `/builds/[id]` |
| `Confidence.svelte` | `score: Score \| null` | Confidence in words ("High confidence"...) with a dotted underline and a tooltip giving measured-weight % and which parts are not measured. Never a coloured dot (R-070). | `/`, `/builds`, `/builds/[id]`, `/compare` |
| `PenaltyTag.svelte` | `text: string`, `tone?: 'bad' \| 'good'`, `wrap?: boolean`, `class?: string` | Graphics note (text and tone from `renderNote` in `format.ts`): opaque danger-tinted pill with a `warning` icon, or a green one with `arrow_upward` for `tone="good"` (renders above the console's size); text truncates with `title` holding the full text; with `wrap` it wraps instead. | `BuildRow`, `/builds/[id]` |
| `Facts.svelte` | `items: [string, string \| number \| null \| undefined][]` | Definition list. `null` shows "Not measured"; `undefined` hides the row. | `/builds/[id]`, `/method` |
| `Metrics.svelte` | `text: string \| null \| undefined` | Renders prose with key figures (`metricParts()` in `format.ts`) in `<strong>`. | `/`, `/builds/[id]`, `ScoreBreakdown` |
| `OverallProgress.svelte` | `progress: Progress` | "Overall progress" card body: a legend (fair test / old test, only when a rescore is in the window), one `ProgressChart` per vendor (side by side from `lg:`), sharing one y scale (60-ish to 100), and the note under them. | `/` |
| `ProgressChart.svelte` | `vendor`, `days: ProgressDay[]`, `rescore: string \| null`, `lo`, `hi` | One vendor's best verified score per day, drawn with Framework5's chart classes (`f5-chart`, `f5-chart__line/area/grid/axis/guide/dot/halo`, `f5-chart__tip`): framework5 `charts.js` `drawLine` redone in Svelte so the line can break. Days before the rescore are a dashed `f5-tone-2` line, the rest the accent line with its fade; a dashed guide labelled "Rescored" sits between the two. Hover / arrow keys show the day's build in the tooltip; values are also in a visually hidden table. | `OverallProgress` |
| `SinceRelease.svelte` | none | One tile: time since `EXE_RELEASED` (2026-11-23 14:36 UTC, hard-coded). Ticks every second. | `/` |
| `FpsBars.svelte` | `rows: { label; value: number \| null; hint? }[]`, `target?: number \| null`, `max?: number` | Horizontal FPS bars in `--chart-1` with an optional target line. Scale = `max` or 1.1 × the largest of target and values. | `/builds/[id]` |
| `LineChart.svelte` | `series: Series[]`, `ariaLabel: string`, `yMin?` 0, `yMax?` 100, `yTicks?` [0,25,50,75,100], `yFormat?`, `xFormat?`, `height?` 220, `stepped?` false | Small SVG line chart. Exports `interface Series { name; color (CSS var); points: { x; y \| null; label? }[]; dashed? }`. Null `y` breaks the line. Dots drawn when a series has fewer than 12 points. Pointer hover shows a crosshair and tooltip (nearest x); `stepped` uses last value at or before x. Legend shown when more than one series. Width tracks the container (`bind:clientWidth`). | `/builds/[id]` (score history, VRAM) |
| `EventRow.svelte` | `event: ActivityEvent`, `showBuild?` (true) | One commit/release/tag/fork: icon by `kind`, title, caption "Kind · build · actor · time" ("first seen …" when `timeIsEstimate`). Renders as `<a target=_blank>` when `event.url` exists, else `<div>`. Has `data-reveal`. | `/`, `/activity`, `/builds/[id]` |

### Community and branding

| Component | Props | Purpose | Used in |
|---|---|---|---|
| `CreatorChip.svelte` | `handle: string`, `small?` (false) | Link to `https://x.com/{handle}` with avatar from `https://unavatar.io/x/{handle}?fallback=false`, falling back to an initial. | `/`, `CreatorNews` |
| `CreatorNews.svelte` | none | "Latest on X" section. `onMount` fetches `/news` (`{ enabled, handles, posts, pinned }`). If enabled and has posts: up to 6 native post cards. Otherwise, if editors pinned posts: up to 6 `<blockquote class="twitter-tweet">` turned into X single-post embeds by `widgets.js` (masonry in `.news-pins`, keyed on a fixed dark `mode`; after 8 s with no iframe each falls back to a "Read this post on X →" link), plus "Follow @handle →" links. With no pins: plain follow cards per handle. Profile-timeline embeds are not used (empty for logged-out visitors). Loading state is two `animate-pulse` skeletons. Fallback handles: `['nathanRdev', 'tlafinas']`. | `/` |
| `DiscordBanner.svelte` | none | Compact "Join the Discord" widget row (button stacks under icon and text on phones). Starts with `inviteUrl: 'https://discord.gg/V3PH3NQwAy'`; `onMount` merges `/discord` (`{ inviteUrl, name, iconUrl, members, online }`), errors ignored. Neutral carved `.f5-btn` with the Discord mark (no brand colour, to keep one accent). | `/` |
| `brand/VendorIcon.svelte` | `vendor: 'nvidia' \| 'amd'`, `class?` | Simple Icons NVIDIA / AMD SVG marks in `currentColor`. | `/` tabs, `ProgressChart` |

Server sides of the news and Discord feeds: [../tracking/x-feed.md](../tracking/x-feed.md), [../tracking/discord-banner.md](../tracking/discord-banner.md).

## shadcn-svelte ui/ set

The primitives in `web/src/lib/components/ui/` were generated by the shadcn-svelte CLI (configured by `web/components.json`: registry `https://shadcn-svelte.com/registry`, base colour `zinc`, CSS `src/app.css`, aliases `#lib/components`, `#lib/components/ui`, `#lib/utils`, `#lib/hooks`, `#lib`), built on bits-ui, then restyled by hand to the NCF Mesh spec and later **to Framework5** (see [../design/README.md](../design/README.md)). Several were also trimmed to the subcomponents the app uses. Import them via the barrel: `import * as Card from '#lib/components/ui/card/index.js'` or `import { Button } from '#lib/components/ui/button/index.js'`.

| Primitive | Files / exports | Notable customisation | Used by |
|---|---|---|---|
| `badge` | `Badge`, `badgeVariants`, `BadgeVariant` | Variants: `chip`, `info` → `.f5-chip`; `tag` (default) → `.f5-badge`; `tag-1` → `.f5-badge--success`; `tag-2`, `tag-3` → opaque warning tint. Renders `<a>` when `href` is set. | `/builds/[id]` |
| `button` | `Button`/`Root`, `buttonVariants`, types | Framework5 `.f5-btn`. Variants `default` (primary, accent), `secondary`/`outline` (neutral), `ghost`, `destructive` (danger), `link`, `hero`, `hero-secondary`; sizes `sm`, `default`, `lg`, `icon`, `icon-sm`. Props `icon` / `iconEnd` (Material Symbols name) render the carved `.f5-btn__icon` circle before / after the label. `href` renders `<a>`. | everywhere |
| `card` | `Root`/`Card`, `Header`, `Title` | Framework5 widget: shell + inset body. Props `title`, `subtitle`, `icon`, `actions` (snippet, top-right of the head), `href` (renders `<a>`), `flush` (no inset body), `tight` (8px body padding, so rows inside use radius 16), `bodyClass`. `class` is split: layout classes (margins, widths, grid placement, `hidden`...) go on the shell, padding/border classes are dropped, the rest go on the body. Prefer the `title` prop over a `Card.Title` child. | every page |
| `command` | `Root`, `Input`, `List`, `Empty`, `Group`, `Item` | Input has a search icon. | `CommandPalette` |
| `dialog` | `Root`, `Trigger`, `Close`, `Content`, `Overlay`, `Header`, `Body`, `Footer`, `Title`, `Description` | Framework5 `.f5-modal` (solid shell, inset `Body`). `Content` adds `size: 'sm' \| 'default' \| 'wide'` (460 / 680 / 1040px) and `showClose` (default true, ghost icon button). Put content in `Dialog.Body`. | `AppShell`, `CommandPalette`, `/builds/[id]`, `/method` |
| `dropdown-menu` | `Root`, `Trigger`, `Content`, `Item`, `RadioItem`, `RadioGroup` | Same popup shape as `select` (`Content` wraps children in the inset body). | `LanguageSwitcher`, `AccentSwitcher` |
| `input` | `Input`/`Root` | `.f5-input`, `bind:value`. | `/builds` |
| `select` | `Root`, `Trigger`, `Content`, `Item` | Trigger is an `.f5-input` with one chevron. Content is a Framework5-style popup (`.popup-menu` rim + `.popup-menu__inset` body + 44px `.popup-menu__item` pills, radii 36/28/22, classes in `framework5/site.css`); selected item solid accent. Collision padding keeps it clear of the bottom navbar. `Item` takes `value` and `label`. | `/activity`, `/compare`, `/estimate` |
| `separator` | `Separator`/`Root` | | unused |
| `sonner` | `Toaster` | Toast styling, bottom-right, always dark. | mounted in `+layout.svelte`; no code calls `toast()` |
| `table` | `Table`/`Root` only | `.f5-table`. Write raw `<thead>/<tr>/<td>` inside; sortable headers use `th[aria-sort]` + `button.f5-table__sort` + `.f5-table__sort-icon`; numbers `.f5-table__num`. | `/builds`, `/builds/[id]` |
| `tabs` | `Root`, `List`, `Trigger`, `Content` | `.f5-tabs` pill track, selected tab solid accent (`aria-selected`). | `/`, `/builds`, `/builds/[id]`, `/activity`, `/estimate` |
| `tooltip` | `Root`, `Trigger`, `Content`, `Provider` | `Provider` is mounted once in `+layout.svelte` (`delayDuration={300}`). | `IconTip`, `Confidence` |

### Rule for editing ui/

- These files are owned source, not a dependency. Change a primitive's look **in its ui/ file, once**, using Framework5 classes. Do not restyle primitives per page with long class overrides (NCF: "never restyle per page"); small layout classes (`class="h-7 px-[11px]"`, widths, grid placement) at the call site are fine and common.
- Do **not** re-run the CLI `add` over an existing primitive: it would overwrite the Mesh restyle and the custom props (`size`/`showClose` on dialog content, badge variants, card `href`).
- Keep using tokens/role utilities (`bg-panel`, `border-line`, `text-text-2`...), never raw zinc colours. Token details: [../design/tokens-and-theming.md](../design/tokens-and-theming.md).

### How to add or change a ui/ primitive

1. In `web/`, add it with the shadcn-svelte CLI (for example `pnpm dlx shadcn-svelte@latest add switch`). Unverified: whether the CLI resolves the `#lib` aliases in `components.json`; if it writes to the wrong place, move the files into `src/lib/components/ui/<name>/` and change imports to `#lib/utils.js`.
2. Restyle it with Framework5 classes and tokens (concentric radii, opaque colour, one accent).
3. Trim unused subcomponents if you like, keeping the `index.ts` barrel exporting both short (`Root`) and prefixed (`Dialog`) names like the others.
4. `pnpm check`, then look at it in `pnpm dev` (the site is dark only).

## How to add an app component

1. Create `web/src/lib/components/app/Name.svelte` with `let { ... }: { ... } = $props();`.
2. Use `format.ts` helpers for any number/date so missing values read "Not measured" / "–".
3. Add `data-reveal` on its root if it should take part in the page-load reveal (only works if the page wrapper has `use:reveal`).
4. Add a row to the tables above.

## Gotchas / known inconsistencies

- `dropdown-menu`, `separator` and the `Toaster` are present but unused.
- `CreatorNews` (`fallbackHandles`), `DiscordBanner` (invite `V3PH3NQwAy`) and the home page credit (`tlafinas`, `nathanRdev`) hard-code values that the server also has as `X_HANDLES` / `DISCORD_INVITE`.
- `SinceRelease` hard-codes the EXE release time and ticks every second, which the NCF "nothing loops" motion rule arguably forbids.
- `CreatorNews` skeleton uses `animate-pulse` (a loop); it is turned off under reduced motion by `framework5/site.css`.
- `AppShell` footer links (and the GitHub repo URL `github.com/exiledddev/activityweb`) are a separate hard-coded list, not derived from `nav.ts`.
- `Cover` decides its default size by checking whether `class` contains the substring `!h-`.

## Related

- [README.md](README.md), [routes.md](routes.md), [data-and-state.md](data-and-state.md), [motion.md](motion.md)
- [../design/README.md](../design/README.md), [../design/tokens-and-theming.md](../design/tokens-and-theming.md), [../design/ui-patterns.md](../design/ui-patterns.md), [../design/ncf-mesh-reference.md](../design/ncf-mesh-reference.md)
- [../tracking/x-feed.md](../tracking/x-feed.md), [../tracking/discord-banner.md](../tracking/discord-banner.md)
- [../ops/brand-assets.md](../ops/brand-assets.md)
