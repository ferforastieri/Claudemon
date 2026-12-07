#!/usr/bin/env bash
set -euo pipefail

: "${DATABASE_URL:?Defina DATABASE_URL}"
BACKUP_DIR="${BACKUP_DIR:-/var/backups/claudemon}"
RETENTION_DAYS="${BACKUP_RETENTION_DAYS:-14}"

umask 077
mkdir -p "$BACKUP_DIR"

timestamp="$(date -u +%Y%m%dT%H%M%SZ)"
final="$BACKUP_DIR/claudemon-$timestamp.dump"
partial="$final.partial"

pg_dump \
    --format=custom \
    --no-owner \
    --no-privileges \
    --dbname="$DATABASE_URL" \
    --file="$partial"

pg_restore --list "$partial" >/dev/null
mv "$partial" "$final"
sha256sum "$final" > "$final.sha256"

find "$BACKUP_DIR" -type f \( -name 'claudemon-*.dump' -o -name 'claudemon-*.dump.sha256' \) -mtime +"$RETENTION_DAYS" -delete

printf 'backup ok: %s\n' "$(basename "$final")"
