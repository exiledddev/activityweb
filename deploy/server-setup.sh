#!/usr/bin/env bash
# One-time server setup for auto-deploy. Run as root on the server from a checkout
# (or a copy) of this repo's deploy/ folder:
#
#   sudo bash deploy/server-setup.sh /path/to/deploy_key.pub
#
# Safe to re-run: it never overwrites /etc/activity/activity.env or the database.
# Creates:
#   - user `activity` (runs the server) and user `deploy` (GitHub Actions logs in as it)
#   - /opt/activity/{releases,incoming} owned by deploy, /etc/activity, /var/backups/activity
#   - systemd units activity.service, activity-backup.service, activity-backup.timer
#   - /etc/sudoers.d/activity-deploy (deploy may only back up and restart)
#   - /etc/activity/activity.env template (mode 0640) if missing
set -euo pipefail

[ "$(id -u)" = 0 ] || { echo "run as root (sudo)"; exit 1; }
HERE="$(cd "$(dirname "$0")" && pwd)"
PUBKEY_FILE="${1:-}"

echo "== packages"
if command -v apt-get >/dev/null; then
  apt-get update -q
  DEBIAN_FRONTEND=noninteractive apt-get install -y -q sqlite3 curl ca-certificates tar
elif command -v dnf >/dev/null; then
  dnf install -y -q sqlite curl ca-certificates tar
fi

echo "== users"
id activity >/dev/null 2>&1 || useradd --system --home /var/lib/activity --shell /usr/sbin/nologin activity
id deploy   >/dev/null 2>&1 || useradd --create-home --shell /bin/bash deploy

echo "== directories"
install -d -o deploy -g deploy -m 0755 /opt/activity /opt/activity/releases /opt/activity/incoming
install -d -o root -g activity -m 0750 /etc/activity
install -d -o activity -g activity -m 0750 /var/backups/activity

if [ -n "$PUBKEY_FILE" ]; then
  echo "== deploy SSH key"
  install -d -o deploy -g deploy -m 0700 /home/deploy/.ssh
  touch /home/deploy/.ssh/authorized_keys
  if ! grep -qxF "$(cat "$PUBKEY_FILE")" /home/deploy/.ssh/authorized_keys; then
    cat "$PUBKEY_FILE" >> /home/deploy/.ssh/authorized_keys
  fi
  chown deploy:deploy /home/deploy/.ssh/authorized_keys
  chmod 0600 /home/deploy/.ssh/authorized_keys
fi

echo "== env file"
if [ ! -f /etc/activity/activity.env ]; then
  cat > /etc/activity/activity.env <<'ENV'
# actiVIty server settings. Read by systemd (EnvironmentFile=), not by the binary.
# WEB_DIR is set in the unit (/opt/activity/current/web); don't set it here.
BIND=127.0.0.1:8080
DATABASE_URL=sqlite:///var/lib/activity/activity.db
SITE_URL=https://your-domain.example
GITHUB_TOKEN=
POLL_SECONDS=300
EDITOR_TOKEN=
BOT_TOKEN=
TRACKER=on
# X_BEARER_TOKEN=
# X_HANDLES=nathanRdev,tlafinas
# DISCORD_INVITE=V3PH3NQwAy
RUST_LOG=info,sqlx=warn
ENV
  echo "   wrote /etc/activity/activity.env: edit SITE_URL and tokens"
else
  echo "   /etc/activity/activity.env exists, left as is"
fi
chown root:activity /etc/activity/activity.env
chmod 0640 /etc/activity/activity.env

echo "== systemd units"
install -m 0644 "$HERE/activity.service"        /etc/systemd/system/activity.service
install -m 0644 "$HERE/activity-backup.service" /etc/systemd/system/activity-backup.service
install -m 0644 "$HERE/activity-backup.timer"   /etc/systemd/system/activity-backup.timer
systemctl daemon-reload
systemctl enable activity.service
systemctl enable --now activity-backup.timer

echo "== sudoers"
install -m 0440 "$HERE/sudoers-deploy" /etc/sudoers.d/activity-deploy.tmp
if visudo -cf /etc/sudoers.d/activity-deploy.tmp; then
  mv /etc/sudoers.d/activity-deploy.tmp /etc/sudoers.d/activity-deploy
else
  rm -f /etc/sudoers.d/activity-deploy.tmp
  echo "sudoers file failed validation"; exit 1
fi

echo
echo "Done. The service starts on the first deploy (there is no release yet)."
echo "Architecture of this server: $(uname -m)"
