#!/usr/bin/env bash
set -euo pipefail

: "${RESTORE_DATABASE_URL:?Defina RESTORE_DATABASE_URL}"
dump="${1:?Uso: restore-postgres.sh /caminho/arquivo.dump}"

if [ -n "${DATABASE_URL:-}" ] && [ "$RESTORE_DATABASE_URL" = "$DATABASE_URL" ]; then
    echo "RESTORE_DATABASE_URL não pode ser igual a DATABASE_URL." >&2
    exit 1
fi

if [ -f "$dump.sha256" ]; then
    (cd "$(dirname "$dump")" && sha256sum -c "$(basename "$dump.sha256")") >/dev/null
fi

pg_restore \
    --clean \
    --if-exists \
    --no-owner \
    --no-privileges \
    --dbname="$RESTORE_DATABASE_URL" \
    "$dump"

printf 'restore ok: %s\n' "$(basename "$dump")"
