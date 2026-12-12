# UI patterns

> **Superseded on the Framework5 redesign.** This page describes the older NCF Mesh & Grain system, which the site no longer imports. For the current look read [README.md](README.md) (Framework5). Writing rules and layout lessons here still apply where they don't conflict.

The concrete visual patterns the site uses (mesh hero and sections, cards, page headers, tables, badges, score bars, confidence, empty states, charts), which component implements each, plus the writing, icon and accessibility rules that apply to all of them.

> Read this when: you are building or changing a page or component in `web/` and want to reuse an existing pattern instead of inventing one, or you are writing interface copy, adding an icon, or checking a screen before calling it done.

## Key files

| Path | What it does |
|---|---|
| `web/src/lib/components/app/AppShell.svelte` | Website shell: sticky top bar (wordmark, centred nav, search and theme icon buttons), `<main>`, footer, mobile menu dialog, command palette. |
| `web/src/lib/components/app/PageHeader.svelte` | Centred page opening: eyebrow, giant title, one line, actions. |
| `web/src/lib/components/app/EmptyState.svelte` | `.mesh-empty.grain` block: icon chip, title, body, action. |
| `web/src/lib/components/app/ScoreBar.svelte` | Segmented progress bar (five 8px pills) for a 0 to 100 score with `role="progressbar"`. |
| `web/src/lib/components/app/ScoreBreakdown.svelte` | Weighted score parts: label, weight, value, bar, basis and note. |
| `web/src/lib/components/app/Confidence.svelte` | Confidence in words with a tooltip explaining coverage. |
| `web/src/lib/components/app/Cover.svelte` | Build icon, falling back to a mesh cover with an initial (`coverClass(id)`). |
| `web/src/lib/components/app/BuildRow.svelte` | One build in the home ranking (`.race-item` row): cover, name, caption, score bar, optional action links. |
| `web/src/lib/components/app/EventRow.svelte` | One activity event row: icon chip, title, caption. |
| `web/src/lib/components/app/Facts.svelte` | `<dl>` facts list, "Not measured" for missing values. |
| `web/src/lib/components/app/Metrics.svelte` | Prose with key figures in bold `text-text`. |
| `web/src/lib/components/app/LineChart.svelte`, `FpsBars.svelte` | Charts: marks in `--chart-N`, monochrome axes, tooltips styled like NCF tooltips. |
| `web/src/lib/components/app/OverallProgress.svelte` | Per-vendor progress bars with build icons as ticks. |
| `web/src/lib/components/app/IconTip.svelte` | Wraps any trigger in an NCF tooltip ("Name · Shortcut"). |
| `web/src/lib/components/app/CommandPalette.svelte` | Ctrl/Cmd+K palette (builds, pages, appearance commands). |
| `web/src/lib/components/app/LogoMark.svelte` | "AV" monogram SVG next to the wordmark. |
| `web/src/lib/components/app/motion.ts` | `reveal` (page-load reveal of `[data-reveal]`) and `countUp`. |
| `web/src/lib/components/ui/*` | shadcn-svelte components restyled to Mesh: `button`, `badge`, `card`, `table`, `tabs`, `dialog`, `tooltip`, `sonner`, `command`, `input`, `select`, `dropdown-menu`, `separator`. |
| `web/src/app.css` | Site classes: `.wordmark`, `.wordmark-vi`, `.mesh-section`, `.race-item`, `site-container`, `site-page`. |
| `web/src/lib/ncf-mesh/mesh.css` | The kit classes all of the above build on. |

## Page skeleton

Every route except home follows the same frame:

```svelte
<div use:reveal class="site-container site-page">
  <PageHeader eyebrow="actiVIty / method" title="How scoring works">One line of context.</PageHeader>
  <Card.Root data-reveal> ... </Card.Root>
</div>
```

- `site-container` (max 1120px, 16/28px side padding) and `site-page` (column, 18px gap) are in `web/src/app.css`.
- `use:reveal` (from `web/src/lib/components/app/motion.ts`) fades and rises every `[data-reveal]` child once on load, 300 ms each, staggered, skipped under reduced motion.
- Used by `routes/builds/+page.svelte`, `routes/builds/[id]/+page.svelte`, `routes/activity/+page.svelte`, `routes/compare/+page.svelte`, `routes/estimate/+page.svelte`, `routes/method/+page.svelte`.

## Mesh and grain

Colour only appears in these places (R-002). Never write your own gradient (R-030).

| Pattern | Class / component | Where used |
|---|---|---|
| Hero | `.mesh-hero` with `.type-eyebrow.hero-eyebrow`, `.type-hero`, `.hero-body`, `.hero-primary`, `.hero-secondary` (or Button variants `hero` / `hero-secondary`) | Home page only (`routes/+page.svelte`). Dark in both casts; text fixed `#FAFAFA`. Grain built in via `::after`. |
| Feature section wash | `.mesh-section.grain` (site class in `app.css`) | Home page lower section. Not an NCF class (see Gotchas). |
| Soft row card | `.race-item` (site class in `app.css`): `panel-2` with faint mesh washes, `line` border, radius 12, `line-strong` on hover | `BuildRow.svelte`, `SinceRelease.svelte`, `CreatorNews.svelte`. Not an NCF class. |
| Cover | `coverClass(id)` from `mesh.ts` gives `mesh-cover mesh-cover-N grain`; N = FNV-1a hash of the id mod 3, so an item always keeps its cover | `Cover.svelte` (fallback when no build icon loads), sized down with `!h-* !w-*`. |
| Empty state | `.mesh-empty.grain` + `.mesh-empty-icon` | `EmptyState.svelte`. |
| Progress | `.mesh-bar > span` with `style:width`; the score bar is segmented | `ScoreBreakdown.svelte` (overrides the fill colour, see Gotchas); `ScoreBar.svelte` (own five-segment bar, see Gotchas). |
| App mark / marker | `.mesh-mark`, `.mesh-marker`, `.num-badge` | Available in the kit; not used by the site. The site's mark is `LogoMark.svelte` plus the Unbounded `.wordmark` with `.wordmark-vi`. |
| Grain | `.grain` on the element (children get `z-index: 1`) | Covers, empty state, `.mesh-section`. |

The mesh never animates (R-033).

## Shell

- **Top bar** (`AppShell.svelte`): `sticky top-0 border-b border-line bg-titlebar`, height 64px. Nav links: `h-9 rounded-xs px-3 text-[14px] font-medium`; active = `bg-nav-on text-nav-on-text shadow-[inset_0_0_0_1px_var(--line)]` with `aria-current="page"`; idle = `text-text-2 hover:bg-hover hover:text-text`. Nav items come from `nav` in `web/src/lib/components/app/nav.ts`.
- **Icon buttons** in the bar (search, theme) are `Button variant="ghost" size="icon"` wrapped in `IconTip`, with `aria-label`.
- **Mobile** (< 760px): nav hides; a menu icon opens a `Dialog` with 44px-tall links (`h-11`).
- **Footer**: `border-t border-line bg-toolbar-bg`, column titles in `.type-group`, links `text-text-2 hover:text-text`, a readout line with bold numbers ("**N** builds · **N** repos tracked · ..."), and the sync state in words ("Synced 3 minutes ago").

## Cards (tiles)

- Component: `web/src/lib/components/ui/card/` (`Card.Root`, `Card.Header`, `Card.Title`).
- `Card.Root` renders a `<section>` (or `<a>` when `href` is set): `flex flex-col gap-2.5 rounded-lg border border-line bg-panel p-[22px]`. **No shadow** (R-003, R-041).
- Clickable card: pass `href`; hover becomes `border-line-strong` (no lift).
- `Card.Title` = `h3.type-heading`; `Card.Header` = a flex row with `justify-between`.
- Emphasis without colour: pages add `border-line-strong` (home progress card) rather than a shadow.
- Pages override padding with `!p-*` for dense content (e.g. the table card in `routes/builds/+page.svelte` uses `p-2 phone:p-3`).

## Page headers

`PageHeader.svelte`: centred column, max 760px, `gap-3`.

Phone widths (360px up): nothing may be wider than the viewport. Inside `site-page` (a flex column) a centred block with `mx-auto max-w-[...]` shrinks to its content, so one `whitespace-nowrap` child widens the whole page. Give such blocks `w-full`, give flex items that hold a `Tabs.List` `min-w-0 max-w-full` (the list then scrolls sideways, scrollbar hidden), and let long text wrap (`[overflow-wrap:anywhere]`).
- Eyebrow: `.type-eyebrow`, written in sentence case (CSS upper-cases it). Convention on this site: `actiVIty / <section or count>` or `Builds / <author>`.
- Title: `h1.type-title` (34px display cut, wide 115%), `break-words` so long build names wrap.
- Body: `max-w-[62ch] text-[15px] text-text-2`.
- Actions: snippet, centred row with `gap-2.5`. One primary button per screen (R-064).

## Buttons

`web/src/lib/components/ui/button/button.svelte` (`buttonVariants`), matching `knowledge/16`:
- Variants: `default` (ink: `bg-signal text-ink shadow-ncf-btn`), `secondary` / `outline` (`bg-panel border-line-strong`), `ghost`, `destructive`, `link`, plus site additions `hero` and `hero-secondary` for buttons inside `.mesh-hero`.
- Sizes: `sm` 32px, `default` 38px, `lg` 46px, `icon` 38px square, `icon-sm` 32px.
- Press: `active:translate-y-px`; disabled 45% opacity, no nudge; busy: `<span class="spin"></span>` + "Loading…" (see `routes/activity/+page.svelte`).
- `href` renders an `<a>`.

## Segmented control (tabs)

`web/src/lib/components/ui/tabs/`: `Tabs.List` is a `bg-sunken` track with `rounded-md border border-line p-[3px]`; triggers use `seg-on` fill when active. Small triggers: `class="h-7 px-[11px]"`. Used for vendor filters on `routes/builds/+page.svelte` and on the home ranking in `routes/+page.svelte`.

## Tables

- Component: `web/src/lib/components/ui/table/table.svelte` (`Table`). One component; style is applied with descendant selectors, so you write plain `<thead>/<tr>/<th>/<td>`.
- Header cells: `h-10 px-3 text-[12px] font-semibold text-text-3`, sentence case (not upper).
- Body cells: `px-3 py-2.5`, 14px; row border `line`; row hover `bg-hover`; no zebra stripes, no coloured cells.
- Numeric columns: add class `num` to `<th>` and `<td>` for right alignment; figures are tabular by default.
- Wrapped in a `Card.Root` with tight padding. Columns past the first hide below 760px (`hidden phone:table-cell`).
- Sortable headers are `<button>`s with `aria-pressed` and a "↓" marker.
- Example: `routes/builds/+page.svelte`. Missing values render as "–"; long text truncates with `truncate`.

## Badges: chips and tags

`web/src/lib/components/ui/badge/badge.svelte` replaces shadcn's Badge with NCF chips and tags. There is no dot variant (R-070).

| Variant | Look | Use |
|---|---|---|
| `chip` | 24px pill, `border-line`, `text-text-2` | Data a person can act on (renders `<a>` when `href` is set; hover `border-line-strong`). |
| `info` | 24px pill, `bg-info-soft text-info-text` | Info chip. |
| `tag` (default) | 20px, radius 6, `bg-sunken text-text-2` | Neutral category labels. |
| `tag-1` / `tag-2` / `tag-3` | 20px, radius 6, violet / amber / coral soft fills | Assigned categories. |

Real use: `routes/builds/[id]/+page.svelte` (vendor, OS, status, verified/estimated, "Benchmarked", "Low-end #N"). Rule: no pills on static text (R-071).

## Score bars

- `ScoreBar.svelte` props: `value: number | null`, `label` (default "Score"), `class`. Renders five equal segments (own `.score-bar` styles in the component, 8px pills, 3px gaps); segment i covers (i-1)*20..i*20, full segments are solid in their fixed shade `--score-i`, the partly covered one fills proportionally (`scaleX`, 200 ms ease-out, off under reduced motion), the rest show the `--sunken` track. `role="progressbar"`, `aria-valuemin/max/now`, and `aria-valuetext` = "N of 100" or "Not measured". `null` gives an empty track.
- `ScoreBreakdown.svelte`: one row per score part: label, "N% of the score" weight in `text-text-3`, value or "Not measured", a bar, then basis ("Measured" / "Tester rating" / "Reported" / "Not measured" from `basisLabel()`) and the note via `Metrics`.
- `OverallProgress.svelte`: 10 to 12px pill tracks on `bg-sunken`, verified builds as ticks and icons, best score as `.type-number`.
- Big score numbers: `.type-number` with optional `use:countUp` (once, 600 ms, real value in `aria-label`).
- Always pair a bar with the number in words (knowledge/18).

## Confidence

`Confidence.svelte` (prop `score: Score | null`): the confidence level in words ("High confidence" / "Medium confidence" / "Low confidence" from `confidenceLabel()` in `web/src/lib/format.ts`, or "No score"), as a 12px `text-text-3` tooltip trigger with a dotted underline. The tooltip states coverage ("N% of the score's weight is measured. X, Y not measured."). It is never a coloured dot or a coloured chip (R-070). Used in `routes/builds/+page.svelte`, `routes/builds/[id]/+page.svelte`, `routes/+page.svelte`.

## Empty states and errors

- `EmptyState.svelte` props: `title`, `body`, optional `icon` and `action` snippets. Icon goes in the 46px `.mesh-empty-icon` chip (radius 14, `signal-soft`); pass a Lucide icon with `class="size-[22px]" strokeWidth={1.8}`.
- Copy pattern (R-083): title states the state, one line on how to change it, one button. Examples in the code:
  - `routes/+error.svelte`: "Page not found" / "Could not load this page", action "Go to the overview".
  - `routes/+page.svelte`: "Could not reach the server" / "Reload the page to try again."
  - `routes/activity/+page.svelte`: "No activity to show" / "Nothing matches these filters yet. Try All."
- Inline errors: a paragraph in `text-danger-hi` (e.g. `routes/method/+page.svelte`, `routes/estimate/+page.svelte`).

## Rows and lists

- `EventRow.svelte`: `rounded-md p-2.5 hover:bg-hover`, 32px `bg-sunken` icon chip, title `truncate text-[14px] font-semibold`, caption `truncate text-[12px] text-text-3` with the full date in `title`.
- `BuildRow.svelte`: `.race-item` row with rank, `Cover`, name, caption built from middle-dotted facts, `ScoreBar`, and in expanded mode secondary-style link buttons ("Details", "Compare").
- `Facts.svelte`: `<dl>` grid, `dt` 13px `text-text-3`, `dd` right-aligned tabular, rows separated by `border-line`.

## Charts

- `LineChart.svelte`: SVG, series colour passed as a CSS var (`'var(--chart-1)'`), 2px lines, recessive monochrome grid and axes, legend as a `<ul>` of text, crosshair tooltip in `bg-tooltip text-tooltip-text` showing "Not measured" for gaps.
- `FpsBars.svelte`: horizontal bars on `bg-sunken` pill tracks, fill `var(--chart-1)`, value as "N FPS" or "Not measured", a thin `bg-text-3` line for the target with a caption saying what it is.
- Rules (knowledge/16 Charts, knowledge/18): `--chart-1..5` only on marks; no gradient areas, glows or draw-in animation over 300 ms; a contribution-style heatmap must step `--signal` opacity, not a green ramp.

## Overlays

- Tooltip (`ui/tooltip`): inverted (`bg-tooltip text-tooltip-text`), `rounded-xs`, 12px, max 280px. `Tooltip.Provider delayDuration={300}` is in `routes/+layout.svelte`. Use `IconTip` for icon buttons.
- Dialog (`ui/dialog`): `bg-scrim` overlay with no blur, `rounded-xl border-line-strong bg-menu-bg` content; `size` prop is `sm` (420px), `default` (680px) or `wide` (1040px, a site addition); close button built in (`showClose`).
- Command palette (`CommandPalette.svelte`, `ui/command`): Ctrl/Cmd+K, jump to builds and pages, appearance commands.
- Toasts (`ui/sonner/sonner.svelte`): bottom right, inverted, `shadow-ncf-float`, no rich colours.
- Menus and selects (`ui/dropdown-menu`, `ui/select`): `bg-menu-bg border-line-strong rounded-md shadow-ncf-float`.

## Writing and voice

From `design/ncf-mesh/knowledge/12-writing.md` (upstream `source/docs/writing.md`) and RULES R-080 to R-086.

- **Voice:** direct, plain, calm, specific, short. No exclamation marks, no "Oops", no apologies for normal things. "You"/"your"; the app does not say "I" (a website may speak as "we").
- **Case:** sentence case everywhere (buttons, headings, labels, page titles). Product names keep their case: actiVIty, GitHub, NVIDIA. Eyebrows and group labels are written in sentence case; CSS upper-cases them.
- **Buttons:** start with a verb ("See every build", "Compare builds", "Load older activity"). Destructive buttons name the thing; never "OK" or "Yes".
- **Busy labels** end in "…" ("Loading…", "Syncing…"). Use the single ellipsis character.
- **Notices:** title says what happened in 2 to 4 words; body says the next step.
- **Errors:** what went wrong in plain words, then how to fix it; never a raw code alone ("Could not reach the server" / "Reload the page to try again.").
- **Empty states:** state, one line on how to change it, one button.
- **Tooltips:** action name, then shortcut after a middle dot, no full stop ("Search · Ctrl+K").
- **Readouts:** short facts separated by `·` ("NVIDIA · Windows · Verified"). Numerals always; never padded ("3", not "03").
- **State in words, never dots:** "Synced 2 minutes ago", "No activity seen yet", "Not measured".
- **Honest numbers (site-specific):** say where a number came from and when; show "Not measured" rather than a guess; explain derived scores (see `Confidence`, `ScoreBreakdown`, `/method`).
- **Words we use:** Delete (not Remove permanently), Settings (not Preferences), Folder (not Directory), Sign in / Sign out (not Log in), Could not / Can't (not Unable to / Failed to), Download it (not Click here).
- No emoji (R-072). No invented people, quotes, metrics or rankings (R-074).

## Icons

From `design/ncf-mesh/knowledge/17-icons.md`.

- Library: `@lucide/svelte`, imported per icon (`import SearchIcon from '@lucide/svelte/icons/search'`).
- Style: outline only, `strokeWidth={1.8}`, round caps/joins, `currentColor` (takes the text colour beside it). Only a full star may be filled. No filled or duotone sets.
- Size: 18px in default controls, 16px in small controls. `Button` sizes the SVG for you (`[&_svg]:size-[18px]` / `size-4`). Inline icons elsewhere: `class="size-4"` or `size-3.5`.
- Decorative icons get `aria-hidden="true"`; icon-only buttons get `aria-label` plus a tooltip via `IconTip`.
- Concept-to-Lucide names (from `knowledge/17`): search → Search, plus → Plus, home → House, settings → Settings, trash → Trash2, back → ChevronLeft, chevron down → ChevronDown, clock → Clock, export → Download, more → Ellipsis, close → X, warning → TriangleAlert, check → Check, theme → Moon.
- The CSS class `.ic` / `.ic-16` in `mesh.css` styles hand-written SVGs the same way.
- Third-party brand marks (`brand/VendorIcon.svelte`: NVIDIA and AMD from Simple Icons) are filled logos, a deliberate exception used only as labels.

## Accessibility and done checklist

From `design/ncf-mesh/knowledge/14-accessibility-and-qa.md`, adapted to this repo.

Rules:
- WCAG AA for every text/background pair you add (4.5:1 text, 3:1 outlines and focus ring), in both casts. The token set already passes.
- Hero text stays on the dark hero mesh (`#FAFAFA` on `.mesh-hero`).
- Focus ring on every interactive element via `:focus-visible` (global rule in `mesh.css`; fields use border + `signal-soft` halo instead). Do not remove outlines.
- Every icon-only button: `aria-label` + tooltip.
- Touch hit targets ≥ 44px (mobile menu links use `h-11`).
- State in words, never only colour or a dot.
- `prefers-reduced-motion` respected (CSS kill switch in `mesh.css`; `reveal` and `countUp` check `reducedMotion()`).
- Keyboard: Tab reaches every control; Esc closes overlays; Ctrl/Cmd+K opens the palette; focus returns to the trigger after an overlay closes (bits-ui handles this for the ui components).
- Progress bars carry `role="progressbar"` and `aria-valuenow`/`aria-valuetext` (see `ScoreBar`).

Before calling a screen done:
1. Look at it in light and dark next to `design/ncf-mesh/source/docs/reference/{home,cards,components}-{light,dark}.png`. Spacing, radii, weights and colours should match.
2. Check contrast for every new pair, both casts.
3. Sizes: at 375px wide nothing clips or scrolls sideways; check the `phone:` (760px) switch.
4. Keyboard: visible focus ring on every control in both casts; Ctrl/Cmd+K and Esc work.
5. Tokens only. Run from the repo root:
   ```sh
   grep -rnE "#[0-9a-fA-F]{3,8}\b|rgb\(|hsl\(|oklch\(" web/src --include=*.svelte --include=*.ts
   grep -rnE "(bg|text|border|from|to|via)-(zinc|slate|gray|neutral|stone|red|green|blue|violet|amber|emerald|sky|pink)-[0-9]|backdrop-blur|\bblur-|bg-gradient-|animate-(bounce|ping|pulse)" web/src
   ```
   Expect hits only from the known exceptions listed in Gotchas below. Also check no `shadow-*` on cards, rows or tiles.
6. No status dots, emoji or fake data. Every number comes from real data or says it is unknown.
7. Motion: nothing over 300 ms except the one page-load reveal (≤600 ms) and the spinner; no overshoot; reduced motion snaps.
8. Run `cd web && pnpm check`.

## How to add a new UI piece

1. Search for an existing pattern above; reuse the component.
2. If it is a shadcn-svelte component that is not installed yet, add it with the shadcn-svelte CLI, then restyle its file in `web/src/lib/components/ui/<name>/` with the classes from `design/ncf-mesh/knowledge/16-shadcn-svelte-mapping.md`. Restyle the component once, never per page. Remove any `:root` / `.dark` / `@theme` blocks the CLI writes into `web/src/app.css`.
3. Site-specific composites go in `web/src/lib/components/app/`.
4. Use tokens and utilities only ([tokens-and-theming.md](tokens-and-theming.md)); prefer `.type-*` classes for headings and numbers.
5. Write the copy by the rules above.
6. Run the checklist.

## Gotchas / known inconsistencies

- `ScoreBreakdown.svelte` and `OverallProgress.svelte` replace the mesh gradient with `progressColor(value)` from `web/src/lib/format.ts`, an `oklch()` red-to-green hue by value. `OverallProgress` also colours the big number. `ScoreBar.svelte` instead uses five fixed red-to-green segment shades (`--score-1..5` in `app.css`). This conflicts with R-002/R-010 and knowledge/18 ("Don't colour numbers green/red"). The token grep will flag `format.ts`.
- `.mesh-section` and `.race-item` (`web/src/app.css`), `.wordmark-vi` and `LogoMark.svelte` build their own gradients from mesh tokens (R-030/R-077 say apps never build gradients). `.mesh-section` uses radius 20px, off the scale.
- `DiscordBanner.svelte` uses `#5865F2`, a hand-built radial gradient and `rounded-[12px]`.
- `CreatorNews.svelte` uses `animate-pulse` placeholders (knowledge/16: avoid shimmer, prefer "Loading…").
- `SinceRelease.svelte` zero-pads timer numbers (`padStart(2, '0')`), against R-085, and uses sub-scale text sizes (`!text-[10px]`, `text-[9.5px]`).
- Home page hero (`routes/+page.svelte`): Title Case heading "Track Progress of Translation Layers" and a "Track Progress" Title Case section heading; R-052.
- Build detail tags: `tag-1` / `tag-2` hues mark verified vs estimated status; R-023 keeps tag hues for assigned categories.
- Some Lucide icons are used without `strokeWidth={1.8}` (default 2), e.g. the action links in `BuildRow.svelte` and the eyebrow icon in `SinceRelease.svelte`.
- `OverallProgress.svelte` ticks use `bg-white/80 mix-blend-overlay`, a palette colour outside the tokens.
- Several components use arbitrary sizes off the type scale (`text-[12.5px]`, `text-[11.5px]`, `text-[10.5px]`). The 12.5px status readout matches NCF's status bar; the others are site choices.

## Related

- [README.md](README.md)
- [tokens-and-theming.md](tokens-and-theming.md)
- [ncf-mesh-reference.md](ncf-mesh-reference.md)
- [../frontend/README.md](../frontend/README.md)
- [../frontend/components.md](../frontend/components.md)
- [../frontend/routes.md](../frontend/routes.md)
- [../frontend/motion.md](../frontend/motion.md)
- [../tracking/scoring.md](../tracking/scoring.md)
- [../glossary.md](../glossary.md)
