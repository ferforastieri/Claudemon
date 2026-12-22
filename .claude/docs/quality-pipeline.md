# Pipeline de qualidade

A esteira roda em **runner self-hosted no servidor pessoal**, não em
`ubuntu-latest`. Os workflows ficam em `.github/workflows/ci.yml` (backend e
frontend Dioxus) e `.github/workflows/android.yml` (APK). O mesmo portão local é
`scripts/verify.sh`; o hook `pre-push` executa esse comando antes de cada push
após `git config core.hooksPath .githooks`.

## O que roda

| Job | Comandos |
|---|---|
| Backend Rust | `cargo audit` · `cargo fmt --check` · `cargo clippy --all-targets -- -D warnings` · `cargo test` |
| Frontend Dioxus | `cargo fmt --manifest-path frontend/Cargo.toml --check` · `cargo clippy --manifest-path frontend/Cargo.toml --target wasm32-unknown-unknown --features web -- -D warnings` · `scripts/build-web.sh` |
| Android APK | `scripts/build-android.sh` (Dioxus CLI 0.7.10, Rust targets Android, SDK/NDK) e upload de `dist/claudemon.apk` |

Os testes Rust usam um Postgres real. O workflow sobe `pgvector/pgvector:pg18`
como service container na porta `5432` e aponta `DATABASE_URL` para ele; o
harness de teste cria e recria os bancos descartáveis, então o servidor não
precisa de um Postgres de teste permanente.

Mudança que só toca `*.md` ou `.claude/**` não dispara a esteira. Qualquer
alteração em `.github/` dispara.

## Portão local

```sh
scripts/verify.sh
```

O comando roda, em sequência:

1. `cargo fmt --check`;
2. `cargo clippy --all-targets -- -D warnings`;
3. `cargo test`;
4. `cargo fmt --manifest-path frontend/Cargo.toml --check`;
5. `cargo clippy --manifest-path frontend/Cargo.toml --target wasm32-unknown-unknown --features web -- -D warnings`;
6. `scripts/build-web.sh` (cópia dos assets para `public/assets`).

Ele exige Postgres de desenvolvimento e o CLI Dioxus (`dx` 0.7.10) com o alvo
`wasm32-unknown-unknown`. O `cargo audit` fica na CI para não obrigar
`cargo-audit` na máquina de todo mundo; quem quiser rodar antes instala com
`cargo install cargo-audit --locked` e executa `cargo audit`. O APK é gerado no
workflow Android ou localmente com `scripts/build-android.sh` (SDK/NDK/Java).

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

- `cargo audit` no job Backend, cobrindo o `Cargo.lock` da raiz; o
  `frontend/Cargo.lock` também deve ser auditado quando mudar.
- Dependabot semanal para Cargo raiz, Cargo de `frontend/` e GitHub Actions.
- Confirme `Secret scanning` e `Push protection` em **Settings → Code security**
  (repositório público). Nunca comite `.env`, token ou chave Cloudflare.

## Runner: pré-requisitos do servidor

Instale, na máquina que vai rodar os jobs:

- git e Docker (o service container do Postgres depende dele; o usuário do runner
  precisa estar no grupo `docker`);
- Rust stable via `rustup`, com `rustfmt`, `clippy` e o alvo
  `wasm32-unknown-unknown`;
- o CLI Dioxus 0.7.10 em `~/.local/bin/dx` (binário pré-compilado do GitHub
  Releases);
- Postgres para o portão local (pode ser o mesmo servidor do banco de dev ou
  um container local).

O runner precisa das labels `self-hosted`, `linux`, `x64` (automáticas) e
`claudemon` (customizada). O workflow usa as quatro e bloqueia PRs de fork.

## Registrar o runner

Em **Settings → Actions → Runners → New self-hosted runner** no GitHub, escolha
Linux x64 e siga o comando exibido. Na máquina, os passos são:

```sh
mkdir -p ~/actions-runner-claudemon && cd ~/actions-runner-claudemon
# baixe e extraia o pacote Linux x64 indicado na tela do GitHub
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
`./config.sh remove --token <TOKEN_DE_REMOCAO>`; o token de registro não serve
para remover.

## Segurança em repositório público

Runner self-hosted executa código arbitrário na sua máquina. Por isso o workflow
só roda `pull_request` quando o HEAD é de uma branch **do próprio repositório**:

```yaml
if: github.event_name != 'pull_request' ||
    github.event.pull_request.head.repo.full_name == github.repository
```

PR de fork aparece como job pulado. Não troque para `pull_request_target` nem
remova essa guarda. Se um dia for preciso validar forks, use runner efêmero
isolado ou volte para runner hospedado pelo GitHub — nunca o servidor pessoal.

## Antes de abrir o PR

Rode o portão com o Postgres de desenvolvimento disponível:

```sh
scripts/verify.sh
```

Se o PR tocar `frontend/` ou o empacotamento Android, rode também:

```sh
scripts/build-android.sh
```

A CI precisa de crates.io e GitHub para baixar dependências, mas **não** chama
PokéAPI nem TCGdex: os testes usam fake e o build não busca dados externos.
Rede para essas APIs só é necessária ao rodar a aplicação em desenvolvimento.
