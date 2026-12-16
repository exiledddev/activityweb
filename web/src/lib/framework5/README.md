# Framework5

Framework5 comes from npm: the `framework5` package, pinned to an exact version in `web/package.json` (now `0.1.0`). Nothing from it is copied into this folder.

- `web/src/app.css` imports `framework5/css` (the full `dist/framework5.css` bundle) inside `@layer f5`.
- Its fonts load from the package (`framework5/fonts/*`); `+layout.svelte` preloads `framework5/fonts/urbanist-latin.woff2`.
- `+layout.svelte` also imports `framework5/components/shape.min.js`, the shape() polyfill that redraws carved outlines in browsers without CSS `shape()` (a no-op elsewhere). No other F5 JS is loaded; bits-ui drives the widgets.

## Update to a newer Framework5

1. `cd web && pnpm add -E framework5@<version>`
2. Re-run the credit override: `python3 scripts/build-credit-alpha.py` (needs `fonttools` and `brotli`). It reads the logo out of `node_modules/framework5/dist/framework5.css` and rewrites `credit-alpha.css`.
3. `pnpm check && pnpm build`, then look at every page at desktop and phone widths.

## Files

| File | What it is |
|---|---|
| `credit-alpha.css` | Generated. Replaces the credit pill's logo + wordmark so it reads "Built on Framework5 Alpha" (Urbanist 600 "Alpha" in the muted gray, set after "Framework5" at the wordmark's size). |
| `tailwind.css` | Maps old role names and shadcn variables to F5 tokens; Tailwind theme and breakpoints. |
| `site.css` | Site-only classes built on F5 tokens. |
