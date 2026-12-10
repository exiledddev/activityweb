# Design system (ncf-mesh "Mesh & Grain")

The site's look is NativeCompute's NCF "Mesh & Grain" framework, vendored read-only in `design/ncf-mesh/` and applied through a copied web kit in `web/src/lib/ncf-mesh/`; this page holds the rules to follow before you change any UI.

> Read this when: you are about to add or change anything visual in `web/` (a component, a page, a colour, a font, an animation, a piece of interface copy), or you need to know where a design rule comes from.

## Key files

| Path | What it does |
|---|---|
| `design/ncf-mesh/RULES.md` | The contract: numbered rules R-001 to R-086. Read it before writing UI and again before handing work back. READ ONLY. |
| `design/ncf-mesh/knowledge/18-applying-to-activity.md` | How the NCF rules map onto this site (honest stats, charts, motion budget for a data site). Labelled as an interpretation. |
| `design/ncf-mesh/knowledge/16-shadcn-svelte-mapping.md` | Exact Tailwind class strings for every shadcn-svelte component restyled to Mesh. |
| `design/ncf-mesh/` (everything) | The vendored reference: 18 knowledge notes, verbatim upstream NCF sources, a search index. Never edit it. See [ncf-mesh-reference.md](ncf-mesh-reference.md). |
| `web/src/lib/ncf-mesh/ncf-tokens.css` | Every design token as a CSS variable, for both casts (light/dark). Generated upstream; do not hand-edit values. |
| `web/src/lib/ncf-mesh/mesh.css` | Mona Sans `@font-face`, base layer, `.type-*` roles, `.grain`, every mesh fill (`.mesh-hero`, `.mesh-cover-N`, `.mesh-mark`, `.mesh-empty`, `.mesh-bar`, `.mesh-marker`), `.spin`. |
| `web/src/lib/ncf-mesh/tailwind.css` | Maps shadcn-svelte variables onto NCF roles and exposes NCF roles as Tailwind v4 utilities (`bg-panel`, `text-text-2`, `rounded-lg`, `shadow-ncf-float`...). |
| `web/src/lib/ncf-mesh/mesh.ts` | `coverFor(id)`, `coverClass(id)`, `MOTION`, `reducedMotion()`. |
| `web/src/lib/ncf-mesh/fonts/` | `mona-sans-vf.woff2`, `unbounded-vf.woff2` and their OFL licence files. |
| `web/src/app.css` | Entry stylesheet: imports Tailwind, `tw-animate-css`, the kit; adds site-only utilities (`site-container`, `site-page`) and site-only classes (`.wordmark`, `.wordmark-vi`, `.mesh-section`, `.race-item`) and site tokens (`--score-1..5`, the `ScoreBar` segment shades). |
| `web/src/routes/+layout.svelte` | Imports `app.css`, preloads Mona Sans, mounts `<ModeWatcher>` (theme switching). |
| `web/components.json` | shadcn-svelte CLI config (`baseColor: zinc` is irrelevant; `tailwind.css` overrides every colour). |
| `web/src/lib/components/ui/` | shadcn-svelte components already restyled to Mesh (button, badge, card, table, tabs, dialog, tooltip, sonner, command, input, select, dropdown-menu, separator). |

The four files in `web/src/lib/ncf-mesh/` are byte-identical to `design/ncf-mesh/web/` at the time of writing. `ncf-tokens.css` differs from the upstream `design/ncf-mesh/source/web/ncf-tokens.css` only in the cast selectors (it also matches `.light` / `.dark`).

## What the look is, in one paragraph

Controls are monochrome (the primary button is ink: near-black in light, near-white in dark). Surfaces are flat panels with a 1px hairline border and no shadow. Type is Mona Sans, wide and bold for titles and big numbers. The only colour is a soft grainy "mesh" of coral, violet, blue and pink light, used in a handful of fixed places (hero, covers, app mark, empty states, progress bars, selected marker). Motion is quiet: 100 to 200 ms ease-out, nothing bounces, the mesh never moves. See the reference screenshots in `design/ncf-mesh/source/docs/reference/` (`home-*.png`, `cards-*.png`, `components-*.png`).

## Non-negotiable rules for any UI change

Distilled from `design/ncf-mesh/RULES.md` and `knowledge/18-applying-to-activity.md`. Rule ids in brackets; look them up with `node design/ncf-mesh/tools/search.mjs --rule R-0NN`.

### Colour
- Every colour is a `var(--...)` token or a Tailwind utility mapped to one (`bg-panel`, `text-text-2`, `border-line`). No hex, `rgb()`, `oklch()` or Tailwind palette colours (`bg-zinc-900`, `text-violet-500`) in app code. [R-010]
- One accent, and it is ink: `signal` / `bg-signal` / `bg-primary`. Never use `--accent` for it: in this kit `--accent` is shadcn's soft hover fill (see the "NAME CLASH" comment at the top of `tailwind.css`). [R-020]
- Colour comes only from the mesh classes in `mesh.css`. Nothing interactive is coloured except danger (red) and the violet focus ring. No colour on links, controls or selection. [R-001, R-002, R-075]
- Never build a gradient. Use `.mesh-hero`, `.mesh-cover-{0,1,2}`, `.mesh-mark`, `.mesh-empty`, `.mesh-bar`, `.mesh-marker`, `.grain`. [R-030, R-077]
- Danger only for destructive actions and errors; `ok` / `warn` only for results and warnings. Tag hues only on categories. [R-022, R-023]
- Never special-case one cast. If something looks wrong in light or dark, the token is wrong. [R-024]

### Surfaces, shape, depth
- Tiles, cards, rows, sections: flat `panel`, 1px `line` border, **no shadow**. Clickable tile hover = `border-line-strong`, not a lift. [R-003, R-041]
- Shadows only on things that float: menus, popovers, toasts (`shadow-ncf-float`), dialogs and palette (`shadow-ncf-lift`). [R-012]
- Radii only from the scale: `rounded-xs` 8, `rounded-sm` 10, `rounded-md` 12, `rounded-lg` 18, `rounded-xl` 22, `rounded-pill`, plus fixed 6 (tags, kbd), 7 (mark, marker), 14 (44 to 46px icon chips). [R-040, R-076]
- No blur, frosted glass or `backdrop-filter` anywhere. [R-034]
- Disabled = 45% opacity, no press nudge. [R-042]

### Type
- Mona Sans everywhere; no monospace face, no system font as the look. [R-004, R-054]
- Display cut (`.type-hero`, `.type-title`, `.type-number`) only at 24px and up; below that use the heading cut (`.type-heading`, `.type-section`...). [R-050]
- Sentence case everywhere. Eyebrows (`.type-eyebrow`) and group labels (`.type-group`) are the only capitals, and CSS upper-cases them: write them in sentence case. [R-051, R-052]
- Tabular figures everywhere (set on `body` in `mesh.css`). [R-053]
- Truncate with CSS ellipsis (`truncate`), never by character count. [R-055]

### Motion
- Durations 100/150/200/300 ms (`--m-*`, `MOTION` in `mesh.ts`); curves `ease-ncf-out` / `ease-ncf-in`. Nothing over 300 ms except one page-load reveal up to 600 ms and the spinner loop. No bounce, spring, elastic or overshoot. [R-005, R-013, R-073]
- Only `transform` and `opacity` animate. The mesh never animates. [R-033]
- `prefers-reduced-motion` turns everything off: CSS does it in `mesh.css`; scripts must check `reducedMotion()`. [R-005]

### Interaction and accessibility
- Visible focus ring on keyboard focus: 2px `--focus`, offset 2px, via `:focus-visible` (global rule in `mesh.css`). [R-060]
- Every icon-only button has an `aria-label` and a tooltip "Name · Shortcut" (use `IconTip`). [R-061]
- Hit targets at least 44px on touch. [R-062]
- WCAG AA for every text/background pair you add, in both casts. [R-063]
- One primary button per screen; verbs first. Esc closes overlays; Ctrl/Cmd+K opens the palette. [R-064, R-065]

### Never
- Status dots ("● Live", green dots). Say state in words: "Synced 2 minutes ago". [R-070]
- Pills/chips on static text. Emoji. Custom cursors. Cartoon illustration. [R-071, R-072, R-074]
- Made-up people, content, metrics or testimonials. [R-074]
- NCF's older `web/ncf.css` look (frosted header pill, Bento). [R-078]

### Honest stats (specific to this site, from `knowledge/18`)
- Every number says where it came from and when.
- Derived scores explain how they are computed and show "Not measured" rather than a guess.
- Do not colour numbers green/red for good/bad. At most `text-ok-text` / `text-danger-hi` on a word.
- Counts are plain ("1,240", "3 releases"), never zero-padded.
- Charts: marks in `--chart-1..5` only, axes/grid monochrome, always paired with the number in words.
- No count-up loops; live refresh swaps values without animation.

### Writing
Direct, plain, calm, specific, short. No exclamation marks, no "Oops". Middle dot `·` between short facts. See [ui-patterns.md](ui-patterns.md#writing-and-voice) and `design/ncf-mesh/knowledge/12-writing.md`.

## Dark and light theme

- Three modes: System (default), Light, Dark. [R-025]
- `web/src/routes/+layout.svelte` mounts `<ModeWatcher defaultMode="system" lightClassNames={['light']} darkClassNames={['dark']} />`, which puts `.light` or `.dark` on `<html>`.
- `ncf-tokens.css` sets the dark cast on `:root` by default, switches to light under `prefers-color-scheme: light` only when no class/`data-theme` is set, and forces a cast for `.light` / `[data-theme="light"]` and `.dark` / `[data-theme="dark"]`.
- Toggles: the sun/moon icon button in `AppShell.svelte` (`setMode`), and three palette commands in `CommandPalette.svelte` (Switch to light / Switch to dark / Follow the system).
- `app.html` has two `<meta name="theme-color">` tags (`#F4F4F5` light, `#09090B` dark) chosen by media query, not by the chosen mode.
- The hero (`.mesh-hero`) is dark in both casts, so its text is always `#FAFAFA`.
- Details: [tokens-and-theming.md](tokens-and-theming.md#light-and-dark-switching).

## Fonts and licences

| Font | Where | Used for | Licence |
|---|---|---|---|
| Mona Sans (variable: `wdth` 75 to 125, `wght` 200 to 900) | `web/src/lib/ncf-mesh/fonts/mona-sans-vf.woff2`, `@font-face` in `mesh.css`, preloaded in `+layout.svelte` | All interface text. Wide cuts via `font-stretch` (108%, 112%, 115%) in `.type-*` classes. | SIL OFL 1.1, © 2022 The Mona Sans Project Authors, Reserved Font Name "Mona". Keep `LICENSE-MonaSans-OFL.txt` next to the file; the file is unmodified so it keeps its name. |
| Unbounded (variable, latin subset) | `web/src/lib/ncf-mesh/fonts/unbounded-vf.woff2`, `@font-face` in `web/src/app.css` | Only the `.wordmark` logo text ("actiVIty" in the header and footer of `AppShell.svelte`). | SIL OFL 1.1, © 2022 The Unbounded Project Authors. Licence: `UNBOUNDED-OFL.txt`. |

NCF itself (tokens, docs, concept) is MIT, © NativeCompute: `design/ncf-mesh/source/LICENSE`. Unbounded is a site addition, not part of NCF (NCF's rule is "Mona Sans everywhere"; the wordmark is treated as a logo, not interface text).

## How to change things

- **Add a page or component:** start from the existing pieces in [ui-patterns.md](ui-patterns.md). Use `ui/` components and `app/` components before writing new markup. Check `knowledge/16` for the exact classes.
- **Need a colour, size or duration that is not a token:** do not inline it. NCF rule R-014 says it goes into the tokens first. Tokens are generated upstream from `ncf.toml`; for a site-only value, add a variable in `web/src/app.css` (not in `ncf-tokens.css`) and say why in the PR. See [tokens-and-theming.md](tokens-and-theming.md#how-to-change-tokens).
- **Before handing back UI work:** run the checklist in [ui-patterns.md](ui-patterns.md#accessibility-and-done-checklist), including the token grep, and look at the page in both casts.
- **Check the build:** `cd web && pnpm check` (svelte-check) and `pnpm build`.

## Files in this folder

| File | Covers |
|---|---|
| [tokens-and-theming.md](tokens-and-theming.md) | Every token group, CSS variable names, Tailwind utilities, shadcn variables, light/dark switching. |
| [ncf-mesh-reference.md](ncf-mesh-reference.md) | Guided map of `design/ncf-mesh/`: each knowledge note and source doc, the search index, screenshots. |
| [ui-patterns.md](ui-patterns.md) | The concrete patterns the site uses and which component implements each; writing, icons, accessibility checklist. |

## Gotchas / known inconsistencies

The site deviates from the rules in a few places. Do not copy these; do not "fix" them without being asked either.

- **Coloured score bars.** `progressColor()` in `web/src/lib/format.ts` returns an `oklch()` red-to-green hue by value. `ScoreBreakdown.svelte` and `OverallProgress.svelte` use it to override the `.mesh-bar` gradient, and `OverallProgress` also colours the big number with it. `ScoreBar.svelte` is a five-segment bar with fixed red-to-green shades (`--score-1..5`, site tokens in `app.css`). This conflicts with R-002/R-010 and with knowledge/18 ("Don't colour numbers green/red").
- **Site-built gradients in `app.css`.** `.wordmark-vi`, `.mesh-section` and `.race-item` build their own gradients from mesh tokens; `LogoMark.svelte` uses an SVG `linearGradient`. R-030/R-077 say apps never build gradients. `.mesh-section` also uses radius 20px, off the scale (R-040).
- **Discord banner.** `DiscordBanner.svelte` uses the Discord brand hex `#5865F2`, a hand-built gradient and `rounded-[12px]`, all outside the rules (third-party brand colour).
- **Skeleton shimmer.** `CreatorNews.svelte` uses `animate-pulse` on loading placeholders; knowledge/16 says avoid shimmer and prefer "Loading…".
- **Zero-padded timer.** `SinceRelease.svelte` pads numbers with `padStart(2, '0')`, against R-085.
- **Hero copy.** The home hero in `web/src/routes/+page.svelte` uses Title Case ("Track Progress of Translation Layers"); R-052 asks for sentence case. The "Track Progress" section heading is Title Case too.
- **Tags on status.** `routes/builds/[id]/+page.svelte` shows `tag-1` / `tag-2` hues for "Verified by a tester" / "Estimated, not tested". R-023 reserves tag hues for categories a person assigns.
- **Count-up.** `countUp` in `web/src/lib/components/app/motion.ts` animates big numbers once (600 ms, GSAP). knowledge/06 allows a single ≤600 ms reveal; knowledge/18 says "No number count-up loops". It is one-shot, so it fits 06, but it is the edge of the budget.
- **knowledge/18 describes a different product.** It talks about a GitHub repo statistics site ("Buildwatch rebuild", repos, commits). The real site tracks GTA VI PC port builds, scores and repo activity. Use its principles (honest stats, charts, motion), not its screen map.
- **Chaos mode (easter egg).** `web/src/lib/chaos.css` breaks every rule on purpose: raw neon hex colours, gradients, glows, rotated text and looping motion longer than 300 ms (stickers stop under reduced motion). It is scoped to `html.chaos`, which only Whiplash's fake Source button sets, so the normal site is untouched. Keep it out of everything else.
- **Code comments.** Upstream `AGENTS.md` says "no comments in source code"; that rule is for NCF's own Rust code and the site does not follow it (components carry short explanatory comments).
- **`components.json` says `baseColor: zinc`.** Harmless: the shadcn CLI would write zinc variables into `app.css`, which `tailwind.css` then overrides. If you run `shadcn-svelte add`, strip any `:root`/`.dark`/`@theme inline` blocks it adds to `app.css` (knowledge/15, Setup step 2) and restyle the new component per knowledge/16.

## Related

- [tokens-and-theming.md](tokens-and-theming.md)
- [ncf-mesh-reference.md](ncf-mesh-reference.md)
- [ui-patterns.md](ui-patterns.md)
- [../README.md](../README.md)
- [../architecture.md](../architecture.md)
- [../glossary.md](../glossary.md)
- [../frontend/README.md](../frontend/README.md)
- [../frontend/components.md](../frontend/components.md)
- [../frontend/motion.md](../frontend/motion.md)
- [../ops/brand-assets.md](../ops/brand-assets.md)
