# actiVIty docs index

Agent-oriented documentation for every part of the site. Each file opens with a one-line summary, a "Read this when" line and a key-files table, and ends with related links.

> Read this when: you need to find the right doc. The short version of the repo map and the hard rules is in [`../AGENTS.md`](../AGENTS.md).

## Cross-cutting

| Doc | What it covers |
|---|---|
| [architecture.md](architecture.md) | How web, server, database, tracker and pollers fit together; request and data flow. |
| [glossary.md](glossary.md) | Domain and code terms: build, snapshot, benchmark, coverage, confidence, baseline event... |
| [known-issues.md](known-issues.md) | Bugs, doc/code mismatches and design-rule violations found while writing these docs. Not yet fixed. |

## Front end: `web/` ([frontend/](frontend/README.md))

| Doc | What it covers |
|---|---|
| [frontend/README.md](frontend/README.md) | Stack, `web/` directory map, config (`vite.config.ts`, no `svelte.config`), conventions, adding pages/components. |
| [frontend/routes.md](frontend/routes.md) | Every route: URL, loader, endpoints used, main components, behaviour. |
| [frontend/components.md](frontend/components.md) | Every `components/app/` component and the shadcn-svelte `ui/` set. |
| [frontend/data-and-state.md](frontend/data-and-state.md) | `api.ts`, types, `estimator.ts`, `format.ts`, navigation, prefs and theme. |
| [frontend/motion.md](frontend/motion.md) | Motion and GSAP usage, `motion.ts` actions, reduced motion. |
| [frontend/i18n.md](frontend/i18n.md) | Interface languages: message files, `t()`, plurals, the language switcher, adding a language. |

## Design system ([design/](design/README.md))

| Doc | What it covers |
|---|---|
| [design/README.md](design/README.md) | NCF Mesh & Grain rules an agent must follow, theme, fonts and licences. |
| [design/tokens-and-theming.md](design/tokens-and-theming.md) | Every token group, CSS variables, Tailwind v4 and shadcn mapping, light/dark switching. |
| [design/ncf-mesh-reference.md](design/ncf-mesh-reference.md) | Guided map of the read-only `design/ncf-mesh/` folder and its search index. |
| [design/ui-patterns.md](design/ui-patterns.md) | Concrete UI patterns with the components that implement them; writing, icon and a11y rules. |

## Backend: `server/` ([backend/](backend/README.md))

| Doc | What it covers |
|---|---|
| [backend/README.md](backend/README.md) | Module map, startup sequence, `sync` subcommand, errors, tests, adding endpoints/migrations. |
| [backend/api.md](backend/api.md) | Every HTTP route with params, JSON shapes, tables read and front-end caller. |
| [backend/public-api.md](backend/public-api.md) | The key-protected public data API `/api/v1`: keys, endpoints, rate limit, embed snippets, key management. |
| [backend/bot-publish.md](backend/bot-publish.md) | What the tester bot publishes: new builds, testers' runs, integrity checks. Contract and limits. |
| [backend/database.md](backend/database.md) | Full SQLite schema, relationships, who writes/reads each table, backups. |
| [backend/config.md](backend/config.md) | Every environment variable and Cargo dependency. |

## Stat tracking and data logic ([tracking/](tracking/README.md))

| Doc | What it covers |
|---|---|
| [tracking/README.md](tracking/README.md) | The pipeline end to end: seed, DB, tracker, scoring, history, API, pages. |
| [tracking/scoring.md](tracking/scoring.md) | Exact formula, weights, coverage, confidence, reference GPU, worked example. |
| [tracking/tracker.md](tracking/tracker.md) | GitHub and Gitea/Forgejo polling, ETags, rate limits, renames, sync log. |
| [tracking/history-and-events.md](tracking/history-and-events.md) | How changes become history and events; imported score history; activity feed. |
| [tracking/estimator.md](tracking/estimator.md) | Hardware estimator formula and model file; the home-page release timer. |
| [tracking/x-feed.md](tracking/x-feed.md) | "From the creators" X API integration and fallback. |
| [tracking/discord-banner.md](tracking/discord-banner.md) | Discord invite data and banner. |
| [tracking/under-review.md](tracking/under-review.md) | Repos under review: Discord bot sync, `/review`. |
| [tracking/seed-data.md](tracking/seed-data.md) | `research/buildwatch/` data set schemas and the seed import. |

## Operations and brand ([ops/](ops/README.md))

| Doc | What it covers |
|---|---|
| [ops/README.md](ops/README.md) | Build, run and deploy overview. |
| [ops/local-dev.md](ops/local-dev.md) | Prerequisites, dev loop, checks before pushing, common failures. |
| [ops/preview-build.md](ops/preview-build.md) | The static `PREVIEW=1` build and how to host it. |
| [ops/auto-deploy.md](ops/auto-deploy.md) | Deploy on every push to `main` (GitHub Actions): server setup, secrets, rollback. |
| [ops/deploy.md](ops/deploy.md) | Production shape and the OCI + nginx + systemd setup, backups, upgrades. |
| [ops/brand-assets.md](ops/brand-assets.md) | actiVIty name and wordmark, logo, favicon, Discord icon, OG images, licences. |

## Keeping these docs true

- Change a behaviour, update its doc in the same commit.
- Refer to code by path and symbol, never line numbers (several sessions edit `web/` at once).
- When you fix something listed in [known-issues.md](known-issues.md), delete its entry.
