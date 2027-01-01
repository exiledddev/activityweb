# Tokens and theming

> **Superseded on the Framework5 redesign.** This page describes the older NCF Mesh & Grain system, which the site no longer imports. For the current look read [README.md](README.md) (Framework5). Writing rules and layout lessons here still apply where they don't conflict.

Every design token the site uses (colour, space, layout, radius, shadow, type, motion), its CSS variable, its Tailwind v4 utility and shadcn-svelte alias, and how light/dark switching works.

> Read this when: you need the right variable or utility for a colour, size, radius, shadow, font size or duration; you are wiring a new shadcn-svelte component; or you are debugging something that looks wrong in one cast.

## Key files

| Path | What it does |
|---|---|
| `web/src/lib/ncf-mesh/ncf-tokens.css` | All raw tokens as CSS variables on `:root` (dark cast by default), plus the light cast under `prefers-color-scheme: light`, `[data-theme="light"], .light` and `[data-theme="dark"], .dark`. Generated upstream from `ncf.toml`; never hand-edit values. |
| `web/src/lib/ncf-mesh/tailwind.css` | Imports tokens and `mesh.css`; defines shadcn variables pointing at NCF roles; `@theme inline` block that turns roles into utilities; neutralises stock shadows; `dark:` custom variant; base layer. |
| `web/src/lib/ncf-mesh/mesh.css` | `.type-*` classes (size + weight + width + tracking), focus ring, reduced-motion kill switch, mesh classes. Reads tokens. |
| `web/src/lib/ncf-mesh/mesh.ts` | `MOTION` (durations and curves for JS), `reducedMotion()`, `coverFor` / `coverClass`. |
| `web/src/app.css` | Imports `tailwindcss`, `tw-animate-css`, `./lib/ncf-mesh/tailwind.css`; adds `site-container` and `site-page` utilities and site classes. |
| `web/src/routes/+layout.svelte` | `<ModeWatcher defaultMode="system" lightClassNames={['light']} darkClassNames={['dark']} />`. |
| `web/src/app.html` | `theme-color` meta tags per `prefers-color-scheme`. |
| `design/ncf-mesh/source/ncf.toml` | Upstream token source of truth (read only). Order of truth: `ncf.toml` > brief + concept > other docs (`RULES.md` intro). |
| `design/ncf-mesh/knowledge/02-colour.md`, `04-typography.md`, `05-space-shape-depth.md`, `06-motion.md` | Full tables with light/dark values and intended use. |

## How the layers stack

```
app.css
  @import "tailwindcss"
  @import "tw-animate-css"
  @import "./lib/ncf-mesh/tailwind.css"
        @import "./ncf-tokens.css"      raw tokens: --void, --panel, --signal, --r-lg, --m-150 ...
        @import "./mesh.css"            .type-*, .mesh-*, .grain, focus ring, reduced motion
        :root/.light/.dark { --background: var(--stage); --primary: var(--signal); ... }   shadcn names
        @theme inline { --color-panel: var(--panel); --radius-lg: 18px; ... }               Tailwind utilities
```

Three names can exist for one colour: the raw NCF token (`--panel`), the shadcn alias (`--card`), and the Tailwind utility (`bg-panel` or `bg-card`). Prefer the NCF utility in app code; the shadcn names exist so stock shadcn-svelte markup works.

## Colour tokens

Values are in `ncf-tokens.css`; light/dark values and use notes are in `design/ncf-mesh/knowledge/02-colour.md`. Every role below has a `--color-*` entry in `tailwind.css`, so `bg-*`, `text-*`, `border-*`, `ring-*`, `fill-*` etc. all work.

| Group | CSS variables | Tailwind utility examples | Use |
|---|---|---|---|
| Grounds and surfaces | `--void`, `--deep`, `--panel`, `--panel-2`, `--sunken`, `--stage`, `--titlebar`, `--side-bg`, `--toolbar-bg`, `--menu-bg`, `--field`, `--lane-bg` | `bg-void`, `bg-panel`, `bg-panel-2`, `bg-sunken`, `bg-stage`, `bg-titlebar`, `bg-toolbar-bg`, `bg-menu-bg`, `bg-field` | `void` page ground (set on `body`); `panel` tiles/cards; `sunken` tracks (progress, segmented control, kbd); `menu-bg` floating surfaces. In this site `AppShell` uses `bg-stage` for the page, `bg-titlebar` for the header, `bg-toolbar-bg` for the footer. |
| Lines | `--line`, `--line-strong`, `--control-line`, `--win-line` | `border-line`, `border-line-strong`, `border-control-line` | `line` every hairline; `line-strong` menu/dialog edges, secondary buttons, clickable-tile hover; `control-line` field outlines (3:1). |
| Text | `--text`, `--text-2`, `--text-3` | `text-text`, `text-text-2`, `text-text-3` | Primary, secondary, tertiary (captions, eyebrows, placeholders). |
| Accent (ink) | `--signal`, `--signal-hi`, `--signal-deep`, `--signal-soft`, `--signal-soft-hi`, `--ink` | `bg-signal`, `hover:bg-signal-deep`, `text-ink`, `text-signal-hi`, `bg-signal-soft` | Primary button fill and its hover; `ink` is the text on it; `signal-soft` selected item / focus halo / empty-state icon chip. |
| Selection and hover | `--hover`, `--nav-on`, `--nav-on-text`, `--seg-on`, `--switch-off` | `hover:bg-hover`, `bg-nav-on text-nav-on-text`, `bg-seg-on` | Hover fill; selected nav item/row (plus `shadow-[inset_0_0_0_1px_var(--line)]`); on segment. |
| Status | `--danger`, `--danger-hi`, `--danger-soft`, `--on-danger`, `--ok`, `--ok-text`, `--ok-soft`, `--warn`, `--info-soft`, `--info-text`, `--focus` | `bg-danger`, `text-danger-hi`, `bg-danger-soft`, `text-ok-text`, `bg-info-soft text-info-text`, `outline-focus` | Danger for destructive actions and errors; ok/warn for results only; focus ring violet. |
| Inverted overlays | `--tooltip`, `--tooltip-text`, `--toast-bg`, `--toast-text`, `--toast-ok`, `--scrim` | `bg-tooltip text-tooltip-text`, `bg-toast-bg text-toast-text`, `bg-scrim` | Tooltips and toasts are inverted (dark on light cast, light on dark cast). Scrim has no blur. |
| Tags, groups, avatars | `--tag-soft-1..3`, `--tag-text-1..3`, `--group-1..6`, `--avatar-1..4` | `bg-tag-soft-1 text-tag-text-1`, `bg-group-2`, `bg-avatar-3` | Tags for assigned categories only; group colours for user-coloured lanes; avatar fills. |
| Score segments (site-only, `app.css`) | `--score-1..5` | none | Fixed shades of the five `ScoreBar` segments, red (0-20) to green (80-100). `--score-1` = `--danger`, `--score-5` = `--ok`; 2-4 are `oklch()` red-orange, amber, yellow-green with a lighter set for dark and a deeper set for light. Defined in `web/src/app.css` with the same theme selectors as `ncf-tokens.css`. |
| Mesh | `--mesh-0..4`, `--cover-base-1..3`, `--cover-a-1..3`, `--cover-b-1..3`, `--mark-0..2` | none (deliberately no utilities) | Read only by the mesh classes in `mesh.css`. `--mesh-1` coral, `-2` violet, `-3` blue, `-4` pink, `-0` deep base. |
| Charts | `--chart-1..5` (defined in `tailwind.css`) | `bg-chart-1`, or `var(--chart-1)` in SVG | `chart-1` = `--mesh-3` blue, `chart-2` = `--mesh-2` violet, `chart-3` = `--mesh-4` pink, `chart-4` = `--mesh-1` coral, `chart-5` = `--group-5` green. Chart marks only. |
| Unused legacy | `--chrome*`, `--edge`, `--guide`, `--glass*`, `--wall-*`, `--glow`, `--wallpaper`, `--coral`, `--lilac`, `--sun`, `--sky`, `--mint`, `--rose`, `--bright-1..6`, `--paper*`, `--shadow-color`, `--shadow-soft-color` | none | Present because the token file is generated for all NCF products. Wallpaper and glow are transparent on Mesh. Not used by the site. |
| Aliases | `--bg` = `--void`, `--surface` = `--deep`, `--surface-2` = `--panel-2`, `--accent` = `--signal` (then overridden, see below), `--accent-hover`, `--link`, `--on-accent` | none | Upstream compatibility names. Avoid in app code. |

### shadcn-svelte variables

Defined in `tailwind.css` on `:root, .light, .dark, [data-theme="light"], [data-theme="dark"]` and exposed as `--color-*` in `@theme inline`:

| shadcn variable | Points at | Utility |
|---|---|---|
| `--background` / `--foreground` | `--stage` / `--text` | `bg-background`, `text-foreground` |
| `--card` / `--card-foreground` | `--panel` / `--text` | `bg-card` |
| `--popover` / `--popover-foreground` | `--menu-bg` / `--text` | `bg-popover` |
| `--primary` / `--primary-foreground` | `--signal` / `--ink` | `bg-primary text-primary-foreground` |
| `--secondary` / `--secondary-foreground` | `--panel` / `--text` | `bg-secondary` |
| `--muted` / `--muted-foreground` | `--sunken` / `--text-2` | `bg-muted`, `text-muted-foreground` |
| `--accent` / `--accent-foreground` | `--hover` / `--text` | `bg-accent` (a hover fill, NOT the brand accent) |
| `--destructive` / `--destructive-foreground` | `--danger` / `--on-danger` | `bg-destructive` |
| `--border` / `--input` / `--ring` | `--line` / `--control-line` / `--focus` | `border-border`, `border-input`, `ring-ring` |
| `--sidebar*` | `--side-bg`, `--text-2`, `--signal`, `--ink`, `--nav-on`, `--nav-on-text`, `--line`, `--focus` | `bg-sidebar` etc. (no Sidebar component is installed) |
| `--radius` | `10px` | used by stock shadcn radius math |
| `--chart-1..5` | see Charts row above | `bg-chart-1` |

## Space and layout tokens

| Group | Variables | Values |
|---|---|---|
| Spacing grid | `--s-1`, `--s-2`, `--s-3`, `--s-4`, `--s-6`, `--s-8`, `--s-12`, `--s-16`, `--s-24`, `--s-32` | 4, 8, 12, 16, 24, 32, 48, 64, 96, 128 px |
| Layout (`--l-*`) | `--l-control-h` 38, `--l-control-sm-h` 32, `--l-control-lg-h` 46, `--l-tile-pad` 22, `--l-tile-gap` 10, `--l-grid-gap` 18, `--l-hero-pad` 34, `--l-hero-min` 250, `--l-home-pad` 28, `--l-dialog-w` 680, `--l-dialog-sm-w` 420, `--l-dialog-pad` 20, `--l-palette-w` 620, `--l-menu-w` 230, `--l-menu-item-h` 34, `--l-row-pad` 10, `--l-search-h` 34, `--l-search-w` 380, `--l-inspector-w` 300, `--l-inspector-hide-below` 1080, `--l-side-w` 232, `--l-titlebar-h` 52, `--l-status-h` 38, `--l-mark` 22, `--l-mark-radius` 7, others | px; full list in `ncf-tokens.css` |
| Grid | `--gutter` (20, 40 at ≥768px), `--columns` 6, `--vp-wide` 1440 | upstream web grid; not used by the site |
| Focus | `--focus-ring` 2px, `--focus-offset` 2px | used by the global `:focus-visible` rule in `mesh.css` |

Tailwind's own spacing utilities (`p-4`, `gap-2.5`) are allowed because they sit on the 4px grid (R-011). Arbitrary values (`p-[22px]`, `h-[38px]`) are allowed only when the value is an NCF token.

Site-only layout utilities in `web/src/app.css`:
- `site-container`: `max-width: 1120px`, centred, `padding-inline` 16px (28px at ≥760px).
- `site-page`: flex column, `gap: 18px`, `padding-block` 40/64px (56/88px at ≥760px).

Breakpoints added in `tailwind.css`: `phone:` = ≥760px, `inspector:` = ≥1080px (on top of Tailwind's `sm/md/lg/xl`). The site uses `phone:` heavily as its main mobile/desktop switch.

## Radius tokens

| Token | Value | Tailwind | Elements |
|---|---|---|---|
| `--r-xs` | 8 | `rounded-xs` | Nav items, menu and palette items, tooltips, covers |
| `--r-sm` | 10 | `rounded-sm` | Buttons, inputs, selects, icon buttons |
| `--r` | 12 | `rounded-md` | Segmented control (inner 9), menus, rows, toasts, empty state |
| `--r-lg` | 18 | `rounded-lg` | Tiles/cards, sections, hero |
| `--r-xl` | 22 | `rounded-xl` | Dialogs, command palette |
| `--r-pill` | 999 | `rounded-pill` (also `rounded-full`) | Chips, switches, progress, avatars |
| fixed | 6 / 7 / 14 | `rounded-[6px]` / `rounded-[7px]` / `rounded-[14px]` | Tags and kbd / mark and marker / 44 to 46px icon chips |

`rounded-2xl`, `rounded-3xl`, `rounded-4xl` are clamped to 22px in `@theme inline`. Note Tailwind names are shifted from the token names: `rounded-md` is `--r` (12), `rounded-lg` is `--r-lg` (18).

## Shadow / depth tokens

| Token | Tailwind | Use |
|---|---|---|
| `--shadow-rest` | `shadow-ncf-rest` | Rarely; removed from cards. |
| `--shadow-float` | `shadow-ncf-float` (also `shadow-md`, `shadow-lg`) | Menus, popovers, select content, toasts. |
| `--shadow` (lift) | `shadow-ncf-lift` (also `shadow-xl`, `shadow-2xl`); `--ncf-lift` alias in `tailwind.css` | Dialogs, command palette. |
| `--shadow-win` | `shadow-ncf-win` | Window frame; not used on the web. |
| `--shadow-btn` | `shadow-ncf-btn` | Primary button only. |
| `--shadow-seg` | `shadow-ncf-seg` | On segment of a segmented control. |
| `--shadow-page` | `shadow-ncf-page` | A document page; not used. |
| `--edge-shadow` | none | Transparent on Mesh. |

`shadow-2xs`, `shadow-xs`, `shadow-sm` draw nothing (`0 0 #0000`) so stock shadcn components stay flat. Shadow values differ per cast (see `knowledge/05`).

## Type tokens

Raw rows in `ncf-tokens.css`: `--type-<role>-size`, `-line`, `-weight`, `-width`, `-tracking` for roles `hero`, `title`, `number`, `tile-title`, `dialog`, `section`, `heading`, `lane`, `body`, `button`, `button-sm`, `button-lg`, `menu`, `label`, `chip`, `caption`, `eyebrow`, `group`, `tag`, `kbd`. Also cut tokens (`--display-weight/-stretch/-tracking`, `--heading-*`, `--ui-*`, `--body-*`, `--hud-*`), font stacks (`--display`, `--font`, `--mono`, all Mona Sans) and an older modular scale (`--t-body`, `--t-meta`, `--t-sec`, `--t-1..5`) that the site does not use.

| Role | Size / line | Weight | Width | Tracking | CSS class (`mesh.css`) | Tailwind size |
|---|---|---|---|---|---|---|
| hero | 46 / 1.1 | 700 | 112% | -0.035em | `.type-hero` | `text-hero` |
| title | 34 / 1.1 | 700 | 115% | -0.02em | `.type-title` | `text-title` |
| number | 40 / 1 | 700 | 112% | -0.04em | `.type-number` | `text-number` |
| tile-title | 24 / 1.2 | 700 | 108% | 0 | `.type-tile-title` | `text-tile-title` |
| dialog | 18 / 1.2 | 700 | 108% | 0 | `.type-dialog` | `text-dialog` |
| section | 17 / 1.2 | 700 | 108% | 0 | `.type-section` | `text-section` |
| heading | 16 / 1.2 | 700 | 108% | 0 | `.type-heading` | `text-heading` |
| lane | 14 / 1.2 | 700 | 108% | 0 | `.type-lane` | none |
| body | 14 / 1.5 | 400 | 100% | 0 | `.type-body` | `text-body` |
| label | 13 / 1.3 | 600 | 100% | 0 | `.type-label` (adds `text-2`) | `text-label` |
| chip | 12 / 1.2 | 600 | 100% | 0 | none | `text-chip` |
| caption | 12 / 1.4 | 400 | 100% | 0 | `.type-caption` (adds `text-3`) | `text-caption` |
| eyebrow | 12 / 1.2 | 600 | 100% | +0.04em, uppercase | `.type-eyebrow` (adds `text-3`, `margin: 0`) | none |
| group | 11 / 1.2 | 600 | 100% | +0.06em, uppercase | `.type-group` (adds `text-3`) | none |
| tag / kbd | 11 | 600 / 500 | 100% | 0 | `kbd`, `.kbd` | `text-micro` (11 / 1.2) |

Prefer the `.type-*` classes for display and heading roles: the Tailwind `text-*` sizes set only size and line height, not `font-stretch` or tracking. Fonts in `@theme inline`: `font-sans`, `font-display` and `font-mono` all resolve to Mona Sans (so `font-mono` never gives a mono face). `body` in `mesh.css` sets 14px/1.5, weight 400, `tabular-nums`, `font-optical-sizing: none`.

## Motion tokens

| CSS variable | Value | `MOTION` key (`mesh.ts`) | Tailwind |
|---|---|---|---|
| `--m-100` | 100ms | `fast` | `duration-100` |
| `--m-150` | 150ms | `quick`, `hover` | `duration-150` (also the default transition duration) |
| `--m-200` | 200ms | `base` | `duration-200` |
| `--m-300` | 300ms | `slow` | `duration-300` |
| `--m-press` | 100ms | `press` | `active:translate-y-px` with `duration-100` |
| `--m-toast-in` / `--m-toast-out` | 200 / 300ms | `toastIn` / `toastOut` | |
| `--m-spin` | 800ms | `spin` | used by `.spin` |
| `--m-blink` | 1100ms | `blink` | caret |
| `--ease-out` | `cubic-bezier(0.16, 1, 0.3, 1)` | `easeOut` (array), `easeOutCss` | `ease-ncf-out` (also the default timing function) |
| `--ease-in` | `cubic-bezier(0.7, 0, 0.84, 0)` | `easeIn`, `easeInCss` | `ease-ncf-in` |

`reducedMotion()` in `mesh.ts` returns true under `prefers-reduced-motion: reduce`; `mesh.css` also forces `animation: none` and `transition: none` globally in that case. The site's JS motion helpers (`reveal`, `countUp`) live in `web/src/lib/components/app/motion.ts`; see [../frontend/motion.md](../frontend/motion.md).

## Light and dark switching

1. **Default with no JS:** `:root` in `ncf-tokens.css` holds the dark cast (`color-scheme: dark`). A `@media (prefers-color-scheme: light)` block applies the light cast to `:root:not([data-theme]):not(.dark):not(.light)`.
2. **Forced cast:** `[data-theme="light"], .light` and `[data-theme="dark"], .dark` each carry a full copy of the cast's colour and shadow tokens. They work on any element, not just `<html>` (for example `CreatorNews.svelte` sets `data-theme` on an embed).
3. **mode-watcher:** `web/src/routes/+layout.svelte` renders `<ModeWatcher defaultMode="system" lightClassNames={['light']} darkClassNames={['dark']} />`. It writes `.light` or `.dark` on `<html>` from the stored choice or the system preference, and persists the choice in `localStorage`.
4. **Changing mode:** call `setMode('light' | 'dark' | 'system')` from `mode-watcher`. Read the current cast with `mode.current`. Used in `AppShell.svelte` (sun/moon toggle) and `CommandPalette.svelte` (three commands). `ui/sonner/sonner.svelte` passes `theme={mode.current}` to svelte-sonner.
5. **Tailwind `dark:` variant:** redefined in `tailwind.css` as `@custom-variant dark (&:where(.dark, .dark *, [data-theme="dark"], [data-theme="dark"] *));`. It does not fire for "system dark with no class", but mode-watcher always sets a class once hydrated. You should rarely need `dark:` at all: tokens already switch.
6. **shadcn variables:** set on `:root, .light, .dark, [data-theme=...]` so they re-resolve inside a forced-cast subtree.
7. **Browser chrome:** `web/src/app.html` sets `theme-color` `#F4F4F5` / `#09090B` by `prefers-color-scheme` (not by the chosen mode).
8. **Always dark:** `.mesh-hero` text is hard-coded `#FAFAFA` (with `.hero-eyebrow` 75%, `.hero-body` 86%, `.hero-primary`, `.hero-secondary` fixed fills) because the hero is dark in both casts.

## How to change tokens

- **Do not edit values in `ncf-tokens.css`** (or in `design/ncf-mesh/`). They are generated upstream from `ncf.toml` and checked for WCAG contrast there. If an upstream NCF release changes tokens, copy the new `web/` kit from `design/ncf-mesh/web/` into `web/src/lib/ncf-mesh/` (after the vendored copy is refreshed by whoever owns it) and keep the `.light` / `.dark` selector change.
- **Exposing an existing token as a Tailwind utility:** add `--color-<name>: var(--<name>);` (or `--radius-*`, `--shadow-ncf-*`, `--text-*`) to the `@theme inline` block in `tailwind.css`. Note `tailwind.css` is a copy of the vendored kit; record the divergence.
- **A site-only value:** add a variable or `@utility` in `web/src/app.css`, built from existing tokens where possible, and use it from there. Never inline a hex in a component (R-014).
- **New theme toggle UI:** use `setMode` from `mode-watcher`; do not toggle classes by hand.
- **Check:** `cd web && pnpm build`, then view the page in both casts (toggle in the header, or emulate `prefers-color-scheme` in devtools) and run the token grep from [ui-patterns.md](ui-patterns.md#accessibility-and-done-checklist).

## Gotchas / known inconsistencies

- `--accent` means two things: `ncf-tokens.css` sets it to `--signal` (ink); `tailwind.css` re-points it to `--hover` for shadcn. In app code the brand accent is always `--signal` / `bg-signal` / `bg-primary`.
- Tailwind radius names are offset from token names (`rounded-md` = `--r` 12px, `rounded-lg` = `--r-lg` 18px). `rounded-full` is not clamped and equals pill.
- `knowledge/02-colour.md` says the mesh tokens are read only by `mesh.css`. In practice `tailwind.css` (`--chart-*`), `app.css` (`.wordmark-vi`, `.mesh-section`, `.race-item`) and `LogoMark.svelte` also read `--mesh-*`.
- `progressColor()` in `web/src/lib/format.ts` produces `oklch()` colours outside the token set (see [README.md](README.md#gotchas--known-inconsistencies)).
- `--gutter`, `--columns`, `--t-*` and the legacy colour groups are in the token file but unused.

## Related

- [README.md](README.md)
- [ncf-mesh-reference.md](ncf-mesh-reference.md)
- [ui-patterns.md](ui-patterns.md)
- [../frontend/README.md](../frontend/README.md)
- [../frontend/components.md](../frontend/components.md)
- [../frontend/motion.md](../frontend/motion.md)
- [../glossary.md](../glossary.md)
