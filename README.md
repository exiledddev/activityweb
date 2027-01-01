# actiVIty

A tracker for community GTA VI PC port builds: who is ahead, why, and what changed. It is a rebuild of BuildWatch VI with published scoring, kept history and live repo tracking, designed with NCF's Mesh & Grain framework.

| Folder | What it is |
|---|---|
| `web/` | SvelteKit + TypeScript + Tailwind CSS v4 + shadcn-svelte (bits-ui) front end, animated with Motion and GSAP. Builds to static files. |
| `server/` | Rust + Axum API, the repo tracker, and the SQLite database. Serves the built front end too, so production is one binary. |
| `design/ncf-mesh/` | The design rules (`RULES.md`), tokens and web kit the front end follows. |
| `research/buildwatch/` | The BuildWatch VI data set the database is seeded from. |

## What is different from BuildWatch

- **Scores are worked out, not typed.** Four weighted parts (performance 32.5%, frame pacing 12.5%, stability 27.5%, fidelity 27.5%; story progress is shown but no longer scored, since 15 Dec 2026). Parts nobody measured are left out instead of guessed, and every part says whether it was measured from a log, rated by a tester or reported. See `server/src/score.rs` and the site's "How scoring works" page.
- **Confidence is shown.** High needs a verified build, a frame-time log of at least 1,000 frames and 90% of the weight measured.
- **Benchmarks are flagged when they are not comparable**: FPS from a card other than the reference RTX 5060 Ti is marked.
- **History is kept.** Every change is a new row with a time, a source, who made it and why. The 138-commit score history from websiteport is imported, including builds that were renamed or removed.
- **More sources are tracked.** GitHub, GitLab (gitgud.io) and Gitea/Forgejo hosts (git.gtahub.st, git.getmandy.ch), with ETags, rename following, repo stats over time and a log of every sync. Sources that can't be tracked (Discord, Fluxer invites, private builds) say so.
- **No theatre.** No countdowns, no fixed release prediction, no fake "AI analysis" in the estimator: it is a formula, shows its factors and gives a range.

## Why SQLite

One server, one writer (the tracker, every few minutes), a few thousand rows a week and read-heavy pages. SQLite in WAL mode handles that with no extra service to run, backs up by copying one file, and the schema is plain SQL in `server/migrations/`, so moving to Postgres later is a driver swap in `sqlx`.

## Run it locally

```sh
# 1. Front end
cd web
pnpm install
pnpm build            # writes web/build

# 2. Server (seeds the database from research/buildwatch on first start)
cd ../server
cargo run --release   # http://127.0.0.1:8080
```

For front-end work run `pnpm dev` in `web/` (port 5173); it proxies `/api` to the server on 8080.

Useful commands:

```sh
cargo test                          # scoring and import tests
cargo run --release -- sync         # run the tracker once and exit
pnpm check                          # svelte-check + TypeScript
```

## Configuration

All settings are environment variables; see `server/.env.example`.

| Variable | Default | Meaning |
|---|---|---|
| `BIND` | `127.0.0.1:8080` | Address the server listens on (put nginx in front). |
| `DATABASE_URL` | `sqlite://activity.db` | SQLite file. Created and migrated on start. |
| `WEB_DIR` | `../web/build` | Built front end to serve. |
| `SITE_URL` | request host | Public address, e.g. `https://activity.example`. Used for absolute image and page URLs in link previews, `robots.txt` and `sitemap.xml`. Set it, or have nginx pass `Host` / `X-Forwarded-Proto`. |
| `GITHUB_TOKEN` | none | Read-only token. Without it the tracker checks hourly to stay under GitHub's anonymous limit. |
| `POLL_SECONDS` | 300 with a token, 3600 without | How often the tracker runs. |
| `X_BEARER_TOKEN` | none | X API app token for the "From the creators" posts. Without it the site shows posts an editor pinned (see below), or follow links if none are pinned. X's profile-timeline embed isn't used: it shows nothing to visitors who aren't signed in to X. The X API bills per post read (about $0.005 each); the server only asks for posts newer than the last one it saw, so this stays at cents a month. |
| `X_HANDLES` | `nathanRdev,tlafinas` | Accounts whose latest posts are shown. |
| `X_POLL_SECONDS` | 1800 | How often to check X for new posts. |
| `DISCORD_INVITE` | `V3PH3NQwAy` | Invite code for the "Join our Discord" banner. The server icon and member count come from Discord's public invite endpoint. |
| `TRACKER` | `on` | `off` turns the tracker off. |
| `EDITOR_TOKEN` | none | Turns on the editor API. |
| `BOT_TOKEN` | none | Lets the tester bot publish results, nothing else. |

## API

| Route | What it returns |
|---|---|
| `GET /api/overview` | Counts, best verified build per vendor, ranked builds, recent activity, sync state. |
| `GET /api/builds[?removed=true]` | Ranked build summaries (optionally with retired builds). |
| `GET /api/builds/{id}` | One build: score breakdown, benchmarks, full history, images, repo stats and events. |
| `GET /api/activity?build=&kind=&before=&beforeId=&limit=` | Activity feed, newest first, paged by `before` and `beforeId`. |
| `GET /api/method` | Weights, thresholds and test rigs. |
| `GET /api/estimator` | The hardware estimator model. |
| `POST /api/editor/builds/{id}/snapshots` | Record a new state for a build. Needs `Authorization: Bearer $EDITOR_TOKEN` and a `reason`. |
| `POST /api/editor/builds`, `POST .../{id}/benchmarks`, `PUT .../{id}/integrity` | Results the tester bot publishes. See [docs/backend/bot-publish.md](docs/backend/bot-publish.md). |
| `POST /api/editor/sync` | Start a tracker run now. Needs the editor token. |
| `POST /api/editor/news` | Pin a creator post to "Latest on X": `{"url":"https://x.com/<handle>/status/<id>"}`. Needs the editor token. |
| `DELETE /api/editor/news/{id}` | Unpin a post by its id. Needs the editor token. |

The server also generates `/robots.txt` and `/sitemap.xml` for crawlers.

Recording a change:

```sh
curl -X POST https://your.host/api/editor/builds/darner/snapshots \
  -H "Authorization: Bearer $EDITOR_TOKEN" -H "Content-Type: application/json" \
  -d '{"editor":"prise","reason":"New 10-minute run on the reference rig","status":"Playable","verified":true,"fps":19.2,"stability":82,"graphics":85,"story":null}'
```

Pinning a post to "Latest on X" (used when `X_BEARER_TOKEN` isn't set; the newest six are shown):

```sh
curl -X POST https://your.host/api/editor/news \
  -H "Authorization: Bearer $EDITOR_TOKEN" -H "Content-Type: application/json" \
  -d '{"url":"https://x.com/nathanRdev/status/1234567890123456789"}'
```

## Deploying (Oracle Cloud)

Every push to `main` is built, checked and deployed by GitHub Actions (`.github/workflows/deploy.yml`). One-time server setup (`deploy/server-setup.sh`) and the GitHub secrets to add are in [`docs/ops/auto-deploy.md`](docs/ops/auto-deploy.md); nginx and TLS in [`docs/ops/deploy.md`](docs/ops/deploy.md).

By hand, the app needs only:

1. `pnpm build` in `web/` and copy `web/build` to `WEB_DIR`.
2. `cargo build --release` in `server/` and copy `server/target/release/activity-server`.
3. Run it under systemd with the environment above, and point nginx at `BIND`.

## Design

Every screen follows `design/ncf-mesh/RULES.md`: monochrome controls, colour only from the mesh (hero, covers, mark, empty states, progress bars), hairlines instead of shadows, Mona Sans with wide display cuts, 100–300 ms ease-out motion with a single 600 ms page-load reveal, and `prefers-reduced-motion` respected. The shadcn-svelte components in `web/src/lib/components/ui/` are restyled once to the Mesh spec (`design/ncf-mesh/knowledge/16-shadcn-svelte-mapping.md`).

Fan-made and unofficial. Not affiliated with Rockstar Games. NCF is © NativeCompute (MIT); Mona Sans is under the SIL OFL 1.1.
