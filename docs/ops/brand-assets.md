# Brand assets

The actiVIty name and wordmark, the AV mark, favicon, Discord icon, Open Graph images, the vendored NCF brand files, and their licences.

> Read this when: you write the product name anywhere, touch the logo/wordmark/favicon, need the Discord icon or social images, or wonder whether you may use an NCF/NativeCompute mark.

## Key files

| Path | What it does |
|---|---|
| `web/src/lib/components/app/LogoMark.svelte` | The AV monogram as inline SVG (viewBox `0 0 120 50`), filled with a gradient over `--mesh-3`, `--mesh-2`, `--mesh-4`, `--mesh-1`. Unique gradient id per instance (`av-grad-N`). Prop: `class`. `aria-hidden`. |
| `web/src/app.css` (`.wordmark`, `.wordmark-vi`, `@font-face 'Unbounded'`) | Wordmark typography: Unbounded 600, 15px, uppercase, 0.04em tracking; the `VI` is weight 900, 1.3em, gradient text. |
| `web/src/lib/components/app/AppShell.svelte` | Uses `<LogoMark />` + `<span class="wordmark">acti<span class="wordmark-vi">VI</span>ty</span>` in the header and footer; footer line `© 2026 actiVIty · Fan-made. Not affiliated with Rockstar Games.` |
| `web/src/lib/components/app/DiscordBanner.svelte` | Also renders `<LogoMark />`. |
| `web/src/lib/components/app/brand/VendorIcon.svelte` | NVIDIA / AMD marks (Simple Icons paths, CC0 artwork; trademarks of NVIDIA and AMD) for the vendor filter. Props: `vendor: 'nvidia' \| 'amd'`, `class`. |
| `web/static/favicon.svg` | Static favicon: the AV mark on a `#0b0b0e` rounded 32x32 tile with a hard-coded gradient. Linked from `web/src/app.html`. |
| `web/src/app.html` | `<title>actiVIty</title>`, description meta, `theme-color` (#F4F4F5 light, #09090B dark), favicon link, and the default Open Graph / Twitter block between `<!-- og:start ... -->` and `<!-- og:end -->` (home image, relative URLs). |
| `web/src/lib/ncf-mesh/fonts/` | `mona-sans-vf.woff2` + `LICENSE-MonaSans-OFL.txt`; `unbounded-vf.woff2` + `UNBOUNDED-OFL.txt`. |
| `brand/discord-icon.svg`, `brand/discord-icon.png` | Discord server icon, 1024x1024: white AV mark on the `.mesh-hero` gradient with grain. |
| `design/ncf-mesh/source/brand/` (READ ONLY) | NativeCompute marks: `mark.svg`, `logo.svg`, `logo-dark.svg`, `logo-white.svg`, `app-icon.svg`. Not used by the app. |
| `design/ncf-mesh/knowledge/13-brand.md` | Rules for names, NativeCompute marks, maker line and font licences. |
| `web/static/og/og-*.jpg` | Link-preview cards served at `/og/<name>.jpg`, 1200x630 JPEG, about 150-170 KB each. |
| `brand/og/og-*.png` | PNG masters of the same cards (1200x630, about 1.3-1.5 MB). Also in the project share at `/mnt/project-files/brand/og/`. |
| `server/src/og.rs` | Rewrites the og block and `<title>` per route with absolute URLs (`og::shell`). |

## The name

- Always **actiVIty**: lower-case `acti`, capital `VI` (the GTA VI numeral), lower-case `ty`. `design/ncf-mesh/knowledge/13-brand.md`: "Our product is **actiVIty** (the user's chosen casing; keep it exactly)."
- Not "Activity", "ActiVIty", "ACTIVITY" in text, and not "BuildWatch". Commit `38f7f06` ("Rename visible BuildWatch mentions to actiVIty") changed user-visible strings in `server/src/seed.rs`, `web/src/lib/estimator.ts`, the home countdown component (since removed) and the route pages (`+page.svelte` for home, builds, builds/[id], compare, estimate, method). The old data set is called **old bench reports** in UI text (e.g. "Imported from old bench reports", column "Old score", source label `'buildwatch-import': 'Old bench reports'`). Don't name the old site or link its repo (`Traizeryt/websiteport`) anywhere visible; it was "actiVIty v1" until 8 Dec 2026.
- Internal identifiers keep "buildwatch" (folder `research/buildwatch/`, source key `buildwatch-import`, `BUILDWATCH_JSON` in `seed.rs`, log line "seeded the database from the BuildWatch import"). Do not rename those as part of copy changes.
- Page titles use `<Page> · actiVIty` (e.g. `Builds · actiVIty`); home is `actiVIty · GTA VI PC build tracker`; the preview build uses `actiVIty preview`.
- Pair with the disclaimer "Fan-made. Not affiliated with Rockstar Games." where the brand is shown at length.

## The wordmark

Rendered as live text, not an image:

```svelte
<LogoMark />
<span class="wordmark">acti<span class="wordmark-vi">VI</span>ty</span>
```

- `.wordmark` applies `text-transform: uppercase`, so it **displays** as ACTIVITY with the `VI` larger (1.3em), heavier (900) and filled with the sunrise gradient (`--mesh-3 -> --mesh-2 -> --mesh-4 -> --mesh-1`). The DOM text stays `actiVIty` for copy/paste and screen readers.
- Font: Unbounded (variable, 200-900), used only for the wordmark. Body text is Mona Sans.
- Always use the `.wordmark` + `.wordmark-vi` markup; never type the name in a plain span and style it ad hoc.

## The AV mark (`LogoMark.svelte`)

- A crossbar-less Λ (slanted stroke into an upright stem) and a V (upright stem kicking out into a slanted stroke), flat ends. Two paths:
  - `M0 50 L44 0 L56 0 L56 50 L44 50 L44 18.2 L16 50 Z`
  - `M64 0 L76 0 L76 31.8 L104 0 L120 0 L76 50 L64 50 Z`
- Default size `h-[16px] w-auto`, nudged `-translate-y-px` to sit on the wordmark baseline (commit `c3d2845`).
- The same two paths are reused, with different fills and transforms, in `web/static/favicon.svg` and `brand/discord-icon.svg`. If you change the geometry, change all three.
- The gradient follows the theme's `--mesh-*` tokens (`web/src/lib/ncf-mesh/ncf-tokens.css`), so it shifts slightly between light and dark themes.

## Favicon

- `web/static/favicon.svg` only (no PNG/ICO, no `apple-touch-icon`, no web manifest).
- Gradient stops are hard-coded hex: `#2f6bff`, `#a855f7`, `#ff3d8b`, `#ff6a3d` (the dark-theme values of `--mesh-3`, `--mesh-2`, `--mesh-4`, `--mesh-1`). Tile `#0b0b0e`, `rx=8`. Mark placed with `translate(4 10.5) scale(.2)`.
- The preview build rewrites its link to `./favicon.svg` in `web/scripts/build-preview.sh`; if you rename the file, update that `sed` too.

## Discord server icon

- Source: `brand/discord-icon.svg` (1024x1024). Layers: `#1b1033` base (`--mesh-0` dark), four radial glows (`m1`..`m4`, mesh colours) following `.mesh-hero` in `design/ncf-mesh/web/mesh.css`, a 38% `#09090b` darkening, a centre scrim, an `feTurbulence` grain layer with `mix-blend-mode: overlay`, then the AV mark in `#ffffff` at `translate(128 352) scale(6.4)`, centred to survive Discord's circle crop.
- Raster: `brand/discord-icon.png`, 1024x1024 RGB, about 2 MB.
- Not used by the site itself: the Discord banner shows the server icon fetched live from Discord's invite endpoint (`/api/discord` -> `iconUrl`).
- Copies live in `/mnt/project-files/brand/discord-icon.{svg,png}`. The SVG is byte-identical to the repo's; the PNG differs in bytes (a separate render of the same SVG). Treat the repo's `brand/` as the source of truth.

**Regenerate the PNG:** render the SVG in a real browser engine (Chromium via Playwright, viewport 1024x1024, `omitBackground: false`), because the grain relies on `feTurbulence` + `mix-blend-mode`, which some SVG rasterisers (e.g. older `rsvg-convert`) ignore or render differently. No render script is in the repo.

## Open Graph (link-preview) images

The site is a client-rendered SPA, so crawlers (Discord, X, Slack) never run its JavaScript and only see the HTML shell. The server therefore rewrites the shell's meta tags per route (`server/src/og.rs`).

| Route | Image | `og:title` |
|---|---|---|
| `/` | `og-home` | "Track Progress of Translation Layers" (tab title "actiVIty · GTA VI PC build tracker") |
| `/builds` | `og-builds` | "Every build" |
| `/builds/{id}` | `og-build-detail` | The build's `name`; description is its `summary` clipped to 200 chars, or a generic line if empty. Unknown id -> not-found card. |
| `/activity` | `og-activity` | "Activity" |
| `/compare` | `og-compare` | "Compare two builds" |
| `/estimate` | `og-estimate` | "Will it run on my PC?" |
| `/method` | `og-method` | "How scoring works" |
| anything else | `og-error` | "Page not found" |

How it works:

- `web/src/app.html` holds a default block (home card, relative `/og/og-home.jpg`) between `<!-- og:start` and `<!-- og:end -->`. Keep both markers; `og::render` replaces everything between them (if they are missing it inserts the block before `</head>`). It also swaps the literal `<title>actiVIty</title>` for the route's tab title.
- The block written per route: `og:type`, `og:site_name`, `og:title`, `og:description`, `og:url`, `og:image` (+ `:type`, `:width` 1200, `:height` 630), `twitter:card=summary_large_image`, `twitter:title`, `twitter:description`, `twitter:image`. All values are HTML-escaped.
- Absolute URLs come from `SITE_URL` if set, else `X-Forwarded-Host` / `Host` plus `X-Forwarded-Proto` (default `http`). Behind nginx, either set `SITE_URL` or forward those headers, or previews get `http://127.0.0.1:8080/...` images. See [deploy.md](deploy.md).
- Only `og::shell` (production server) rewrites tags. `pnpm dev` and the preview build serve `app.html`'s default home block.
- The server returns `404` for unknown pages/builds and unknown `/api/...` paths, and `503` if the build lookup fails. `/sitemap.xml` lists the public routes and build details; `/robots.txt` includes its absolute URL.

Changing or adding a card:

1. Edit or add the PNG master in `brand/og/` (1200x630).
2. Export a JPEG under ~200 KB to `web/static/og/<name>.jpg` (no script in the repo does this).
3. For a new route, add a match arm to `route_meta` in `server/src/og.rs` with tab title, title, description and image name (no extension), and keep the tab title in step with the page's own `<svelte:head><title>`.
4. `cargo test` (covers `render`), rebuild, then check with `curl -s http://127.0.0.1:8080/<route> | grep og:` or a link-preview debugger.

## Screenshots

`/mnt/project-files/activity/screenshots/overview-dark.png` and `build-detail-light.png` (2880x2000). Outside the repo. Workflow in [preview-build.md](preview-build.md#screenshots-workflow).

## NCF / NativeCompute assets and licences

| Asset | Licence / owner | May we use it? |
|---|---|---|
| NCF design system (`design/ncf-mesh/`, tokens copied to `web/src/lib/ncf-mesh/`) | MIT, © NativeCompute (`design/ncf-mesh/source/LICENSE`) | Yes; keep the MIT notice with copies. |
| NativeCompute marks (`design/ncf-mesh/source/brand/*.svg`) | NativeCompute's marks | Only if actiVIty is presented as a NativeCompute product or credits NCF. Never recolour, outline, rotate, stretch; clear space at least half the mark height. Currently unused. |
| Mona Sans (`mona-sans-vf.woff2`) | SIL OFL 1.1, Reserved Font Name "Mona" | Yes, unmodified; keep `LICENSE-MonaSans-OFL.txt` next to it. |
| Unbounded (`unbounded-vf.woff2`) | SIL OFL 1.1 (`UNBOUNDED-OFL.txt`) | Yes; keep the licence file. Wordmark only. |
| NVIDIA / AMD marks (`VendorIcon.svelte`) | Simple Icons artwork CC0; trademarks of NVIDIA and AMD | Only as nominative labels (the vendor filter). |
| AV mark, wordmark, favicon, Discord icon | Project's own | Yes. |

Optional maker line from `13-brand.md`: `<a class="maker" href="https://nativecompute.net">Built with NCF by NativeCompute</a>` in the footer, only if the owner wants to credit NCF. It is not currently in `AppShell.svelte`.

## How to change X

- **Restyle the wordmark**: `.wordmark` / `.wordmark-vi` in `web/src/app.css`. Check header and footer in `AppShell.svelte`, both themes, phone width.
- **Change the mark**: edit the paths in `LogoMark.svelte`, then copy the same paths into `web/static/favicon.svg` and `brand/discord-icon.svg`, re-render `brand/discord-icon.png`. Run `pnpm check` and look at the header at 16px.
- **Change the favicon only**: edit `web/static/favicon.svg`; keep the filename or update `web/src/app.html` and `web/scripts/build-preview.sh`.
- **Rename user-visible text**: search for `actiVIty`, `BuildWatch`, `v1` in `web/src` and `server/src/seed.rs`; leave internal ids alone.
- **Change link-preview cards or text**: see [Open Graph (link-preview) images](#open-graph-link-preview-images).
- Never edit `design/ncf-mesh/` (read-only vendored copy).

## Gotchas / known inconsistencies

- The top-level `README.md` still says "a rebuild of BuildWatch VI" and has a "What is different from BuildWatch" section, while the UI now calls it "actiVIty v1". Commit `38f7f06` did not touch `README.md`.
- The `38f7f06` rename produced some odd sentences, e.g. `estimator.ts` comment "The actiVIty hardware estimator", home page (`web/src/routes/+page.svelte`) "Hand-ranked by actiVIty on an RTX 5050", and the home and method pages "builds where we disagree with actiVIty v1".
- The top-level `README.md` licence line credits NCF (MIT) and Mona Sans (OFL) but not Unbounded, which is also bundled.
- Favicon colours are the dark-theme mesh values; the light theme uses different `--mesh-1` (`#ff5f3d`) and `--mesh-2` (`#b23cff`) in some token blocks.
- No script recreates the OG cards; the PNG masters in `brand/og/` and the JPEGs in `web/static/og/` are edited and exported by hand.
- The home card's `og:title` is Title Case ("Track Progress of Translation Layers"), against the sentence-case rule (R-052).
- The Discord PNG in the project share and in `brand/` are different files from the same SVG.

## Related

- [README.md](README.md)
- [preview-build.md](preview-build.md)
- [deploy.md](deploy.md)
- [../design/README.md](../design/README.md)
- [../design/tokens-and-theming.md](../design/tokens-and-theming.md)
- [../design/ncf-mesh-reference.md](../design/ncf-mesh-reference.md)
- [../frontend/components.md](../frontend/components.md)
- [../tracking/discord-banner.md](../tracking/discord-banner.md)
- [../glossary.md](../glossary.md)
