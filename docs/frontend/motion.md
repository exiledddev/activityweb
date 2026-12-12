# Front-end motion

How the front end animates: one Motion-based page-load reveal, one GSAP number count-up, CSS transitions and tw-animate-css for overlays, and how `prefers-reduced-motion` turns it all off.

> Read this when: you are adding or changing any animation, transition or live-updating figure.

## Key files

| Path | What it does |
|---|---|
| `web/src/lib/components/app/motion.ts` | `reveal` (Motion) and `countUp` (GSAP) Svelte actions. The only JS animation code. |
| `web/src/lib/ncf-mesh/mesh.ts` | `MOTION` duration/easing constants and `reducedMotion()`. |
| `web/src/lib/ncf-mesh/mesh.css` | Global `@media (prefers-reduced-motion: reduce)` kill switch; `.spin` spinner keyframes. |
| `web/src/lib/ncf-mesh/tailwind.css` | `--ease-ncf-out`, `--ease-ncf-in`, default transition 150 ms with ease-out. |
| `web/src/lib/ncf-mesh/ncf-tokens.css` | `--m-100` ... `--m-spin` duration tokens. |
| `design/ncf-mesh/knowledge/06-motion.md` | The motion rules (source of truth). |

## The rules in one paragraph

From `design/ncf-mesh/knowledge/06-motion.md` and the header comment of `motion.ts`: animate only `opacity` and `transform`; ease-out `cubic-bezier(0.16, 1, 0.3, 1)` for arrivals; 100–300 ms for interactions; one page-load reveal of at most 600 ms; nothing loops (except a busy spinner); the mesh never moves; `prefers-reduced-motion: reduce` turns everything off. Live data updates swap in place with no animation (comment in `routes/+layout.svelte`, citing knowledge/18). Details and rationale: [../design/README.md](../design/README.md) and [../design/ui-patterns.md](../design/ui-patterns.md).

## motion.ts

### `reveal(node)` (Motion)

```ts
export function reveal(node: HTMLElement)
```

- Svelte action, used as `<div use:reveal class="site-container ...">` on each page's wrapper.
- On mount, if `reducedMotion()` is false, finds all descendants with `[data-reveal]` and runs `animate(items, { opacity: [0, 1], transform: ['translateY(8px)', 'translateY(0)'] }, { duration: MOTION.slow / 1000, ease: [...MOTION.easeOut], delay: stagger(each) })` from `motion`.
- `each = Math.min(0.04, 0.3 / Math.min(items.length, 8))` seconds, so the stagger plus the 300 ms duration stays near the 600 ms cap. With more than 8 items the stagger is computed for 8, but every item still gets a delay (`stagger` applies to all of them), so long lists can run past 600 ms.
- Runs once, when the wrapper mounts. Elements added later (after a fetch, a tab switch, "Load older activity") are not animated. No destroy/update.

Pages using it: `/`, `/builds`, `/builds/[id]`, `/activity`, `/compare`, `/estimate`, `/method`.

Elements with `data-reveal` (inside those pages): `PageHeader`, `BuildRow`, `EventRow`, `CreatorNews` sections, `DiscordBanner`, most `Card.Root`s and section headings in the route files.

### `countUp(node, value)` (GSAP)

```ts
export function countUp(node: HTMLElement, value: number | null)
```

- Svelte action for big stat figures: `<span class="type-number" use:countUp={v}>{v ?? '–'}</span>`.
- Skips when `value === null` or reduced motion. Otherwise sets `aria-label` to the real value (screen readers get the final number) and tweens `{ v: 0 }` to `value` with `gsap.to(..., { duration: 0.6, ease: 'power3.out' })`, writing `Math.round(v)` into `node.textContent` on each update.
- Returns `{ destroy }` that kills the tween. No `update` handler.

Used on: the home page "Leading the race" score and the two best-verified scores (`routes/+page.svelte`), and the score on `/builds/[id]` Overview.

## Other animation in components

| Where | What | Mechanism |
|---|---|---|
| ui `button` | Framework5 `.f5-btn`: on hover the icon circle brightens and its glyph scales up in place; on a button with an icon the hover colour sweeps across the pill from the icon's side (right to left for `--icon-end`), ease-out; press scales down. Reduced motion: no scale, fill appears at once | Vendored `framework5.css` (`--f5-sweep` on the carved `::before`) |
| ui `dialog` content / overlay | Fade + zoom from 97% in 200 ms; fade out 150 ms | tw-animate-css (`animate-in fade-in-0 zoom-in-[0.97]`) via bits-ui `data-state` |
| ui `tooltip`, `select` content | Fade in 200 ms | tw-animate-css |
| ui `tabs` trigger, nav links, rows, cards with `href`, `race-item` | Hover colour/border fades, 150 ms | Tailwind `transition-colors` / CSS in `app.css` |
| ui `sonner` | Toast enter/leave | svelte-sonner defaults (no toasts are currently raised) |
| `OverallProgress` | Build icon rises 2px on hover (`group-hover:-translate-y-0.5`) | Tailwind transition |
| `/activity` "Load older" button | `.spin` spinner while loading | `mesh.css` `ncf-spin` keyframes, `--m-spin` (800 ms) |
| `CreatorNews` loading | Skeleton cards with `animate-pulse` | Tailwind animation (a loop) |
| `SinceRelease` | Timer digits change every second | `setInterval`, no transition |
| `AppShell` footer | Sync text re-computed every 30 s | `setInterval`, no transition |
| `LineChart` | Hover crosshair/tooltip follows pointer | no transition |

No component uses Svelte `transition:`, `in:`, `out:` or `animate:` directives.

## Reduced motion

Two layers:
1. **CSS**: `mesh.css` has `@media (prefers-reduced-motion: reduce) { *, *::before, *::after { animation: none !important; transition: none !important; scroll-behavior: auto !important; } }`. This covers Tailwind transitions, tw-animate-css overlays, `.spin` and `animate-pulse`.
2. **JS**: `reveal` and `countUp` call `reducedMotion()` (`window.matchMedia('(prefers-reduced-motion: reduce)').matches`) and do nothing when it is true, so content is shown at its final state.

The check is made when the action runs; changing the OS setting mid-visit applies to the next page mount. Interval-driven text updates (release timer, sync text) are not motion and still run.

## How to add animation

1. Prefer CSS: Tailwind `transition-colors` / `transition-[opacity,transform]` with the default 150 ms and `ease-ncf-out`. Reduced motion is then handled for you.
2. For a page-load entrance, add `data-reveal` to the element; do not write a new entrance animation. The page wrapper must have `use:reveal`.
3. If you need JS animation, add an action in `web/src/lib/components/app/motion.ts`: start with `if (reducedMotion()) return;`, use `MOTION` constants from `#lib/ncf-mesh/mesh.js`, animate only `opacity`/`transform`, keep it under 300 ms (600 ms for one-off reveals), return `{ destroy }` that stops it, and add `update` if the input can change.
4. Use `motion` (`animate`, `stagger`) for element animations and `gsap` only where you need tweened values. Both are already dependencies; do not add another library.
5. Test with the OS "reduce motion" setting on and off.

## Gotchas / known inconsistencies

- `countUp` overwrites `node.textContent`, which replaces the text node Svelte rendered inside the element. When the 60 s `invalidate('app:overview')` refresh (or navigating between builds on the same route) changes the value, Svelte updates its detached text node and the visible number likely stays at the old value. Under reduced motion the action is skipped and updates work. Not fixed; worth verifying in the browser before relying on live updates of these figures.
- `countUp` has no `update`, so a new value is never re-animated either.
- `reveal` runs only on mount. Navigating from `/builds/a` to `/builds/b` reuses the page component, so the second build does not re-reveal.
- `animate-pulse` in `CreatorNews` and the per-second `SinceRelease` timer conflict with "nothing loops".
- The `OverallProgress` hover lift contradicts knowledge/06 "Cards have no shadow, so nothing lifts" (it is an icon, not a card, so this may be intended).

## Related

- [README.md](README.md), [routes.md](routes.md), [components.md](components.md), [data-and-state.md](data-and-state.md)
- [../design/README.md](../design/README.md), [../design/ui-patterns.md](../design/ui-patterns.md), [../design/tokens-and-theming.md](../design/tokens-and-theming.md), [../design/ncf-mesh-reference.md](../design/ncf-mesh-reference.md)
