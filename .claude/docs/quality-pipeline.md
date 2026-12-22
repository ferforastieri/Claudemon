# Pipeline de qualidade

A esteira roda em **runner self-hosted no servidor pessoal**, não em
`ubuntu-latest`. Os workflows ficam em `.github/workflows/ci.yml` (PostgreSQL
pgvector + Rust + Dioxus web) e `.github/workflows/android.yml` (APK nativo). O
mesmo portão local é `scripts/verify.sh`; o hook `pre-push` opcional executa
esse comando antes de cada push após `git config core.hooksPath .githooks`.

## O que roda

| Job | Comandos |
|---|---|
| Rust + Dioxus web | `cargo audit` · `scripts/verify.sh` (fmt, clippy `--features server`, clippy wasm `--features web`, `cargo test --features server` e `scripts/build-web.sh`) |
| Android APK | `scripts/build-android.sh` (Dioxus CLI 0.7.10, `--renderer native`, targets Android, SDK/NDK, JDK) e upload de `dist/claudemon.apk` |

Os testes de servidor usam PostgreSQL real. O workflow sobe
`pgvector/pgvector:pg18` como service container na porta `5432` e aponta
`DATABASE_URL` para ele (`postgres://postgres:password@127.0.0.1:5432/claudemon`).
`database/schema.sql` cria as extensões `vector` e `pg_trgm` e as tabelas
exatamente como o schema original.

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

Ele exige PostgreSQL de desenvolvimento com pgvector (quando os testes de
integração estiverem habilitados), o CLI Dioxus (`dx` 0.7.10) e o alvo
`wasm32-unknown-unknown`. O `cargo audit` fica na CI para não obrigar
`cargo-audit` na máquina de todo mundo. O APK é gerado no workflow Android ou
localmente com `scripts/build-android.sh` (SDK/NDK/Java).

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

- `cargo audit` no job Rust, cobrindo o `Cargo.lock` da raiz.
- Dependabot semanal para Cargo e GitHub Actions.
- Confirme `Secret scanning` e `Push protection` em **Settings → Code security**
  (repositório público). Nunca comite `.env`, token, chave Cloudflare ou Resend.

## Runner: pré-requisitos do servidor

Instale, na máquina que vai rodar os jobs:

- git e Docker (o service container do PostgreSQL depende dele; o usuário do
  runner precisa estar no grupo `docker`);
- Rust stable via `rustup`, com `rustfmt`, `clippy` e o alvo
  `wasm32-unknown-unknown`;
- o CLI Dioxus 0.7.10 em `~/.local/bin/dx`;
- PostgreSQL com pgvector para testes locais.

O runner precisa das labels `self-hosted`, `linux`, `x64` (automáticas) e
`claudemon` (customizada). O workflow usa as quatro e bloqueia PRs de fork.

## Registrar o runner

Em **Settings → Actions → Runners → New self-hosted runner** no GitHub, escolha
Linux x64 e siga o comando exibido. Na máquina, os passos são:

```sh
mkdir -p ~/actions-runner-claudemon && cd ~/actions-runner-claudemon
./config.sh \
  --url https://github.com/ferforastieri/Claudemon \
  --token <TOKEN_DE_REGISTRO> \
  --labels claudemon \
  --unattended
sudo ./svc.sh install "$USER"
sudo ./svc.sh start
```

O token de registro é de curta duração: não versione, não cole em Issue e não
reuse o de outra máquina. Para remover ou atualizar o runner, gere um **token
de remoção** na mesma tela de Runners e rode
`./config.sh remove --token <TOKEN_DE_REMOCAO>`.

## Segurança em repositório público

Runner self-hosted executa código arbitrário na sua máquina. Por isso o workflow
só roda `pull_request` quando o HEAD é de uma branch **do próprio repositório**:

```yaml
if: github.event_name != 'pull_request' ||
    github.event.pull_request.head.repo.full_name == github.repository
```

PR de fork aparece como job pulado. Não troque para `pull_request_target` nem
remova essa guarda.

## Antes de abrir o PR

```sh
DATABASE_URL=... scripts/verify.sh
```

Se o PR tocar `src/`, `android/`, `Dioxus.toml`, `Cargo.toml` ou o empacotamento
Android, rode também:

```sh
scripts/build-android.sh
```

A CI precisa de crates.io, GitHub, Gradle/Maven e das imagens Docker do
PostgreSQL; os testes não chamam APIs externas de dados nem Workers AI.
