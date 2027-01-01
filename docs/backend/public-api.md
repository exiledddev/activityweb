# Public data API (`/api/v1`)

A read-only, key-protected API and embeddable cards for other sites, apps and bots that want actiVIty's rankings and activity. Everything it returns links back to the actiVIty page it describes.

> Read this when: you give someone a key, help someone build on actiVIty data, change `server/src/public_api.rs` or `server/src/embed.rs`, or need an embed snippet.

## Key files

| Path | What it does |
|---|---|
| `server/src/public_api.rs` | `/api/v1` routes (`router`), key auth (`authorize`, `given_key`, `hash_key`, `generate_key`), key management (`create`, `list`, `revoke`, handlers `create_key`, `list_keys`, `revoke_key`), key scopes (`Need`, `check_new_key`), the rate limiter, usage counter and embed cache (`Public`, `Public::hit`, `Public::flush`, `Public::spawn_flusher`, `EMBED_TTL`), public shapes (`public_build`, `public_event`), link origin (`origin`, `origin_from`). Unit tests. |
| `server/src/embed.rs` | Card rendering, no I/O: `top_svg`, `build_svg`, `top_html`, `Theme`, `CardRow`. Unit tests. |
| `server/migrations/0006_api_keys.sql` | The `api_keys` table (see [database.md](database.md#api_keys)). |
| `server/src/main.rs` | `API_RATE_LIMIT` and `SITE_URL` into `AppState.public` / `AppState.site_url`; the `keys` subcommand (`keys_cli`). |
| `server/src/api.rs` | `api::router` merges `public_api::router`. The public API reuses `load_world`, `ranked`, `EVENT_SELECT`, `check_editor`. |

## Who it is for

People we hand a key to: fan sites, Discord bots, stream overlays, other trackers. The `/api/*` routes in [api.md](api.md) are the site's own and change whenever the front end needs them. `/api/v1` is the stable external API: fields are curated and only added to, never renamed or removed without a new version.

## Keys

- A key looks like `act_` plus 64 hex characters. The first 12 characters (`act_` + 8) are its `prefix`, used to tell keys apart in lists.
- Only the SHA-256 of a key is stored (`api_keys.key_hash`). The full key is shown once, when it is created. A lost key cannot be recovered; make a new one.
- Every key has a `scope`:
  - `data` (default): every `/api/v1` route, embeds included. For servers, bots and scripts, where the key stays private.
  - `embed`: only `/api/v1/embed/*`; the JSON routes answer 403. For embed snippets, because a key in a snippet is visible to anyone viewing that page.
- Revoking sets `revoked_at`. The row is kept, and the key stops working on the next request.
- Every accepted request, cached embeds included, is counted in memory and written to `last_used_at` and `uses` about once a minute (`Public::flush`), so third-party page views don't each cost a database write. Counts from the last minute before a restart are lost.

### Sending a key

Any one of these, checked in this order:

| Where | Example |
|---|---|
| `Authorization` header | `Authorization: Bearer act_...` |
| `X-API-Key` header | `X-API-Key: act_...` |
| `key` query parameter | `/api/v1/builds?key=act_...` |

Use a header from servers and scripts. Embeds have to use `?key=`, because `<img>` and `<iframe>` cannot send headers.

```sh
curl -s -H "Authorization: Bearer $ACTIVITY_KEY" https://SITE/api/v1/summary | jq
```

## Conventions

- JSON keys are camelCase. Timestamps are UTC RFC 3339 strings with second precision and `Z`.
- **`url` on everything.** Every response and every item in it has `url`: the actiVIty page it describes (home page, `/builds`, `/builds/{id}`, `/activity`, `/activity?build={id}`). Anything built on the API should link to it. For events, `sourceUrl` is the link to the commit, release or tag in the build's repo; `url` is still the actiVIty activity page.
- Links are absolute. The origin is `SITE_URL` if set, else `X-Forwarded-Host` or `Host` plus `X-Forwarded-Proto` (`public_api::origin_from`). Those headers come from the client, so a host with anything but letters, digits and `.:-[]` becomes `localhost`, and any protocol but `https` becomes `http`. Set `SITE_URL` in production.
- Scores are computed on every request, like the rest of the site (see [../tracking/scoring.md](../tracking/scoring.md)).
- JSON responses send `Cache-Control: private, max-age=60`.
- CORS: `GET` from any origin, with the `Authorization` and `X-API-Key` headers allowed (`CorsLayer` in `public_api::router`), so browser code on another site can call the API. The key is what grants access. The editor key routes have no CORS headers.

## Errors

Errors are `{"error": "<sentence>"}` with the status code, like the rest of the API.

| Status | When |
|---|---|
| 401 | No key sent; the key is wrong; the key has been revoked. Each has its own message. |
| 403 | An `embed` key was used on a JSON route. |
| 404 | `/api/v1/builds/{id}` or a build card for an unknown build id; a build card path that does not end in `.svg`. |
| 429 | The key went over its rate limit. The message says how many seconds to wait. There is no `Retry-After` header. |
| 400 | Bad query values (e.g. `limit=abc`, `retired=yes`). This comes from Axum's extractor as plain text, not `{"error"}`. |
| 500 | Server error, fixed message. |

An embed that fails returns the JSON error, so the page shows a broken image or an error in the iframe.

## Rate limit

- `API_RATE_LIMIT` requests per minute per key (default 120, minimum 1). See [config.md](config.md).
- A fixed one-minute window per key (`Public::hit`), held in memory. Restarting the server resets the counts.
- Every JSON request counts. Embeds count only when they have to be rendered (see below).
- The limit is in `GET /api/v1` as `rateLimitPerMinute`.

## Endpoints

All are `GET` and need a key. Shapes below are TypeScript-style.

### `PublicBuild` (`public_build`)

The stable shape of a build, used by every endpoint that lists builds.

```ts
{
  id: string, name: string, author: string, avatarUrl: string | null,
  rank: number | null,          // 1..n over active builds with a score, else null
  score: number | null,         // 0-100, null = not enough data to score
  scoreDelta: number | null,    // change since the last different score
  confidence: "high" | "medium" | "low" | null,
  coverage: number | null,      // 0..1, share of score weight that was measured or rated
  status: string | null,        // "Playable", "In-Game", "Boots", "Menus", "Not Booting", "Private"
  verified: boolean,            // tested on the reference rig, false = estimated
  vendors: string[],            // "nvidia", "amd"
  os: string,                   // "windows" | "linux"
  summary: string,
  benchmark: { gpu: string | null, avgFps: number | null, referenceRig: boolean } | null,
  repo: { url: string, stars: number | null, lastEventAt: string | null, eventsLast7d: number } | null,
  updatedAt: string,
  retiredAt: string | null,     // set = the build no longer counts
  url: string                   // {origin}/builds/{id}
}
```

### `PublicEvent` (`public_event`)

```ts
{
  id: string, kind: "commit" | "release" | "tag" | "fork",
  title: string, actor: string | null,
  createdAt: string,
  timeIsEstimate: boolean,      // true when the time is when the tracker first saw it
  build: { id: string, name: string | null, url: string } | null,
  sourceUrl: string | null,     // the commit / release / tag in the build's repo
  url: string                   // {origin}/activity?build={id}, or {origin}/activity
}
```

### `GET /api/v1`

Index: what the API is and where things are.

```ts
{ name: "actiVIty public API", version: 1, url: string, rateLimitPerMinute: number,
  endpoints: { summary, builds, build, activity, embedTopSvg, embedTopHtml, embedBuildSvg: string } }
```

`endpoints` holds absolute URLs; `{id}` and `{key}` are placeholders to fill in.

### `GET /api/v1/summary`

One call for a widget or a bot status line.

```ts
{
  counts: { builds: number, verified: number, benchmarked: number, eventsLast7d: number },  // active builds only
  bestVerified: { nvidia: PublicBuild | null, amd: PublicBuild | null },  // highest-scoring verified build per GPU vendor
  top: PublicBuild[],             // top 5 active builds
  recentActivity: PublicEvent[],  // newest 10 events
  generatedAt: string,
  url: string                     // {origin}/
}
```

### `GET /api/v1/builds`

| Query | Type | Default | Effect |
|---|---|---|---|
| `retired` | `true` \| `false` | `false` | `true` also lists retired builds (after the active ones). |

```ts
{ builds: PublicBuild[], url: string }   // ranked order (api.md "Ranking"), url = {origin}/builds
```

### `GET /api/v1/builds/{id}`

Works for retired builds too. 404 for an unknown id.

```ts
PublicBuild & {
  scoreParts: { key: string, weight: number, value: number | null, basis: "measured" | "rated" | "reported" | null }[] | null,
  latestBenchmark: {
    recordedAt: string, gpu, cpu, resolution, upscaling, frameGen, rayTracing: string | null,
    avgFps: number | null, low1Fps: number | null, totalFrames: number | null
  } | null,
  history: { recordedAt: string, score: number | null, status: string, verified: boolean, reason: string | null }[],  // oldest first
  recentActivity: PublicEvent[]   // newest 20 events from the build's repo
}
```

`history` scores every recorded state with the build's current benchmark, so it changes when the scoring formula does (scores are never stored). Part keys and weights are explained on the site's `/method` page and in [../tracking/scoring.md](../tracking/scoring.md).

### `GET /api/v1/activity`

| Query | Type | Default | Effect |
|---|---|---|---|
| `build` | string | none | Only events from this build's repo. |
| `kind` | string | none | `commit`, `release`, `tag` or `fork` (not validated). `tag` lists every known tag once; one that has a release comes with the release's `id` and date. Without `kind`, that release is listed as `release`. |
| `before` | string | none | Cursor: only events with `createdAt` before this. |
| `beforeId` | string | none | Send with `before` (URL-encoded) so events that share its timestamp are not skipped. Without `before` it does nothing. |
| `limit` | int | 25 | Clamped to 1..100. |

```ts
{ events: PublicEvent[],          // newest first
  nextBefore: string | null,      // pass as ?before= for the next page; null = no more
  nextBeforeId: string | null,    // pass as &beforeId= along with before
  url: string }                   // {origin}/activity, or {origin}/activity?build={id}
```

Pass both cursor fields back to get every event. `before` alone still works, but skips events that share the boundary `createdAt`. Both activity endpoints use `event_page()` in `server/src/api.rs`.

## Embeds

Cards for other sites, in NCF Mesh & Grain style (flat panel, 1px border, the site's token colours), no JavaScript.

| Path | Type | What |
|---|---|---|
| `/api/v1/embed/top.svg` | `image/svg+xml` | Leaderboard: rank, name, author, status, score. 420 px wide; height grows with rows. |
| `/api/v1/embed/top.html` | `text/html` | The same leaderboard as a page for an `<iframe>`. Every row links to its build page, header and footer to the home page, all with `target="_blank"`. Fits widths down to 300 px. |
| `/api/v1/embed/builds/{id}.svg` | `image/svg+xml` | One build, 420x140: name, author, rank, score, status, verified or estimated, confidence. Works for retired builds. |

| Query | Applies to | Values |
|---|---|---|
| `key` | all | Required (headers also work, but `<img>` and `<iframe>` cannot send them). |
| `theme` | all | `dark` (default) or `light`. Anything else gives dark. |
| `limit` | `top.svg`, `top.html` | Rows, 1..10, default 5. |

SVGs shown with `<img>` cannot be clicked, so wrap them in a link to actiVIty.

### Caching

Embeds load on every visit to the page they sit on, so:

- Each rendered card is cached in memory for 60 seconds (`EMBED_TTL`), per card, theme and limit (and origin for `top.html`), shared by all keys.
- A cached card is served without counting against the key's rate limit. The key is still checked, so a revoked key stops working at once, and `uses` still goes up.
- Only a render (cache miss) counts against the limit.
- Embed responses send `Cache-Control: public, max-age=60` and `Access-Control-Allow-Origin: *`. If your nginx `/api/` block adds `no-store` (the [../ops/deploy.md](../ops/deploy.md) example does), give `/api/v1/embed/` its own location without it (shown there) so browsers can keep cards for that minute.

### Snippets

Replace `SITE` with the site's address (e.g. `https://activity.example`) and `KEY` with the key.

Leaderboard image:

```html
<a href="SITE/" target="_blank" rel="noopener"><img src="SITE/api/v1/embed/top.svg?key=KEY" alt="Top GTA VI PC builds on actiVIty" width="420"></a>
```

Light theme, 3 rows: `SITE/api/v1/embed/top.svg?key=KEY&theme=light&limit=3`.

One build (replace `BUILD_ID`, the id from `/api/v1/builds` or the build page's address):

```html
<a href="SITE/builds/BUILD_ID" target="_blank" rel="noopener"><img src="SITE/api/v1/embed/builds/BUILD_ID.svg?key=KEY" alt="BUILD_ID on actiVIty" width="420" height="140"></a>
```

Leaderboard iframe (rows are clickable):

```html
<iframe src="SITE/api/v1/embed/top.html?key=KEY&limit=5" title="Top GTA VI PC builds on actiVIty" width="420" height="340" style="border:0;max-width:100%" loading="lazy"></iframe>
```

Adjust `height` for the row count (about 48 px per row plus 100 px for header and footer).

**A key in an embed snippet is public.** Anyone who views the page can read it from the HTML. Use an `embed` key there, so it cannot open the JSON routes, and give each embedding site its own key, named after the site, so you can see its use in `keys list` and revoke it alone if it is abused.

## Key management (site owner)

### With the editor API

Needs `EDITOR_TOKEN` set on the server (403 if unset, 401 if the token is wrong), and a reverse proxy that passes `POST`/`DELETE` on `/api/editor/` through. Neither is the case on activity.wtf yet, so keys can't be made or revoked over the web there (see [../ops/deploy.md](../ops/deploy.md#gotchas--known-inconsistencies)). See [config.md](config.md).

```sh
# Create: the response is the only time the key is shown
curl -s -X POST https://SITE/api/editor/keys \
  -H "Authorization: Bearer $EDITOR_TOKEN" -H "Content-Type: application/json" \
  -d '{"name":"Example fan site", "scope":"embed"}'
# -> { "id": 3, "name": "Example fan site", "scope": "embed", "key": "act_...", "note": "Copy this key now. ..." }

# List: id, name, scope, prefix, createdAt, revokedAt, lastUsedAt, uses (never the key)
curl -s https://SITE/api/editor/keys -H "Authorization: Bearer $EDITOR_TOKEN"
# -> { "keys": [ { "id": 3, "name": "...", "prefix": "act_1a2b3c4d", ... } ] }

# Revoke
curl -s -X DELETE https://SITE/api/editor/keys/3 -H "Authorization: Bearer $EDITOR_TOKEN"
# -> { "revoked": true }   (false = no such key, or already revoked)
```

`name` is required, 1 to 80 characters: say who the key is for. `scope` is `data` (default) or `embed`; anything else is a 400.

### With the CLI on the server

`activity-server keys new [--embed] <name>` (`--embed` makes an embed-only key; same name check as the API), `keys list` (one JSON object per line) and `keys revoke <id>`. It opens the database from `DATABASE_URL` (and runs migrations and the seed check, like every start), does the one thing and exits. The running server does not need to stop.

On the production server (auto-deploy layout: binary `/opt/activity/current/activity-server`, user `activity`, env file `/etc/activity/activity.env` with `DATABASE_URL=sqlite:///var/lib/activity/activity.db`, from `deploy/activity.service` and `deploy/server-setup.sh`):

```sh
sudo systemd-run --wait --pipe --quiet --uid=activity --gid=activity \
  -p EnvironmentFile=/etc/activity/activity.env -p WorkingDirectory=/var/lib/activity \
  /opt/activity/current/activity-server keys new "Example fan site"
```

Swap the last arguments for `keys list` or `keys revoke 3`. Run it as the `activity` user so the database files keep their owner. `--pipe` shows the output in the terminal instead of the journal.

Locally, from `server/`: `cargo run -- keys new "Test"` (uses `./activity.db`).

## How to change things

- Add a field: add it to `public_build` or `public_event` (or the endpoint's `json!`), then to the shapes above. Never rename or remove a field in `/api/v1`; that needs `/api/v2`.
- Add an endpoint: register it on the `v1` router in `public_api::router` (so it gets the CORS layer), call `authorize(&st, &h, &q, Need::Data, true)` first (`Need::Embed` for an embed), give every item a `url`, return with `ok(...)` for the cache header. Document it here.
- Change card looks: `server/src/embed.rs`. Colours come from the `DARK` / `LIGHT` palettes, which mirror the site's tokens; follow [../design/README.md](../design/README.md).

## Gotchas

- The rate-limit counters and the embed cache live in memory in one process. A restart clears both.
- The embed cache key does not include the key, so for up to 60 seconds two sites can see the same rendered card. Cards hold no per-key data, so this is only a freshness note.
- `uses` counts cached embed hits too, so it measures page views of an embed, not renders. It lags by up to a minute.
- `kind`, `before` and `beforeId` on `/api/v1/activity` are not validated; a bad value just returns no events.

## Related

- [api.md](api.md) - the site's own `/api/*` routes and shared shapes
- [database.md](database.md#api_keys) - `api_keys` table
- [config.md](config.md) - `API_RATE_LIMIT`, `SITE_URL`, `EDITOR_TOKEN`
- [../tracking/scoring.md](../tracking/scoring.md) - what the score, coverage and confidence mean
- [../ops/deploy.md](../ops/deploy.md), [../ops/auto-deploy.md](../ops/auto-deploy.md) - server layout
