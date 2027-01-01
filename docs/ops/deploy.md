# Deploy

Production shape (one Rust binary + static web build + one SQLite file) and the recommended Oracle Cloud VM + nginx + systemd setup.

> Read this when: you are deploying, upgrading or backing up the production server, or changing anything that affects runtime config.

**Status: deploys are automated.** Every push to `main` is built, checked and shipped by `.github/workflows/deploy.yml` with the systemd units and scripts in `deploy/`; setup, secrets and failure handling are in [auto-deploy.md](auto-deploy.md). With auto-deploy, the binary and web build live in `/opt/activity/releases/<id>/` behind the symlink `/opt/activity/current` (not `/opt/activity/activity-server` and `/opt/activity/web` as in the manual layout below), and steps 2 to 4 below are done by `deploy/server-setup.sh`. nginx and TLS (steps 1, 5, 6) are still yours to set up; no nginx config is in the repo. Whether the server is live is not recorded here.

## Key files

| Path | What it does |
|---|---|
| `server/src/main.rs` | Reads env vars, opens SQLite (`create_if_missing`, WAL, foreign keys, 5 s busy timeout, pool of 8), runs migrations, seeds if empty, spawns loops, serves `/api` + `ServeDir(WEB_DIR)` with fallback `og::shell` (index.html with per-route link-preview tags), gzip (`CompressionLayer`), request tracing, binds `BIND`. |
| `server/src/api.rs` | `router()`: `/api/health` (plain `ok`), the read endpoints, and the editor endpoints (`/api/editor/builds/{id}/snapshots`, `/api/editor/sync`, `/api/editor/news`, `/api/editor/news/{id}`). |
| `server/src/og.rs` | HTML shell for every page route with Open Graph / Twitter tags; needs `SITE_URL` or forwarded host/proto headers for absolute URLs. |
| `server/.env.example` | Example production env (paths `/var/lib/activity/activity.db`, `/opt/activity/web`). |
| `server/migrations/*.sql` | Embedded via `sqlx::migrate!`; pending ones applied at every start (`0001_init` through `0006_api_keys`). |
| `research/buildwatch/builds.json` | Embedded via `include_str!` in `server/src/seed.rs`. |
| `web/vite.config.ts` | adapter-static with `fallback: 'index.html'`, `appDir: '_app'`. |

## Production shape

| Piece | Location (recommended) | Notes |
|---|---|---|
| Binary | `/opt/activity/activity-server` | From `server/target/release/activity-server`. Contains migrations and seed data. |
| Web build | `/opt/activity/web/` (`WEB_DIR`) | Copy of `web/build/` after `pnpm build`. Hashed assets in `_app/immutable/`. |
| Database | `/var/lib/activity/activity.db` (+ `-wal`, `-shm`) | `DATABASE_URL=sqlite:///var/lib/activity/activity.db`. Must be on local disk (WAL needs shared memory; no NFS). |
| Env file | `/etc/activity/activity.env` (mode 0640) | Loaded by systemd `EnvironmentFile=`; the binary does not read `.env` itself. |
| Listener | `127.0.0.1:8080` (`BIND`) | Plain HTTP, localhost only; nginx terminates TLS. |

No Node runtime, no external DB, no Redis. Outbound HTTPS is needed for GitHub/Gitea polling, the Discord invite endpoint and (optionally) the X API.

## Environment variables

Read in `server/src/main.rs` via `var()` (empty or whitespace-only values count as unset).

| Variable | Default | Production value / notes |
|---|---|---|
| `BIND` | `127.0.0.1:8080` | Keep on loopback behind nginx. |
| `DATABASE_URL` | `sqlite://activity.db` (relative to CWD) | `sqlite:///var/lib/activity/activity.db` |
| `WEB_DIR` | `../web/build` (relative to CWD) | `/opt/activity/web` |
| `SITE_URL` | unset (request host) | `https://activity.example.org`. Absolute URLs in link previews. Set it, or forward `Host` and `X-Forwarded-Proto` from nginx. |
| `GITHUB_TOKEN` | unset | Fine-grained, public read only. Without it polling is hourly. |
| `POLL_SECONDS` | 300 with token, 3600 without | |
| `TRACKER` | on | `off` disables tracker, X news and Discord loops. |
| `EDITOR_TOKEN` | unset | Enables `/api/editor/*` (snapshots, sync, pinning X posts, public API keys) with `Authorization: Bearer ...`. Use a long random value. |
| `BOT_TOKEN` | unset | The tester bot's own token for its three routes. The nginx rule that lets only the bot in is in [../backend/bot-publish.md](../backend/bot-publish.md#turning-it-on). |
| `X_BEARER_TOKEN` | unset | Optional; X API bills per post read. Without it, pin posts with `POST /api/editor/news`. |
| `X_HANDLES` | `nathanRdev,tlafinas` | Comma-separated, `@` stripped. |
| `X_POLL_SECONDS` | 1800 | |
| `DISCORD_INVITE` | `V3PH3NQwAy` | Invite code for the banner. |
| `API_RATE_LIMIT` | `120` | Requests per minute per key on the public `/api/v1` ([../backend/public-api.md](../backend/public-api.md)). |
| `RUST_LOG` | `info,sqlx=warn` | `tracing_subscriber` env filter. |

`X_BEARER_TOKEN`, `X_HANDLES`, `X_POLL_SECONDS` and `DISCORD_INVITE` are missing from `server/.env.example`; add them to the env file by hand if you need non-defaults.

## Recommended setup: OCI VM + systemd + nginx + certbot

### 1. VM

- An OCI Compute instance (Ubuntu 24.04 or Oracle Linux). The Always Free shape is usually Ampere A1 (**aarch64**): build the binary on the VM itself or cross-compile for `aarch64-unknown-linux-gnu`; an x86_64 binary will not run there.
- Open TCP 80 and 443 in the subnet's Security List / NSG **and** in the host firewall (OCI Ubuntu images ship iptables rules that only allow 22; add rules for 80/443 and persist them, or use `firewalld` on Oracle Linux).
- Packages: `nginx`, `certbot`, `python3-certbot-nginx`, `sqlite3`.
- Check the binary's dynamic deps with `ldd activity-server` (reqwest uses rustls, so no OpenSSL; sqlx's `sqlite` feature normally compiles SQLite in).

### 2. User and directories

```sh
sudo useradd --system --home /var/lib/activity --shell /usr/sbin/nologin activity
sudo mkdir -p /opt/activity/web /etc/activity /var/backups/activity
sudo chown activity:activity /var/backups/activity
```

### 3. Env file `/etc/activity/activity.env`

```sh
BIND=127.0.0.1:8080
DATABASE_URL=sqlite:///var/lib/activity/activity.db
WEB_DIR=/opt/activity/web
GITHUB_TOKEN=github_pat_...
POLL_SECONDS=300
EDITOR_TOKEN=<long random string>
TRACKER=on
DISCORD_INVITE=V3PH3NQwAy
# X_BEARER_TOKEN=
RUST_LOG=info,sqlx=warn
```

`sudo chown root:activity /etc/activity/activity.env && sudo chmod 0640 /etc/activity/activity.env`

### 4. systemd unit `/etc/systemd/system/activity.service`

```ini
[Unit]
Description=actiVIty server (API, tracker, static web)
After=network-online.target
Wants=network-online.target

[Service]
Type=simple
User=activity
Group=activity
EnvironmentFile=/etc/activity/activity.env
WorkingDirectory=/var/lib/activity
ExecStart=/opt/activity/activity-server
Restart=on-failure
RestartSec=5
# Creates /var/lib/activity owned by User=
StateDirectory=activity
StateDirectoryMode=0750
# Hardening
NoNewPrivileges=true
ProtectSystem=strict
ProtectHome=true
PrivateTmp=true
ReadWritePaths=/var/lib/activity
ProtectKernelTunables=true
ProtectControlGroups=true
RestrictSUIDSGID=true
LockPersonality=true

[Install]
WantedBy=multi-user.target
```

```sh
sudo systemctl daemon-reload
sudo systemctl enable --now activity
journalctl -u activity -f          # expect "listening on http://127.0.0.1:8080"
curl -s http://127.0.0.1:8080/api/health   # ok
```

First start creates and seeds the DB. A one-off tracker run: `sudo systemd-run --wait --uid=activity --gid=activity -p EnvironmentFile=/etc/activity/activity.env /opt/activity/activity-server sync` (or `POST /api/editor/sync` with the editor token).

### 5. nginx `/etc/nginx/sites-available/activity` (symlink into `sites-enabled`)

Proxy everything to the binary (it already handles the HTML shell, link-preview tags and gzip); add cache headers per path. Forward `Host` and `X-Forwarded-Proto` on every proxied location (or set `SITE_URL`), otherwise link previews point at `http://127.0.0.1:8080/og/...`.

```nginx
server {
    listen 80;
    listen [::]:80;
    server_name activity.example.org;   # replace

    # certbot --nginx adds the 443 server and the redirect below this line.

    client_max_body_size 1m;

    location / {
        proxy_pass http://127.0.0.1:8080;
        proxy_http_version 1.1;
        proxy_set_header Host $host;
        proxy_set_header X-Real-IP $remote_addr;
        proxy_set_header X-Forwarded-For $proxy_add_x_forwarded_for;
        proxy_set_header X-Forwarded-Proto $scheme;
        # HTML shell for page routes. The server already sends Cache-Control: no-cache on it;
        # adding it here too is harmless but would also cover any other unhashed file under /.
    }

    # Content-hashed SvelteKit output (JS, CSS, fonts): cache for a year
    location /_app/immutable/ {
        proxy_pass http://127.0.0.1:8080;
        proxy_set_header Host $host;
        add_header Cache-Control "public, max-age=31536000, immutable" always;
    }

    # Small unhashed static files, including link-preview cards
    location ~ ^/(favicon\.svg|robots\.txt|og/.+\.jpg)$ {
        proxy_pass http://127.0.0.1:8080;
        proxy_set_header Host $host;
        add_header Cache-Control "public, max-age=86400" always;
    }

    # Embeddable cards for other sites: the app sends Cache-Control: public, max-age=60
    location /api/v1/embed/ {
        proxy_pass http://127.0.0.1:8080;
        proxy_http_version 1.1;
        proxy_set_header Host $host;
        proxy_set_header X-Real-IP $remote_addr;
        proxy_set_header X-Forwarded-For $proxy_add_x_forwarded_for;
        proxy_set_header X-Forwarded-Proto $scheme;
    }

    # Live data: never cache
    location /api/ {
        proxy_pass http://127.0.0.1:8080;
        proxy_http_version 1.1;
        proxy_set_header Host $host;
        proxy_set_header X-Real-IP $remote_addr;
        proxy_set_header X-Forwarded-For $proxy_add_x_forwarded_for;
        proxy_set_header X-Forwarded-Proto $scheme;
        add_header Cache-Control "no-store" always;
    }

    # Optional: limit the editor API to known addresses on top of the bearer token
    # location /api/editor/ { allow 203.0.113.10; deny all; proxy_pass http://127.0.0.1:8080; }
}
```

Alternative: let nginx serve `/opt/activity/web` directly and proxy only `/api/`. Faster for static files, but `try_files $uri /index.html` would serve the raw shell and **lose the per-route link-preview tags** from `og.rs`. If you do this, use `try_files $uri @app;` with `location @app { proxy_pass http://127.0.0.1:8080; ... }` so page routes still go to the binary.

### 6. TLS with certbot

```sh
sudo nginx -t && sudo systemctl reload nginx
sudo certbot --nginx -d activity.example.org --redirect
sudo systemctl list-timers | grep certbot     # renewal timer is installed by the package
```

## Backups (WAL-safe)

The DB runs in WAL mode, so committed data can sit in `activity.db-wal`. **Copying only `activity.db` while the server runs can produce a stale or corrupt copy.** Use SQLite's online backup:

```sh
sudo -u activity sqlite3 /var/lib/activity/activity.db \
  ".backup '/var/backups/activity/activity-$(date +%F-%H%M).db'"
# or: sqlite3 /var/lib/activity/activity.db "VACUUM INTO '/var/backups/activity/activity-$(date +%F).db'"
sudo -u activity sqlite3 /var/backups/activity/activity-<stamp>.db "PRAGMA integrity_check;"
```

Schedule it with a systemd timer (in the repo as `deploy/activity-backup.service` and `deploy/activity-backup.timer`, installed by `deploy/server-setup.sh`; the version there keeps timestamped files and also runs before every deploy):

```ini
# /etc/systemd/system/activity-backup.service
[Service]
Type=oneshot
User=activity
ExecStart=/bin/sh -c 'sqlite3 /var/lib/activity/activity.db ".backup /var/backups/activity/activity-$(date +%%F).db" && find /var/backups/activity -name "activity-*.db" -mtime +14 -delete'

# /etc/systemd/system/activity-backup.timer
[Timer]
OnCalendar=daily
Persistent=true
[Install]
WantedBy=timers.target
```

Copy backups off the VM too (OCI Object Storage via `oci os object put`, or `rsync` elsewhere).

**Restore:** `systemctl stop activity`; move the current `activity.db`, `activity.db-wal`, `activity.db-shm` aside; copy the backup to `/var/lib/activity/activity.db`; `chown activity:activity`; `systemctl start activity`.

## Upgrade steps

With auto-deploy these happen on every push to `main` (see [auto-deploy.md](auto-deploy.md)). The manual steps below are for a server without it.

1. Build: `cd web && pnpm install --frozen-lockfile && pnpm build`; `cd server && cargo build --release` (on the VM or for its architecture).
2. Back up the DB (above). Migrations run automatically on start and are forward-only; the backup is your rollback.
3. Stage: copy the binary to `/opt/activity/activity-server.new` and `web/build/` to `/opt/activity/web.new/`.
4. Swap: `systemctl stop activity`; `mv` the old binary and web dir to `*.prev`; `mv` the `.new` ones into place; `systemctl start activity`.
5. Verify: `curl -s 127.0.0.1:8080/api/health` -> `ok`; `journalctl -u activity -n 50`; load the site and a build page through nginx.
6. Rollback: restore `*.prev` and, if a migration ran, the DB backup.

Downtime is a few seconds. Old browser tabs keep working for the hashed assets they already loaded; new `_app/immutable/` names appear only after `index.html` is refetched (hence `no-cache` on it).

## How to change X

- **New env var**: read it in `server/src/main.rs`, add to `server/.env.example`, the top-level `README.md` table, this file's table, and the production env file.
- **Change port**: `BIND` in the env file and `proxy_pass` in nginx (and `web/vite.config.ts` only for dev).
- **Move the DB**: stop the service, move all three `activity.db*` files together, update `DATABASE_URL`, start.

## Gotchas / known inconsistencies

- **activity.wtf (as of 2026-12-09):** nginx there allows only `GET`/`HEAD` and `EDITOR_TOKEN` is not set, so the editor routes (`POST`/`DELETE` on `/api/editor/...`, including `/api/editor/keys`) return 405 or 403. Making or revoking keys over the web needs `EDITOR_TOKEN` set and nginx allowing `POST`/`DELETE` on `/api/editor/`. Its nginx also never adds `Cache-Control: no-store` to `/api/`, so the separate `/api/v1/embed/` location above is not needed there: the app's own `public, max-age=60` already gets through.
- No `.env` loading in the binary; `server/.env.example`'s "Copy to .env" works only via `EnvironmentFile=` or shell export.
- `server/.env.example` omits `X_BEARER_TOKEN`, `X_HANDLES`, `X_POLL_SECONDS`, `DISCORD_INVITE` (it does have `SITE_URL`).
- The top-level `README.md` "Why SQLite" says it "backs up by copying one file". With WAL that is only safe when the server is stopped; use `.backup`.
- The server sets `Cache-Control: no-cache` only on the HTML shell (`og::shell`); nothing else (tower-http `set-header` and `cors` features are enabled in `server/Cargo.toml` but not used in `server/src`); caching is entirely up to nginx.
- Unknown `/api/...` paths fall through to `og::shell` and return `index.html` (200, "Page not found" preview tags) rather than a JSON 404.
- Relative defaults (`sqlite://activity.db`, `../web/build`) depend on the working directory; always set absolute paths in production.
- If `TRACKER=off`, the Discord banner and X news never refresh either.

## Related

- [README.md](README.md)
- [auto-deploy.md](auto-deploy.md)
- [local-dev.md](local-dev.md)
- [preview-build.md](preview-build.md)
- [../backend/config.md](../backend/config.md)
- [../backend/database.md](../backend/database.md)
- [../backend/api.md](../backend/api.md)
- [../tracking/tracker.md](../tracking/tracker.md)
