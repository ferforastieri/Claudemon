# Pipeline de qualidade

A CI de pull request roda no **GitHub em `ubuntu-latest`** com um service
container PostgreSQL `pgvector/pgvector:pg18`. O workflow fica em
`.github/workflows/ci.yml`; o APK nativo fica em `.github/workflows/android.yml`.
O deploy de produção é separado e roda no **Gitea Actions** em
`.gitea/workflows/deploy.yml` usando o runner Gitea com label `claudemon`.

O mesmo portão local é `scripts/verify.sh`; o hook `pre-push` opcional executa
esse comando antes de cada push após `git config core.hooksPath .githooks`.

## O que roda

| Job | Comandos |
|---|---|
| GitHub CI: Backend + Dioxus web | `cargo audit` · `cargo run --features server -- migrate` · `scripts/verify.sh` (fmt, clippy `--features server`, clippy wasm `--features web`, `cargo test --features server` e `scripts/build-web.sh`) |
| GitHub CI: Android APK | roda em push/PR que altere `src/`, `android/`, `assets/`, `Cargo.toml`, `Cargo.lock`, `Dioxus.toml`, `build.rs` ou o próprio script (além de tags `v*` e dispatch); `scripts/build-android.sh` compila com `--renderer native` para `aarch64-linux-android` e envia `dist/claudemon.apk` como artefato |
| Gitea Deploy (main / manual) | atualiza `/opt/claudemon`, `scripts/build-web.sh --locked` (assets + binário fullstack `server` do `dx`), instala binário, `/opt/claudemon/scripts/deploy-server.sh`, health check RPC |

Os testes de servidor usam PostgreSQL real. O workflow do GitHub sobe
`pgvector/pgvector:pg18` na porta `5432` e aponta
`DATABASE_URL=postgres://postgres:password@127.0.0.1:5432/claudemon`.
`database/schema.sql` cria as extensões `vector` e `pg_trgm` e as tabelas
exatamente como o schema original. O `cargo audit` usa `.cargo/audit.toml` com
as duas advisories de quick-xml da stack opcional de acessibilidade desktop
Linux documentadas em `security.md`; o restante precisa ficar limpo.

## Portão local

```sh
export DATABASE_URL=postgres://postgres@127.0.0.1/claudemon
scripts/verify.sh
```

O comando roda, em sequência:

1. `cargo fmt --check`;
2. `cargo clippy --all-targets --features server -- -D warnings`;
3. `cargo clippy --target wasm32-unknown-unknown --features web -- -D warnings`;
4. `cargo test --features server`;
5. `scripts/build-web.sh` (build `dx` e cópia dos assets para `public/assets`).

Ele exige PostgreSQL de desenvolvimento com pgvector, o CLI Dioxus (`dx`
0.7.10) e o alvo `wasm32-unknown-unknown`. O `cargo audit` fica na CI para não
obrigar `cargo-audit` na máquina de todo mundo. O APK é gerado no workflow
Android ou localmente com `scripts/build-android.sh` (SDK/NDK/Java).

## Hooks locais

Ative uma vez após clonar:

```sh
git config core.hooksPath .githooks
```

- `commit-msg` valida Conventional Commits e o header de 72 caracteres;
- `pre-push` roda `scripts/verify.sh` quando o push tem código; push só de
  `*.md` ou `.claude/**` é liberado como no CI.

Emergência: `git push --no-verify` pula o hook, mas a CI continua rodando o gate
completo. Não use como rotina.

## Supply chain

- `cargo audit` no job do GitHub, cobrindo o `Cargo.lock` da raiz.
- Dependabot semanal para Cargo e GitHub Actions.
- Confirme `Secret scanning` e `Push protection` em **Settings → Code security**
  (repositório público). Nunca comite `.env`, token, chave Cloudflare/Resend ou
  secrets de deploy.

## Gitea runner de deploy

O runner Gitea preparado no servidor precisa estar online com o label
`claudemon` (o mesmo usado em `.gitea/workflows/deploy.yml`). Ele executa o
deploy em `/opt/claudemon` com os secrets `APP_KEY`, `DB_PASSWORD`,
`CLOUDFLARE_ACCOUNT_ID`, `CLOUDFLARE_API_TOKEN`,
`CLOUDFLARE_AI_GATEWAY_ID` (opcional), `CLOUDFLARE_TUNNEL_TOKEN` e
`RESEND_API_KEY` (opcional). O runner do Gitea não executa workflows do GitHub;
são esteiras separadas.

## Antes de abrir o PR

```sh
DATABASE_URL=... scripts/verify.sh
```

Se o PR tocar `src/`, `android/`, `Dioxus.toml`, `Cargo.toml` ou o empacotamento
Android, rode também:

```sh
scripts/build-android.sh
```

A CI precisa de crates.io, GitHub e Docker para o service container; os testes
não chamam APIs externas de dados nem Workers AI.
