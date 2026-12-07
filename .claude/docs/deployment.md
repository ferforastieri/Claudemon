# Deploy e backups

## Pré-requisitos

- Binário `claudemon` em `/opt/claudemon/claudemon`.
- Usuário `claudemon` e `/etc/claudemon/claudemon.env` (modo 600) com DATABASE_URL,
  APP_KEY, CLOUDFLARE_AI_* e demais segredos.
- PostgreSQL local; Caddy/nginx para TLS.

## Deploy

```sh
cargo build --release
sudo install -o claudemon -g claudemon -m 0755 target/release/claudemon /opt/claudemon/claudemon
sudo -u claudemon /opt/claudemon/claudemon migrate
sudo systemctl restart claudemon-app claudemon-worker
curl -fsS https://SEU_DOMINIO/up
```

Cron do scheduler (uma linha por servidor):

```cron
* * * * * cd /opt/claudemon && ./claudemon schedule:run >>/dev/null 2>&1
```

Rollback: mantenha o binário anterior, pare app/worker, reinstale, rode migrations
compatíveis e reinicie. Nunca reverta migration destrutiva sem restore.

## Backups

```sh
sudo install -o root -g root -m 0755 scripts/backup-postgres.sh scripts/restore-postgres.sh /opt/claudemon/scripts/
sudo install -m 0644 deploy/systemd/claudemon-backup.service deploy/systemd/claudemon-backup.timer /etc/systemd/system/
sudo systemctl daemon-reload
sudo systemctl enable --now claudemon-backup.timer
```

`/etc/claudemon/backup.env` (modo 600):

```sh
DATABASE_URL=postgres://...
BACKUP_DIR=/var/backups/claudemon
BACKUP_RETENTION_DAYS=14
```

Restore test (banco separado, nunca o de produção):

```sh
createdb claudemon_restore_test
RESTORE_DATABASE_URL=postgres://.../claudemon_restore_test   ./scripts/restore-postgres.sh /var/backups/claudemon/claudemon-....dump
psql "$RESTORE_DATABASE_URL" -c '\dt'
dropdb claudemon_restore_test
```

Registre a data do teste no PR/Issue. Dumps ficam 600 e não vão para logs.

## Segredos e limite atual

Segredos só em `/etc/claudemon/*.env`, nunca no repositório ou frontend. Observabilidade,
alertas e retenção de logs não fazem parte desta entrega; monitore `/up` externamente
se necessário.

## Checklist

- [ ] CI verde no commit implantado
- [ ] Backup mais recente íntegro e teste de restore registrado
- [ ] `/up` respondendo via HTTPS
- [ ] App, worker e timer ativos
- [ ] Nenhum segredo em logs/artefatos
