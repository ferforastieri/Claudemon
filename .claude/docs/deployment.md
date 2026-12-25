# Deploy e backups

## Pré-requisitos

- Binário `claudemon` em `/opt/claudemon/claudemon` (servidor fullstack
  gerado por `scripts/build-web.sh --locked` em
  `target/dx/ziken/release/web/server`).
- Diretório `public/` ao lado do binário com os assets do build web
  (`scripts/build-web.sh`) e o favicon.
- PostgreSQL com as extensões `vector` e `pg_trgm`, usuário/banco
  `claudemon` e `DATABASE_URL` configurado.
- `/etc/claudemon/claudemon.env` (modo 600) com `APP_KEY`, `APP_URL`,
  `DATABASE_URL`, `BCRYPT_ROUNDS`, `CLOUDFLARE_ACCOUNT_ID`,
  `CLOUDFLARE_API_TOKEN`, `CLOUDFLARE_AI_MODEL`,
  `CLOUDFLARE_AI_VISION_MODEL`, `CLOUDFLARE_AI_EMBEDDING_MODEL` e
  `AI_CHAT_TIMEOUT`.
- Caddy/nginx/cloudflared para TLS e borda.


## Deploy automatizado (Gitea Actions)

O deploy de produção é executado pelo workflow `.gitea/workflows/deploy.yml` no
Gitea (push em `main` ou `workflow_dispatch`), no runner Gitea com label
`claudemon`. O workflow:

1. atualiza `/opt/claudemon` a partir do espelho Gitea;
2. roda `scripts/build-web.sh --locked`: o `dx build --platform web --release`
   compila o cliente WASM, gera os assets e o binário fullstack do servidor
   com o manifesto de assets embutido;
3. instala `target/dx/ziken/release/web/server` como
   `/opt/claudemon/claudemon`;
4. chama `/usr/local/sbin/claudemon-deploy` com os secrets de produção
   (o helper instalado pelo `deploy-server.sh`; é o único caminho liberado
   no sudoers do CT 133). Se o helper ainda for o antigo, ele mesmo instala
   o novo `deploy-server.sh` no fim da execução e o workflow o chama de novo
   para aplicar o env/units novos na mesma rodada;
5. valida a saúde via `POST /api/rpc` (`/api/session`) em `127.0.0.1:8000`.

O `scripts/deploy-server.sh` gera `/etc/claudemon/claudemon.env` (incluindo
`DATABASE_URL`, `APP_URL`, `APP_KEY`, `PORT=8000`, `DIOXUS_PUBLIC_PATH` e
variáveis de IA), cria role/banco/extensões `vector` e `pg_trgm` se
faltarem, instala as unidades systemd em `deploy/systemd/`, configura o backup
diário e o Cloudflare Tunnel. Em banco já existente, `./claudemon migrate` verifica `public.users` e
apenas aplica DDL aditiva idempotente: a tabela `grading_reports` e a coluna
`card_sets.abbreviation`, sem remover nem reescrever as 37 tabelas originais. O worker
`claudemon schedule:work` executa os agendamentos (notícias a cada hora;
Pokédex, cartas, RAG e sync diários). `claudemon-backup.timer` mantém o backup
diário do PostgreSQL.

## Instalação sobre banco existente

O app verifica `public.users`; se existir, usa as tabelas/colunas existentes
(incluindo `sessions`, `users.password` com hash bcrypt, times, chat, notícias,
documentos e `document_chunks` com pgvector) e só executa DDL aditiva
idempotente: `CREATE TABLE IF NOT EXISTS public.grading_reports` (com sequência,
índice e constraints próprios) e
`ALTER TABLE public.card_sets ADD COLUMN IF NOT EXISTS abbreviation`. Nenhuma
tabela original é removida ou reescrita destrutivamente.
Ainda assim, faça backup antes de trocar o binário:

```sh
scripts/backup-postgres.sh
```

Em banco novo/vazio, rode uma vez para criar o schema exato:

```sh
set -a && . /etc/claudemon/claudemon.env && set +a
cd /opt/claudemon && ./claudemon migrate
```

Depois, recarregue o serviço e confirme `GET /` e uma chamada RPC de leitura.
Cadastre/promova o administrador com `./claudemon user:admin email@dominio`.

## Unidades systemd (exemplo)

```ini
[Unit]
Description=Ziken TVCG Dioxus
After=network-online.target postgresql.service
Wants=network-online.target

[Service]
Type=simple
User=claudemon
Group=claudemon
WorkingDirectory=/opt/claudemon
EnvironmentFile=/etc/claudemon/claudemon.env
ExecStart=/opt/claudemon/claudemon
Restart=always
RestartSec=5

[Install]
WantedBy=multi-user.target
```

O servidor escuta `IP:PORT` (padrões `127.0.0.1:8080`); use proxy reverso para
HTTPS. Tarefas agendadas podem ficar em cron:

```cron
0 * * * * claudemon set -a; . /etc/claudemon/claudemon.env; set +a; cd /opt/claudemon && ./claudemon news:sync >>/var/log/claudemon-news.log 2>&1
0 4 * * * claudemon set -a; . /etc/claudemon/claudemon.env; set +a; cd /opt/claudemon && ./claudemon cards:sync tcg >>/var/log/claudemon-cards.log 2>&1
30 4 * * * claudemon set -a; . /etc/claudemon/claudemon.env; set +a; cd /opt/claudemon && ./claudemon cards:sync pocket >>/var/log/claudemon-cards.log 2>&1
0 5 * * * claudemon set -a; . /etc/claudemon/claudemon.env; set +a; cd /opt/claudemon && ./claudemon rag:index >>/var/log/claudemon-rag.log 2>&1
0 6 * * * claudemon set -a; . /etc/claudemon/claudemon.env; set +a; cd /opt/claudemon && ./claudemon pokemon:sync >>/var/log/claudemon-pokemon.log 2>&1
```

## Rollback

Mantenha o binário anterior e o backup mais recente. Pare o serviço, reinstale o
binário anterior, rode `migrate` apenas se o banco estiver vazio e reinicie.
Como o app não executa migrations destrutivas, rollbacks de binário não alteram
o schema.

## Backups

`scripts/backup-postgres.sh` usa `pg_dump --format=custom`, gera checksum e
remove dumps com mais de `BACKUP_RETENTION_DAYS` (padrão 14). Configure
`/etc/claudemon/backup.env` (modo 600):

```sh
DATABASE_URL=postgres://claudemon:senha@127.0.0.1/claudemon
BACKUP_DIR=/var/backups/claudemon
BACKUP_RETENTION_DAYS=14
```

Agende diariamente via cron/systemd (ex.: `30 3 * * *`). Teste restauração em
banco separado com `scripts/restore-postgres.sh /var/backups/claudemon/arquivo.dump`
usando `RESTORE_DATABASE_URL`; nunca aponte `RESTORE_DATABASE_URL` para o banco
de produção. O dump inclui as tabelas `documents`/`document_chunks` (vetores) e
as demais tabelas do schema original.

## Segredos

Segredos apenas em `/etc/claudemon/*.env`, nunca no repositório ou frontend.
Monitore `/` e os logs do serviço externamente; observabilidade externa fica a
cargo do ambiente de operação.
