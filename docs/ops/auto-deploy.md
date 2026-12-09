# Auto-deploy (GitHub Actions)

Every push to `main` builds the site and server, runs the checks, and deploys to the production server over SSH. This page is the one-time setup and how the pipeline behaves.

> Read this when: you set up the server for the first time, add or rotate deploy secrets, a deploy failed, or you change `.github/workflows/deploy.yml` or `deploy/`.

## Key files

| Path | What it does |
|---|---|
| `.github/workflows/deploy.yml` | Workflow `deploy`. Job `target` asks the server for `uname -m`; job `build-deploy` builds on a matching runner, runs `pnpm check`, `pnpm build`, `cargo test`, builds a static musl binary, packs `release.tgz` and runs `deploy/remote-deploy.sh` on the server. |
| `deploy/remote-deploy.sh` | Runs on the server as `deploy`: unpack, DB backup, symlink swap, restart, health check, automatic rollback, prune to 5 releases. |
| `deploy/server-setup.sh` | One-time root setup: users, directories, systemd units, sudoers, env file template. Safe to re-run. |
| `deploy/activity.service` | systemd unit. Runs `/opt/activity/current/activity-server` with `WEB_DIR=/opt/activity/current/web`. |
| `deploy/activity-backup.service`, `deploy/activity-backup.timer` | WAL-safe `sqlite3 .backup` into `/var/backups/activity/`, daily and before every deploy; keeps 14 days. |
| `deploy/sudoers-deploy` | Lets `deploy` run exactly `systemctl start activity-backup.service` and `systemctl restart activity.service`. |

## What a push to main does

1. **target**: if the deploy secrets are missing, it notes that and the run only builds and checks (on x86_64). Otherwise it SSHes in and reads the CPU architecture (`x86_64` or `aarch64`).
2. **build-deploy** on `ubuntu-24.04` or `ubuntu-24.04-arm` (native, free for public repos):
   - `pnpm install --frozen-lockfile`, `pnpm check`, `pnpm build` in `web/`.
   - `cargo test` and `cargo build --release --locked` for `<arch>-unknown-linux-musl`. The binary is fully static, so it runs on Ubuntu or Oracle Linux regardless of glibc version.
   - `release.tgz` = `activity-server` + `web/` (the contents of `web/build`).
   - Upload to `/opt/activity/incoming/<release-id>.tgz`, then `remote-deploy.sh <release-id>` (release id = UTC timestamp + short SHA).
3. **remote-deploy.sh** on the server:
   - Unpacks into `/opt/activity/releases/<release-id>/`.
   - `sudo systemctl start activity-backup.service` (backup of the live DB, skipped if there is no DB yet).
   - Atomically repoints `/opt/activity/current` and restarts `activity.service`.
   - Health check for up to 30 s: `GET /api/health` must return `ok` and `GET /` must return 200.
   - If it fails: repoints `current` to the previous release, restarts, and the workflow run fails (red X in GitHub).
   - Deletes all but the newest 5 releases.

Pushes that only touch `docs/**`, `brand/**` or `*.md` files don't deploy. Run it by hand from the Actions tab ("deploy" > "Run workflow"). Runs queue rather than overlap (`concurrency: deploy-production`).

The database (`/var/lib/activity/activity.db` and its `-wal`/`-shm` files) is never copied, replaced or deleted by a deploy. Migrations in a new binary run on its first start, as before. If the release carries a changed `research/buildwatch/builds.json`, that first start also applies it to the live DB, append-only (`seed::sync_if_changed`, see [../tracking/seed-data.md](../tracking/seed-data.md#syncing-a-changed-buildsjson)). The `deploy/remote-deploy.sh` backup taken just before is the way back.

### How activity.wtf actually deploys (2026-12-09)

The live server at activity.wtf does not use this pipeline. It runs its own `/usr/local/bin/activity-update` on a timer: every minute it pulls `main`, builds, swaps the release symlink and restarts the app. `deploy/remote-deploy.sh` is not used there, and the deploy secrets are not set in GitHub, which is why the workflow's deploy step reports that it is skipping. The workflow still builds and checks every push. The server script is not in this repo.

## Server layout

| Path | Owner | What |
|---|---|---|
| `/opt/activity/releases/<id>/` | `deploy` | One per deploy: `activity-server`, `web/`. |
| `/opt/activity/current` | `deploy` | Symlink to the live release. |
| `/opt/activity/incoming/` | `deploy` | Upload drop; tarballs are deleted after unpacking. |
| `/etc/activity/activity.env` | `root:activity` 0640 | Settings and tokens. Never touched by deploys. |
| `/var/lib/activity/` | `activity` | SQLite DB (systemd `StateDirectory`). |
| `/var/backups/activity/` | `activity` | `activity-YYYY-MM-DD-HHMMSS.db`, 14 days. |

## One-time setup

Do these once, on your own machine and over SSH on the server. Nobody else needs your keys or tokens.

### 1. Make a deploy SSH key (on your machine)

```sh
ssh-keygen -t ed25519 -N "" -C "activity-deploy" -f ./activity_deploy
```

This makes `activity_deploy` (private, goes into GitHub) and `activity_deploy.pub` (public, goes onto the server). Use it only for deploys.

### 2. Prepare the server

Copy the `deploy/` folder and the public key to the server, then run the setup script as root:

```sh
scp -r deploy activity_deploy.pub ubuntu@<server>:~/
ssh ubuntu@<server>
sudo bash ~/deploy/server-setup.sh ~/activity_deploy.pub
sudo nano /etc/activity/activity.env        # set SITE_URL, GITHUB_TOKEN, EDITOR_TOKEN, optional X_BEARER_TOKEN
```

Env file values (full list in [../backend/config.md](../backend/config.md)):

| Variable | Set it to |
|---|---|
| `SITE_URL` | Your public address, e.g. `https://activity.example.org`. Needed for link previews. |
| `GITHUB_TOKEN` | Fine-grained GitHub token with public read only. Without it the tracker polls hourly. |
| `EDITOR_TOKEN` | A long random string (`openssl rand -hex 32`). Turns on `/api/editor/*`. |
| `X_BEARER_TOKEN` | Optional, X API app token. Leave unset to pin posts by hand instead. |

`WEB_DIR` is set by the unit; leave it out of the env file. Then set up nginx and TLS as in [deploy.md](deploy.md#5-nginx-etcnginxsites-availableactivity-symlink-into-sites-enabled) (steps 1, 5 and 6; steps 2 to 4 are what `server-setup.sh` does).

If the server already ran the older manual layout (`/opt/activity/activity-server`, `/opt/activity/web`), re-running `server-setup.sh` replaces the unit with the release layout. The first deploy creates `current`; the DB stays where it is. Remove `WEB_DIR` from the env file (the unit's value wins anyway).

### 3. Record the server's host key (on your machine)

```sh
ssh-keyscan -p 22 <server-ip-or-name>
```

Check the fingerprint matches what the server shows (`ssh-keygen -lf /etc/ssh/ssh_host_ed25519_key.pub` on the server). The whole output goes into `DEPLOY_KNOWN_HOSTS`; it stops anyone from impersonating your server to the workflow.

### 4. Add the GitHub secrets

Repo **Settings > Secrets and variables > Actions > New repository secret**:

| Secret | Value | Required |
|---|---|---|
| `DEPLOY_HOST` | Server public IP or hostname. | yes |
| `DEPLOY_SSH_KEY` | Full contents of the private key file `activity_deploy`, including the `BEGIN`/`END` lines. | yes |
| `DEPLOY_KNOWN_HOSTS` | Output of `ssh-keyscan` from step 3. | yes |
| `DEPLOY_USER` | SSH user; defaults to `deploy`. | no |
| `DEPLOY_PORT` | SSH port; defaults to `22`. | no |

App tokens (`GITHUB_TOKEN`, `EDITOR_TOKEN`, `X_BEARER_TOKEN`) stay in `/etc/activity/activity.env` on the server, not in GitHub.

### 5. First deploy

Actions tab > "deploy" > "Run workflow" (or push to `main`). Then on the server:

```sh
systemctl status activity
journalctl -u activity -n 50
curl -s http://127.0.0.1:8080/api/health    # ok
```

## When a deploy fails

- **Red X at "target"**: SSH failed. Check `DEPLOY_HOST`, that `DEPLOY_KNOWN_HOSTS` matches the server, that the key is in `/home/deploy/.ssh/authorized_keys`, and that port 22 is open to the internet (GitHub runners have no fixed IP).
- **Red X at "web check" / "server tests"**: the code is broken; nothing was deployed and the site still runs the last good release.
- **Red X at "deploy" with `HEALTH CHECK FAILED`**: the new release didn't come up and was rolled back. Read `journalctl -u activity -n 100` on the server.
- **Rollback after a new migration**: sqlx refuses to start an older binary on a DB that has a migration it doesn't know. The log then says the rollback is unhealthy too. Restore the newest pre-deploy backup:

  ```sh
  sudo systemctl stop activity
  sudo -u activity mv /var/lib/activity/activity.db{,.failed}; sudo rm -f /var/lib/activity/activity.db-{wal,shm}
  sudo -u activity cp /var/backups/activity/activity-<newest>.db /var/lib/activity/activity.db
  sudo systemctl start activity
  ```

- **Roll back by hand** to any kept release: `sudo -u deploy ln -sfn /opt/activity/releases/<id> /opt/activity/current && sudo systemctl restart activity`. Or revert the commit on `main` and let it redeploy.

## Gotchas

- Rotating the deploy key: make a new pair, add the new `.pub` to `/home/deploy/.ssh/authorized_keys`, update `DEPLOY_SSH_KEY`, then remove the old line.
- Changing the env file needs `sudo systemctl restart activity`; deploys restart too, so new values also take effect on the next deploy.
- If you move the server to a different CPU type, nothing to change: `target` detects it on the next run.
- The pipeline runs the same checks as [local-dev.md](local-dev.md#checks-before-pushing), so a broken push to `main` never reaches the server, but it is still on `main`.

## Related

- [deploy.md](deploy.md) - production shape, nginx, TLS, backups
- [../backend/config.md](../backend/config.md) - every env var
- [local-dev.md](local-dev.md)
