# actiVIty: agent entry map

actiVIty tracks community GTA VI PC port builds: who is ahead, why, and what changed. It is a rebuild of BuildWatch VI ("actiVIty v1" in some code) with worked-out scores, kept history and live repo tracking, styled with NativeCompute's Framework5 (dark, headless, floating bottom navbar).

Start here, then open the one doc for the area you are touching. Full index: [`docs/README.md`](docs/README.md).

## The repo in one table

| Path | What it is | Docs |
|---|---|---|
| `web/` | SvelteKit (Svelte 5 runes) + TypeScript + Tailwind v4 + shadcn-svelte/bits-ui. Client-only static app (`ssr = false`), built to `web/build`. Motion + GSAP for animation. | [`docs/frontend/`](docs/frontend/README.md) |
| `web/src/lib/framework5/`, `web/src/app.css` | Framework5 setup (the CSS and fonts come from the `framework5` npm package), the Tailwind bridge and site classes. | [`docs/design/`](docs/design/README.md) |
| `design/ncf-mesh/`, `web/src/lib/ncf-mesh/` | The previous NCF Mesh & Grain system, no longer imported. **Read only.** | [`docs/design/ncf-mesh-reference.md`](docs/design/ncf-mesh-reference.md) |
| `server/` | Rust + Axum + sqlx + SQLite (WAL). One binary: API, tracker, X/Discord pollers, and serves `web/build`. | [`docs/backend/`](docs/backend/README.md) |
| `server/src/score.rs`, `tracker.rs`, `seed.rs`, `news.rs`, `discord.rs` | Scoring formula, GitHub/Gitea tracker, seed import, X feed (API posts or editor pins), Discord banner. | [`docs/tracking/`](docs/tracking/README.md) |
| `server/src/review.rs` | Repos under review (`/review`), list sent by the Discord bot on the server. | [`docs/tracking/under-review.md`](docs/tracking/under-review.md) |
| `server/src/public_api.rs`, `embed.rs` | Key-protected public data API (`/api/v1`), embeddable cards, API keys. | [`docs/backend/public-api.md`](docs/backend/public-api.md) |
| `server/src/bot_publish.rs` | Results the tester bot publishes: new builds, testers' runs, integrity checks. Shown, never scored. | [`docs/backend/bot-publish.md`](docs/backend/bot-publish.md) |
| `server/src/og.rs` | Serves the HTML shell with per-route Open Graph / Twitter tags (link previews). | [`docs/ops/brand-assets.md`](docs/ops/brand-assets.md#open-graph-link-preview-images) |
| `research/buildwatch/` | Seed data (`builds.json`) and estimator model (`estimator-model.json`). Compiled into the binary. | [`docs/tracking/seed-data.md`](docs/tracking/seed-data.md) |
| `brand/` | Discord icon (SVG/PNG), PNG masters of the link-preview cards (`brand/og/`). | [`docs/ops/brand-assets.md`](docs/ops/brand-assets.md) |
| `.github/workflows/deploy.yml`, `deploy/` | Auto-deploy: build, check and ship to the server on every push to `main`; systemd units, server setup and deploy scripts. | [`docs/ops/auto-deploy.md`](docs/ops/auto-deploy.md) |
| `web/scripts/build-preview.sh` | Fully static preview build with snapshot data. | [`docs/ops/preview-build.md`](docs/ops/preview-build.md) |

## Where to look for...

| Task | Read |
|---|---|
| Add or change a page | [`docs/frontend/routes.md`](docs/frontend/routes.md), [`docs/frontend/README.md`](docs/frontend/README.md) |
| Add or change a component | [`docs/frontend/components.md`](docs/frontend/components.md), [`docs/design/ui-patterns.md`](docs/design/ui-patterns.md) |
| Colours, type, spacing, dark/light | [`docs/design/tokens-and-theming.md`](docs/design/tokens-and-theming.md) |
| UI copy / wording | [`docs/design/ui-patterns.md`](docs/design/ui-patterns.md) (writing rules) |
| Animation | [`docs/frontend/motion.md`](docs/frontend/motion.md) |
| UI text, translations, language switcher | [`docs/frontend/i18n.md`](docs/frontend/i18n.md) |
| API types / fetching | [`docs/frontend/data-and-state.md`](docs/frontend/data-and-state.md), [`docs/backend/api.md`](docs/backend/api.md) |
| Add an endpoint | [`docs/backend/README.md`](docs/backend/README.md), [`docs/backend/api.md`](docs/backend/api.md) |
| Public data API, API keys, embeds | [`docs/backend/public-api.md`](docs/backend/public-api.md) |
| Database schema / migration | [`docs/backend/database.md`](docs/backend/database.md) |
| Env vars | [`docs/backend/config.md`](docs/backend/config.md) |
| How scores are computed | [`docs/tracking/scoring.md`](docs/tracking/scoring.md) |
| Repo tracking (GitHub/Gitea) | [`docs/tracking/tracker.md`](docs/tracking/tracker.md) |
| History, activity feed | [`docs/tracking/history-and-events.md`](docs/tracking/history-and-events.md) |
| Hardware estimator, countdown | [`docs/tracking/estimator.md`](docs/tracking/estimator.md) |
| Under-review list, Discord bot sync | [`docs/tracking/under-review.md`](docs/tracking/under-review.md) |
| X posts / Discord banner | [`docs/tracking/x-feed.md`](docs/tracking/x-feed.md), [`docs/tracking/discord-banner.md`](docs/tracking/discord-banner.md) |
| Run locally, checks before pushing | [`docs/ops/local-dev.md`](docs/ops/local-dev.md) |
| Deploy (OCI + nginx) | [`docs/ops/deploy.md`](docs/ops/deploy.md) |
| Auto-deploy on push, deploy secrets, failed deploys | [`docs/ops/auto-deploy.md`](docs/ops/auto-deploy.md) |
| Name, logo, icons | [`docs/ops/brand-assets.md`](docs/ops/brand-assets.md) |
| Link previews (Open Graph / Twitter cards, `SITE_URL`) | [`docs/ops/brand-assets.md`](docs/ops/brand-assets.md#open-graph-link-preview-images), `server/src/og.rs` |
| Pin X posts without the X API | [`docs/tracking/x-feed.md`](docs/tracking/x-feed.md#pinned-posts-editor-api) |
| Known bugs and doc/code mismatches | [`docs/known-issues.md`](docs/known-issues.md) |
| Terms (snapshot, coverage, baseline...) | [`docs/glossary.md`](docs/glossary.md) |
| How the pieces fit together | [`docs/architecture.md`](docs/architecture.md) |

## Rules that bite if you skip them

- **The name is `actiVIty`**, capital VI, everywhere visible. The wordmark is live text in `LogoMark.svelte`, not an image. The imported data is "old bench reports" in UI text: never name the old site, "actiVIty v1" or its repo.
- **Never edit `design/ncf-mesh/` (vendored) or patch Framework5 locally.** Framework5 is the `framework5` npm package; update it as `web/src/lib/framework5/README.md` says; F5's own credit pill is off (`data-f5-credit="off"`); the credit is the "Built on Framework5" link button at the top of `AppShell.svelte` (to nativecompute.net/framework5) and must stay.
- **Use Framework5 classes and tokens** (`Card` = `.f5-widget`, `Button` = `.f5-btn` with carved `icon`, `Icon` for Material Symbols, `var(--f5-*)`, `bg-panel`, `text-text-2`). No hex, no Tailwind palette colours, no gradients. One accent per page, opaque colour, concentric corners, no top bar (the bottom navbar is the only nav). Dark only. Sentence case. Motion 100-300 ms, ease-out, respects reduced motion. Details: [`docs/design/README.md`](docs/design/README.md).
- **Svelte 5 runes only** (`$props`, `$state`, `$derived`, `$effect`, snippets, `onclick=`). Imports use the `#lib/...` alias with `.js` extensions on `.ts` files, not `$lib`.
- **No literal UI text.** Visible strings go in `web/src/lib/i18n/locales/en.json` and render with `t()` from `#lib/i18n/index.svelte.js` (other languages are `locales/<code>.json`). Score part labels/`how` texts there mirror `score.rs`.
- **Navigate with `navigate()` from `#lib/nav.js`, never `goto()`**, or the hash-routed preview build breaks. All fetches go through `api()` in `web/src/lib/api.ts`.
- **Scores are never stored.** `api.rs` calls `score::compute` on every request from the newest snapshot + newest non-retired benchmark. Changing `score.rs` changes every current and historical score. Keep `/method` page text in step with `score.rs`.
- **History is append-only.** Insert new `snapshots`/`events`/`repo_stats` rows; never update or delete. Retire builds via `removed_at`.
- **Never edit an existing migration** (`server/migrations/0001_init.sql` ... `0011_bot_bundles.sql`). Add the next number; sqlx checksums applied migrations.
- **Keep `web/src/app.html`'s `<!-- og:start` / `<!-- og:end -->` markers and literal `<title>actiVIty</title>`**: `server/src/og.rs` rewrites them per route for link previews.
- **`builds.json` and `estimator-model.json` are compiled in** (`include_str!`). Edits need a rebuild. An empty DB is seeded from `builds.json`; an existing one is synced on the next start after the file changes (`seed::sync_if_changed`: new builds added, changed records appended, dropped benchmarks retired; image lists mirror the file, the only rows sync deletes).
- **No `.env` loading.** Set env vars in the shell / systemd unit. `TRACKER=off` also stops the X and Discord pollers.

## Commands

```sh
cd web && pnpm install && pnpm dev     # 5173, proxies /api to 8080
cd web && pnpm check && pnpm build     # svelte-check + TS; writes web/build
cd server && TRACKER=off cargo run     # API + serves web/build on 127.0.0.1:8080
cd server && cargo test                # score.rs and seed.rs unit tests
cd server && cargo run --release -- sync   # one tracker run, then exit
```

Run `pnpm check`, `pnpm build` and `cargo test` before pushing. Every push to `main` also runs them in `.github/workflows/deploy.yml` and, if they pass, deploys to the server ([`docs/ops/auto-deploy.md`](docs/ops/auto-deploy.md)). A push to `main` goes live within minutes.

## Working in this repo

- Direct pushes to `main` are allowed for this project.
- Several agent sessions may edit `web/` at once: pull before you start, keep diffs focused.
- When you change behaviour covered by a doc in `docs/`, update that doc in the same commit. Describe code by path and symbol name, not line numbers.
