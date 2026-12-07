#!/usr/bin/env bash
set -euo pipefail

APP_DIR="${APP_DIR:-/opt/claudemon}"
: "${APP_KEY:?APP_KEY is required}"
: "${DB_PASSWORD:?DB_PASSWORD is required}"
: "${CLOUDFLARE_ACCOUNT_ID:?CLOUDFLARE_ACCOUNT_ID is required}"
: "${CLOUDFLARE_TUNNEL_TOKEN:?CLOUDFLARE_TUNNEL_TOKEN is required}"
CLOUDFLARE_API_TOKEN="${CLOUDFLARE_API_TOKEN:-}"

DATABASE_URL="postgres://claudemon:${DB_PASSWORD}@127.0.0.1/claudemon"

install -d -m 0750 -o root -g claudemon /etc/claudemon
cat > /etc/claudemon/claudemon.env <<ENV
APP_NAME=Claudemon
APP_ENV=production
APP_KEY=${APP_KEY}
APP_DEBUG=false
APP_URL=https://claudemon.vira.ia.br

LOG_CHANNEL=stderr
LOG_LEVEL=info

DB_CONNECTION=postgres
DATABASE_URL=${DATABASE_URL}

SESSION_DRIVER=database
SESSION_LIFETIME=120
SESSION_ENCRYPT=true
SESSION_HTTP_ONLY=true
SESSION_SAME_SITE=lax
SESSION_TABLE=sessions

CACHE_STORE=database
DB_CACHE_TABLE=cache
DB_CACHE_LOCK_TABLE=cache_locks

QUEUE_CONNECTION=database
DB_QUEUE_TABLE=jobs
DB_QUEUE=default
DB_QUEUE_FAILED_TABLE=failed_jobs

BCRYPT_ROUNDS=12
FILESYSTEM_DISK=local
MAIL_MAILER=log
MAIL_FROM_ADDRESS=hello@claudemon.vira.ia.br
MAIL_FROM_NAME="Claudemon"
INERTIA_SSR=false

CLOUDFLARE_ACCOUNT_ID=${CLOUDFLARE_ACCOUNT_ID}
CLOUDFLARE_API_TOKEN=${CLOUDFLARE_API_TOKEN}
CLOUDFLARE_AI_GATEWAY_ID=
CLOUDFLARE_AI_MODEL=@cf/qwen/qwen3-30b-a3b-fp8
AI_CHAT_TIMEOUT=30
CLOUDFLARE_AI_EMBEDDING_MODEL=@cf/baai/bge-base-en-v1.5
ENV
chown root:claudemon /etc/claudemon/claudemon.env
chmod 0640 /etc/claudemon/claudemon.env

if ! runuser -u postgres -- psql -tAc "SELECT 1 FROM pg_roles WHERE rolname = 'claudemon'" | grep -q 1; then
    runuser -u postgres -- psql -v ON_ERROR_STOP=1 -c "CREATE ROLE claudemon LOGIN PASSWORD '${DB_PASSWORD}';"
else
    runuser -u postgres -- psql -v ON_ERROR_STOP=1 -c "ALTER ROLE claudemon PASSWORD '${DB_PASSWORD}';"
fi
if ! runuser -u postgres -- psql -tAc "SELECT 1 FROM pg_database WHERE datname = 'claudemon'" | grep -q 1; then
    runuser -u postgres -- createdb -O claudemon claudemon
fi
runuser -u postgres -- psql -d claudemon -v ON_ERROR_STOP=1 -c 'CREATE EXTENSION IF NOT EXISTS vector; CREATE EXTENSION IF NOT EXISTS pg_trgm;'

install -d -m 0750 -o claudemon -g claudemon /var/backups/claudemon
cat > /etc/claudemon/backup.env <<ENV
DATABASE_URL=${DATABASE_URL}
BACKUP_DIR=/var/backups/claudemon
BACKUP_RETENTION_DAYS=14
ENV
chown root:claudemon /etc/claudemon/backup.env
chmod 0640 /etc/claudemon/backup.env

install -m 0644 "$APP_DIR/deploy/systemd/claudemon-app.service" /etc/systemd/system/
install -m 0644 "$APP_DIR/deploy/systemd/claudemon-worker.service" /etc/systemd/system/
install -m 0644 "$APP_DIR/deploy/systemd/claudemon-backup.service" /etc/systemd/system/
install -m 0644 "$APP_DIR/deploy/systemd/claudemon-backup.timer" /etc/systemd/system/
install -m 0644 "$APP_DIR/deploy/systemd/cloudflared-claudemon.service" /etc/systemd/system/
install -m 0755 "$APP_DIR/scripts/backup-postgres.sh" "$APP_DIR/scripts/restore-postgres.sh" /opt/claudemon/scripts/

cat > /etc/cron.d/claudemon <<'CRON'
* * * * * claudemon set -a; . /etc/claudemon/claudemon.env; set +a; cd /opt/claudemon && ./claudemon schedule:run >/dev/null 2>&1
CRON
chmod 0644 /etc/cron.d/claudemon

install -d -m 0700 -o root -g root /etc/cloudflared
printf '%s' "$CLOUDFLARE_TUNNEL_TOKEN" > /etc/cloudflared/tunnel.token
chown root:root /etc/cloudflared/tunnel.token
chmod 0600 /etc/cloudflared/tunnel.token

chown -R claudemon:claudemon "$APP_DIR"
install -m 0755 "$APP_DIR/scripts/deploy-server.sh" /usr/local/sbin/claudemon-deploy

runuser -u claudemon -- bash -c "cd '$APP_DIR' && set -a && . /etc/claudemon/claudemon.env && set +a && ./claudemon migrate --force"

systemctl daemon-reload
systemctl enable claudemon-app claudemon-worker claudemon-backup.timer cloudflared-claudemon
systemctl restart claudemon-app claudemon-worker cloudflared-claudemon
systemctl start claudemon-backup.timer
