# Vendored Framework5

`framework5.css` and `fonts/` are copied verbatim from the `dist/` folder of NativeCompute/Framework5 (commit `81d286c`, the button-hover change in NativeCompute/Framework5 PR 15). Don't edit them by hand.

## Update to a newer Framework5

1. In a Framework5 checkout: `npm run build` (or take `dist/` from `main`).
2. Copy `dist/framework5.css` here, and `dist/fonts/*` into `fonts/`.
3. Re-run the credit override: `python3 web/scripts/build-credit-alpha.py` (needs `fonttools` and `brotli`). It reads the logo out of the new `framework5.css` and rewrites `credit-alpha.css`.
4. `pnpm check && pnpm build`, then look at every page.

## Files

| File | What it is |
|---|---|
| `framework5.css` | The F5 bundle, imported in `app.css` inside `@layer f5`. |
| `credit-alpha.css` | Generated. Replaces the credit pill's logo + wordmark so it reads "Built on Framework5 Alpha" (Urbanist 600 "Alpha" in the muted wordmark gray, added after "Framework5"). |
| `tailwind.css` | Maps old role names and shadcn variables to F5 tokens; Tailwind theme and breakpoints. |
| `site.css` | Site-only classes built on F5 tokens. |
