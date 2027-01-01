# Results from the tester bot

The tester bot ("Bot 2") collects testers' runs in Discord and publishes them here. **Approval happens in the bot**, before anything is sent; the site checks only the token, so whoever holds it can publish. The bot gets its own, `BOT_TOKEN`: it opens the three routes below and nothing else (no snapshots, API keys, news, sync or review list). `EDITOR_TOKEN` works here too. Code: `server/src/bot_publish.rs`, table `bot_bundles` ([database.md](database.md#bot_bundles)).

Nothing sent here changes a score, a rank, the FPS tags or frame pacing:

- **New build**: listed without a score or rank until `builds.json` or a snapshot gives it one. `origin` is `tester-bot`. To add it to `builds.json` later, use the same id, otherwise it is listed twice.
- **Benchmarks**: shown on the build page as "PC 2", "PC 3"... after ours. The newest bundle replaces the one before. A build with no run of ours shows the testers' first run as PC 1.
- **Integrity**: shown where `builds.json` has no `fair.integrity`. Our own check stays. The bot's bundle has G1 to G4 only, so it never decides gate 0; a build that failed gate 0 answers `build_retired`.

## Contract

`Authorization: Bearer <BOT_TOKEN>`. `Idempotency-Key` and `X-Bundle-Sha256` are both the bundle's hash: SHA-256 of its compact, sorted-key JSON without the top-level `generated_at`. The body is the whole bundle, up to 16 MB:

```json
{ "kind": "build_entry | benchmark | integrity", "site_build_id": null, "payload": {}, "generated_at": 1766188800 }
```

`site_build_id` must be the id in the address (null for a new build). Other top-level fields are part of the hash and otherwise ignored.

| Route | `kind` | Created | Sent again |
|---|---|---|---|
| `POST /api/editor/builds` | `build_entry` | 201 `{ site_build_id }` | 200 `{ site_build_id, deduplicated: true }` |
| `POST /api/editor/builds/{id}/benchmarks` | `benchmark` | 201 `{ ok: true }` | 200 `{ deduplicated: true }` |
| `PUT /api/editor/builds/{id}/integrity` | `integrity` | 200 `{ ok: true }` | 200 `{ deduplicated: true }` |

Only the first route answers with a build id: the bot saves any `site_build_id`, `id` or `existing_id` it gets as the build's id.

Refusals are `{ error, detail }`:

| Status | `error` |
|---|---|
| 400 | `missing_idempotency_headers`, `invalid_json`, `bundle_sha_mismatch`, `wrong_bundle`, `missing_generated_at`, `invalid_repo_url`, `invalid_gates`, `gate_penalty_mismatch`, `gate_totals_mismatch`, `no_usable_runs` |
| 401, 403 | `unauthorized` (wrong token), `publishing_off` (no token set on the server) |
| 404 | `build_not_found` |
| 409 | `duplicate_build` with `existing_id` (the repository is already on the site, retired builds included, whatever the release), `stale_bundle` (a newer one of its kind is here), `idempotency_key_conflict` (the two headers differ), `build_retired` |

### What is read from the payload

- **New build**: `repoUrl` (a public `https://host/owner/name`), `name`, `details`, `vendors`, `platforms`. The id is the repository name as a slug, with the owner in front when taken.
- **Benchmarks**: each of `observations[]` with a console (`S` or `X`), a graphics card and an FPS above 0. Series S FPS and frame times come from the pass `openworld-rtoff` (ray tracing at its lowest, as in every other run on the site), Series X from `openworld` (ray tracing on, the console's own setting; the run is labelled "ray tracing on", and is not comparable with the site's other Series X runs). A run with `observation.ray_tracing` = `console` (Freecam) had the console's ray tracing on Series S too and is labelled the same way. `observation.commit` and `observation.settings` (`held`, `partly` or `unchecked`: whether the kit could confirm the console's settings) are added to the run's note; both may be missing. Without that pass, the FPS is the observation's `fps` and ray tracing shows as not recorded. A tester's Series X run is put beside their Series S run of the same release.
- **Integrity**: `gates` g1 to g4, each `pass`, `fail`, `warn`, `unchecked`, `skip` or `error`. The site works out the penalties itself (3 for a failed G1, 3 for a failed G2) and refuses other numbers in `gate_penalties`, also inside `client_totals`. The page shows `warn`, `unchecked`, `skip` and `error` as "hold".

Only what the page shows is stored. Testers' Discord ids, logs and raw files are dropped.

## Turning it on

1. Set `BOT_TOKEN` in the server's env file (`openssl rand -hex 32`) and restart. Leave `EDITOR_TOKEN` as it is; the bot never needs it.
2. Let nginx pass the three routes, from the bot's address only. On activity.wtf nginx passes only `GET`/`HEAD`, so until this is added none of it is reachable from the internet. Every other editor route stays blocked:

```nginx
# In the HTTPS server block. Replace 203.0.113.10 with the bot server's outgoing address.
location ~ ^/api/editor/builds(/[A-Za-z0-9-]+/(benchmarks|integrity))?$ {
    allow 203.0.113.10;
    deny all;
    client_max_body_size 16m;
    proxy_pass http://127.0.0.1:8080;
    proxy_http_version 1.1;
    proxy_set_header Host $host;
}
```

Run `nginx -t` before reloading. If the site is behind another proxy or CDN, `allow` sees that proxy's address, not the bot's.

To shut the bot out, remove `BOT_TOKEN` and restart.
