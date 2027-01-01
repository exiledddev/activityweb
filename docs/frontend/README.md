# Front end (web/)

The actiVIty front end: a client-only SvelteKit 3 + Svelte 5 (runes) + Tailwind CSS v4 + shadcn-svelte (bits-ui) app that builds to static files served by the Rust server.

> Read this when: you are about to touch anything in `web/`, need the build/dev commands, or want to know how a page gets its data.

## Key files

| Path | What it does |
|---|---|
| `web/package.json` | Scripts, dependencies, and the `#lib` / `#lib/*` subpath import aliases. |
| `web/vite.config.ts` | Vite config **and** the SvelteKit config (adapter, router, `appDir`, runes). There is no `svelte.config.js`. |
| `web/tsconfig.json` | Extends `$app/tsconfig`, `strict: true`, includes `src` and `vite.config.ts`. |
| `web/components.json` | shadcn-svelte CLI config (zinc base, aliases under `#lib`). |
| `web/src/app.html` | HTML shell: meta tags, theme-color, favicon, `data-sveltekit-preload-data="hover"`, and the default link-preview block between `<!-- og:start` and `<!-- og:end -->` that `server/src/og.rs` rewrites per route. Keep those markers and the literal `<title>actiVIty</title>`. |
| `web/src/app.css` | Tailwind entry: imports `tailwindcss`, `tw-animate-css`, `lib/ncf-mesh/tailwind.css`; adds site utilities and page-level classes. |
| `web/src/app.d.ts` | Declares the global `__PREVIEW__: boolean`. |
| `web/src/routes/+layout.ts` | Root loader: fetches `/api/overview` for every page; re-exports page options. |
| `web/src/routes/+layout.svelte` | Mounts CSS, Urbanist font preload, tooltip provider, `AppShell`, `Toaster`, 60 s live refresh, preview link rewriting. |
| `web/src/lib/page-options.ts` / `page-options.preview.ts` | `ssr = false`, `prerender = false` (normal build) vs. empty module (preview build). |
| `web/src/lib/api.ts` | API types and the single `api()` fetch helper. |
| `web/src/lib/i18n/` | UI text: `locales/<code>.json` message files, `t()`, the `i18n` language state. See [i18n.md](i18n.md). |
| `web/src/lib/components/app/` | App-specific components (see [components.md](components.md)). |
| `web/src/lib/components/ui/` | shadcn-svelte primitives, restyled to NCF Mesh. |
| `web/src/lib/ncf-mesh/` | Copy of the design kit (`design/ncf-mesh/web/`): tokens, Tailwind mapping, `mesh.ts`, fonts. See the design docs. |
| `web/scripts/build-preview.sh` | Builds the self-contained hash-routed preview with a JSON snapshot of the API. |

## Stack and versions

Versions are the ranges in `web/package.json`, with the resolved version from `web/pnpm-lock.yaml` where it differs.

| Package | Range (locked) | Role |
|---|---|---|
| `@sveltejs/kit` | ^3.2.0 (3.5.0) | Framework, routing, loaders. |
| `svelte` | ^5.57.3 (5.60.2) | Components; runes mode forced on for app code. |
| `@sveltejs/adapter-static` | ^4.0.1 | Static output (SPA fallback `index.html`). |
| `@sveltejs/vite-plugin-svelte` | ^7.3.1 (7.3.3) | Svelte Vite plugin. |
| `vite` | ^8.3.8 (8.4.1) | Dev server and bundler. |
| `typescript` | ^6.0.3 | Type checking. |
| `svelte-check` | ^4.7.8 (4.7.9) | `pnpm check`. |
| `tailwindcss`, `@tailwindcss/vite` | ^4.3.5 | Styling (CSS-first config, no `tailwind.config.js`). |
| `tw-animate-css` | ^1.4.0 | `animate-in` / `fade-in-0` etc. used by dialogs, tooltips, selects. |
| `bits-ui` | ^2.24.0 | Headless primitives behind shadcn-svelte. |
| `tailwind-variants`, `tailwind-merge`, `clsx` | ^4.1.0, ^3.7.3, ^2.1.1 | `tv()` variants and `cn()`. |
| `svelte-sonner` | ^1.2.3 | Toaster (mounted, currently unused). |
| Material Symbols Rounded | font from the `framework5` package | Icons via `Icon.svelte` (`<Icon name="home" />`), from `framework5/fonts/`. |
| `motion` | ^15.0.1 | Page-load reveal (`dependencies`). |
| `gsap` | ^3.15.1 | Number count-up (`dependencies`). |

Everything except `motion` and `gsap` is a `devDependency` (the output is static, so the split has no runtime effect). `.npmrc` sets `engine-strict=true`. The lockfile is pnpm.

## SvelteKit setup

All Kit options live inside `sveltekit({...})` in `web/vite.config.ts`:

| Option | Normal build | Preview build (`PREVIEW=1`) |
|---|---|---|
| `adapter` | `adapter({ fallback: 'index.html' })` → `web/build/` | `adapter({ pages: 'build-preview', assets: 'build-preview', fallback: undefined })` |
| `router.type` | `pathname` | `hash` (`#/builds/x`) |
| `appDir` | `_app` | `app` (the preview host reserves `_` names) |
| `paths.relative` | `true` | `true` |
| `compilerOptions.runes` | `true` for every file not in `node_modules` | same |
| `resolve.alias` | none | `#lib/page-options.js` → `src/lib/page-options.preview.ts` |
| `define.__PREVIEW__` | `false` | `true` |

Dev server: `server.proxy` sends `/api` to `http://127.0.0.1:8080` (the Rust server).

Page options: `web/src/routes/+layout.ts` does `export * from '#lib/page-options.js'`. In the normal build that is `ssr = false; prerender = false` (a pure SPA; the server falls back to `index.html` for unknown paths). In the preview build the alias swaps in an empty module because SvelteKit refuses page options with the hash router (it is always client-only). No route sets its own page options.

Import alias: code imports `#lib/...` (Node subpath imports in `package.json`: `"#lib/*": "./src/lib/*"`), not `$lib`. Imports use the `.js` extension for `.ts` files (`#lib/api.js`), except the two `./nav` imports inside `components/app/`.

## Directory map

```
web/
  package.json, pnpm-lock.yaml, vite.config.ts, tsconfig.json, components.json, .npmrc
  scripts/build-preview.sh      preview build + API snapshot (see docs/ops/preview-build.md)
  static/                       favicon.svg, robots.txt (allow all)
  src/
    app.html, app.css, app.d.ts
    routes/                     pages (see routes.md)
      +layout.ts, +layout.svelte, +error.svelte, +page.svelte
      builds/+page.svelte, builds/[id]/+page.{ts,svelte}
      activity/, compare/, estimate/, method/   each +page.ts + +page.svelte
    lib/
      api.ts                    API types + api() fetch helper
      estimator.ts              client-side hardware estimate
      format.ts                 number/date/label formatters, build links/icons
      i18n/                     t(), language state, Rich.svelte, locales/<code>.json messages
      nav.ts                    navigate(): goto() or hash in preview
      prefs.svelte.ts           visitor prefs (race list layout) in localStorage
      utils.ts                  cn() and shadcn helper types
      page-options.ts, page-options.preview.ts
      components/app/           app components, nav.ts (menu data), motion.ts
      components/app/brand/     VendorIcon.svelte
      components/ui/            shadcn-svelte primitives (restyled)
      ncf-mesh/                 design kit copy: tokens, mesh.css, tailwind.css, mesh.ts, fonts
```

## How data flows from the API to pages

1. `web/src/routes/+layout.ts` `load` calls `depends('app:overview')` and `api<Overview>(fetch, '/overview')`. It returns `{ overview, overviewError }`; on failure `overview` is `null` (it does not throw).
2. `+layout.svelte` calls `invalidate('app:overview')` every 60 s, so the overview (and anything derived from `data.overview`) refreshes in place.
3. Every page receives `data.overview` through layout data. Home (`/`) and `/builds` have no `+page.ts` and use only the overview. `/compare` reads it via `await parent()` to pick default builds.
4. Pages that need more have a `+page.ts` that calls `api()` with the `fetch` SvelteKit passes in: `/activity`, `/builds/[id]`, `/compare`, `/estimate`, `/method`. Most catch errors and return `{ ..., error }`; `/builds/[id]` throws `error(status)` so `+error.svelte` renders.
5. A few components fetch on their own in `onMount`: `CreatorNews` (`/news`), `DiscordBanner` (`/discord`). `/builds` fetches `/builds?removed=true` on demand, and `/activity` fetches older pages with `before=`.
6. In the preview build, `api()` reads `./data/*.json` instead of `/api/*` (see [data-and-state.md](data-and-state.md)).

Full per-route detail: [routes.md](routes.md). API shapes: [data-and-state.md](data-and-state.md) and [../backend/api.md](../backend/api.md).

## Dev commands

Run in `web/`:

| Command | What it does |
|---|---|
| `pnpm install` | Install; `prepare` runs `svelte-kit sync`. |
| `pnpm dev` | Vite dev server on 5173; proxies `/api` to 127.0.0.1:8080. Start the server first (`cargo run --release` in `server/`). |
| `pnpm build` | Static build into `web/build/` (what the Rust server serves via `WEB_DIR`). |
| `pnpm preview` | `vite preview` of the build. Note: no `/api` proxy is configured for `preview`, so data calls fail unless something else serves `/api`. |
| `pnpm check` | `svelte-kit sync && svelte-check --tsconfig ./tsconfig.json`. The only automated check; there are no front-end tests or linter configs. |
| `bash scripts/build-preview.sh` | Self-contained preview into `web/build-preview/` (needs `server/target/release/activity-server`). See [../ops/preview-build.md](../ops/preview-build.md). |

## Conventions

- **Svelte 5 runes only.** `compilerOptions.runes` forces runes mode for app files. Use `$props()`, `$state()`, `$derived()`, `$derived.by()`, `$effect()`, `$bindable()`, snippets (`{#snippet}` / `{@render}`), and `onclick=` event attributes. No `export let`, no `$:`, no `<slot>`, no `on:click`. `onMount` is still used in a few components.
- **Page data typing:** `let { data }: PageProps = $props();` with `PageProps` / `PageLoad` / `LayoutLoad` from `./$types`.
- **Page state:** `page` from `$app/state` (not `$app/stores`).
- **Navigation in code:** use `navigate()` from `#lib/nav.js`, never `goto()` directly, so the hash-routed preview keeps working. Plain `<a href="/...">` links are fine (the layout rewrites them in preview).
- **API calls:** always through `api<T>(fetch, '/path')` from `#lib/api.js`; inside loaders pass the loader's `fetch`.
- **No literal UI text.** Visible strings live in `web/src/lib/i18n/locales/en.json` and are read with `t()`; see [i18n.md](i18n.md).
- **Missing data says so.** Formatters print `Not measured`, `–` or `never` rather than 0. Keep that.
- **Icons:** `<Icon name="close" />` from `#lib/components/app/Icon.svelte` (Material Symbols Rounded names), or `Button`'s `icon` / `iconEnd` props.
- **Styling:** Tailwind utilities mapped to NCF roles (`bg-panel`, `text-text-2`, `border-line`, `phone:` breakpoint at 760px) and type classes (`type-title`, `type-eyebrow`...). Colour and token rules are in the design docs: [../design/README.md](../design/README.md), [../design/tokens-and-theming.md](../design/tokens-and-theming.md), [../design/ui-patterns.md](../design/ui-patterns.md).
- **Page layout pattern:** `<div use:reveal class="site-container site-page">` → `PageHeader` → content; elements that should animate in get `data-reveal`. Each page sets `<svelte:head><title>{t('x.title')} · actiVIty</title></svelte:head>`.
- **ui/ is restyled once** to the Mesh spec; do not restyle primitives per page (see [components.md](components.md)).
- Comments in code cite design rules as `R-0xx` (`design/ncf-mesh/RULES.md`) and `knowledge/NN` (`design/ncf-mesh/knowledge/`).

## How to add a page

1. Create `web/src/routes/<name>/+page.svelte`. Start from an existing simple page such as `method/+page.svelte`: `site-container site-page` wrapper with `use:reveal`, a `PageHeader`, `<svelte:head><title>`. Put its text in `en.json` ([i18n.md](i18n.md)).
2. If it needs data beyond the overview, add `+page.ts` with `export const load: PageLoad = async ({ fetch }) => { try { return { x: await api<X>(fetch, '/x'), error: null }; } catch (e) { return { x: null, error: (e as Error).message }; } }`. Add the response type to `web/src/lib/api.ts`. Throw `error()` instead if the page is meaningless without the data.
3. If it is a top-level page, add it to `nav` in `web/src/lib/components/app/nav.ts` (top bar, mobile menu and command palette all read it). The footer links are a separate hard-coded list in `AppShell.svelte`.
4. If the page needs a new endpoint, it must also be added to the server and, for the preview build, to the `get` list in `web/scripts/build-preview.sh` (and possibly `previewFile()` in `api.ts`).
5. Run `pnpm check`, then `pnpm dev` and open it.

## How to add a component

- App component: `web/src/lib/components/app/Name.svelte`, typed `$props()` destructure inline (`let { a, b = 1 }: { a: string; b?: number } = $props();`), import with `#lib/components/app/Name.svelte`. Document it in [components.md](components.md).
- New shadcn primitive: see "How to add or change a ui/ primitive" in [components.md](components.md).

## Gotchas / known inconsistencies

- There is no `svelte.config.js`; Kit config is in `vite.config.ts`. `tsconfig.json` extends `$app/tsconfig`, not `./.svelte-kit/tsconfig.json`.
- `package.json` maps `#lib` (bare) to `./src/lib/index.js`, which does not exist. Only `#lib/*` works. `components.json` also names `#lib/hooks`, which does not exist.
- The site is dark only (Framework5); there is no theme switch. `prefs` only stores the home page list layout.
- `app.html` sets static `theme-color` metas from `prefers-color-scheme`, so they do not follow a manual light/dark choice.
- `pnpm preview` has no `/api` proxy.
- Several hard-coded values duplicate server config: X handles in `CreatorNews.svelte` (`fallbackHandles`), the Discord invite in `DiscordBanner.svelte`, the import repo URL in `builds/[id]/+page.svelte`. See [routes.md](routes.md) and [components.md](components.md) for the full list.

## Files in this folder

| File | Contents |
|---|---|
| [routes.md](routes.md) | Every route: URL, loader, endpoints, components, behaviour. |
| [components.md](components.md) | Every app component and the shadcn-svelte ui/ set. |
| [data-and-state.md](data-and-state.md) | `api.ts`, `estimator.ts`, `format.ts`, navigation, prefs, theme, command palette data. |
| [motion.md](motion.md) | Motion and GSAP usage, CSS transitions, reduced motion. |
| [i18n.md](i18n.md) | Message files, `t()`, plurals, language switcher, adding a language. |

## Related

- [../README.md](../README.md)
- [../architecture.md](../architecture.md)
- [../glossary.md](../glossary.md)
- [routes.md](routes.md), [components.md](components.md), [data-and-state.md](data-and-state.md), [motion.md](motion.md)
- [../design/README.md](../design/README.md), [../design/tokens-and-theming.md](../design/tokens-and-theming.md), [../design/ui-patterns.md](../design/ui-patterns.md), [../design/ncf-mesh-reference.md](../design/ncf-mesh-reference.md)
- [../backend/api.md](../backend/api.md)
- [../ops/local-dev.md](../ops/local-dev.md), [../ops/preview-build.md](../ops/preview-build.md), [../ops/deploy.md](../ops/deploy.md)
