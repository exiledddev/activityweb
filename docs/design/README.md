# Design system (Framework5)

The site's look is NativeCompute's **Framework5** (F5), installed from npm (`framework5`, imported in `web/src/app.css`) and bridged to the existing Tailwind/shadcn-svelte code. This page holds the rules to follow before you change any UI.

> Read this when: you are about to add or change anything visual in `web/` (a component, a page, a colour, a font, an animation, a piece of interface copy), or you need to know where a design rule comes from.

> History: until the `concept/framework5` redesign the site used NCF "Mesh & Grain" (`design/ncf-mesh/`, `web/src/lib/ncf-mesh/`). Those files are still in the repo, untouched and no longer imported. [tokens-and-theming.md](tokens-and-theming.md), [ui-patterns.md](ui-patterns.md) and [ncf-mesh-reference.md](ncf-mesh-reference.md) describe that older system; where they disagree with this page, this page wins.

## Key files

| Path | What it does |
|---|---|
| `framework5` (npm, `web/package.json`) | The Framework5 bundle `framework5/css` (tokens `--f5-*`, every `.f5-*` component) and its self-hosted fonts (Urbanist, Questrial, Numans, Material Symbols Rounded). Plus `framework5/components/shape.min.js`, the shape() polyfill, imported in `+layout.svelte`. Do not patch it; see `web/src/lib/framework5/README.md` to update. |
| `web/src/lib/framework5/tailwind.css` | Bridge: maps the old role variables (`--panel`, `--text-2`, `--signal`, `--line`, chart and tag colours, shadcn variables) onto F5 tokens and exposes them as Tailwind v4 utilities (`bg-panel`, `text-text-2`, `rounded-lg`...). Also sets the Tailwind breakpoints (all in px) to F5's: `sm` 481, `md`/`phone` 641, `lg`/`inspector` 1025, `xl` 1281. |
| `web/src/lib/framework5/site.css` | Site-only classes: `site-container`, `site-page`, `.wordmark`, `.type-*` roles on the F5 scale, `.race-item`, `.mesh-bar` (now an F5 progress track), `.mesh-empty-icon`, `.spin`. |
| `web/src/app.css` | Entry stylesheet. Declares the cascade layers `theme, base, f5, components, utilities` (F5 sits under Tailwind utilities, so utility classes win), imports Tailwind, `tw-animate-css`, Framework5 and the bridge, and keeps `--score-1..5`. |
| `web/src/app.html` | `<html data-f5-accent="pink" class="dark">` (pink is the default; an inline script swaps in the visitor's saved accent before first paint, see `AccentSwitcher`), `<body class="f5-page" data-f5-bg="waves">` (Framework5 background preset; fainter on phones via `site.css`). |
| `web/src/lib/components/app/Icon.svelte` | `<Icon name="home" size={20} />`: a Material Symbols Rounded glyph (`.f5-icon`). Replaces Lucide. |

Framework5's JavaScript is **not** loaded: bits-ui already drives tabs, dialogs, selects and menus, and F5's delegated handlers would fight it. Only F5's CSS classes are used.

## What the look is, in one paragraph

Dark only (`#0F0F11` page, lighter gray surfaces, near-white text). Content sits in **widgets**: a surface-1 shell (radius 32) with an 8px gap around a darker inset body (radius 24), so every nested corner is concentric (inner radius = outer radius − gap). Buttons are pills with a separate **carved icon circle**. One accent per page (pink by default, `data-f5-accent="pink"`; visitors can pick one of 12 in the top row's accent menu) for the primary action and for selected states (current navbar item, selected tab, selected segment, sorted column). Anything coloured is opaque; only the neutral navbar glass is translucent. Type is Urbanist (headings, body), Questrial (small UI text, `font-ui`), Numans (eyebrows). The site is **headless**: no top bar. The floating glass navbar at the bottom is the only navigation; the top row holds only the logo (left) and the language and accent switchers plus breadcrumbs (right).

## Non-negotiable rules for any UI change

- **Use F5 classes first**: `.f5-widget` (via `Card`), `.f5-btn` (via `Button`), `.f5-tabs`/`.f5-tab`, `.f5-segmented`, `.f5-chip`, `.f5-badge`, `.f5-stat`, `.f5-alert`, `.f5-errorstate` (via `EmptyState`), `.f5-modal` (via `Dialog`), `.f5-table`, `.f5-input`, `.f5-navbar`, `.f5-crumbs`. The full list is in Framework5's `docs/guide/quick-reference.md`.
- **Colours only from tokens/utilities** (`var(--f5-*)`, `bg-panel`, `text-text-2`, `border-line`). No hex, no Tailwind palette colours. The accent is `var(--f5-accent)` / `bg-signal`; never add a second accent colour or hard-code pink, since visitors can change it. Framework5 ships 5 accents; the other 7 (red, purple, violet, cyan, teal, green, white) and the picker's `--site-swatch-*` values live in `framework5/site.css`.
- **Opaque colour**: tints are colour mixed into an opaque surface, never `opacity` or alpha on a coloured fill.
- **Concentric corners**: a child inside a padded parent uses `radius = parent radius − padding`. Inside a widget body that is `var(--f5-child-r)` (16px in a `tight` card, 0 when flush).
- **No top bar, ever.** New page actions go in the page body or the navbar, not in a sticky header.
- **Space to breathe**: keep F5's spacing (`--f5-space-*`); don't squeeze text against borders or pad things out to fill width.
- **Icons**: `Icon` with a Material Symbols name. No inline SVG icon sets (brand marks in `brand/VendorIcon.svelte` and the Discord mark are the exceptions).
- **Framework5 credit stays.** F5's pill is turned off with `data-f5-credit="off"` in `app.html` (it is a CSS pseudo-element and cannot be a link); `AppShell.svelte` shows a secondary `Button` (`icon="open_in_new"`, `iconEnd`) labelled `shell.builtOn` ("Built on Framework5", with "Framework5" swapped for F5's logo + wordmark from `--f5-credit-logo`, `.credit-logo` in `site.css`) at the top of every page, opening https://nativecompute.net/framework5 in a new tab.
- **Motion**: F5's durations (100–300 ms, ease-out); everything respects `prefers-reduced-motion`.
- **Sentence case**, tabular figures, CSS truncation (unchanged from before).

## Related

- `web/src/lib/framework5/README.md` (vendoring and updating F5)
- [../frontend/components.md](../frontend/components.md) (Card, Button, Icon, EmptyState APIs)
- NativeCompute/Framework5: `docs/guide/` (principles, quick reference, laws of UX)
