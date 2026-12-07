# Pipeline de qualidade

A esteira roda em **runner self-hosted no servidor pessoal**, não em
`ubuntu-latest`. O workflow é `.github/workflows/ci.yml`.

O mesmo portão local é `npm run verify`; o hook `pre-push` executa esse comando
antes de cada push. A CI repete o gate e acrescenta o `cargo audit`.

## O que roda

| Job | Comandos |
|---|---|
| Rust | `cargo audit` (raiz e native) · `cargo fmt --check` · `cargo clippy --all-targets -- -D warnings` · `cargo test` |
| Frontend | `npm ci` · `npm audit --audit-level=high --omit=dev` · `npm run types:check` · `npm run check` · `npm run build` |
| Native | `npm run native:test` · `cargo fmt --manifest-path native/src-tauri/Cargo.toml --check` · `cargo check --manifest-path native/src-tauri/Cargo.toml --locked` |

Os testes Rust usam um Postgres real. O workflow sobe `postgres:18-alpine` como
service container na porta `55432` e aponta `DATABASE_URL` para ele; o harness de
teste cria e recria os bancos descartáveis, então o servidor não precisa de um
Postgres de teste permanente.

Mudança que só toca `*.md` ou `.claude/**` não dispara a esteira. Qualquer
alteração em `.github/` dispara.

## Portão local

```sh
npm run verify
```

O comando roda, em sequência:

1. `npm audit --audit-level=high --omit=dev`;
2. `cargo fmt --check`;
3. `cargo clippy --all-targets -- -D warnings`;
4. `cargo test`;
5. `npm run types:check`;
6. `npm run check`;
7. `npm run build`;
8. `npm run native:test`.

Ele exige o Postgres de desenvolvimento e as dependências nativas do Tauri. O
`cargo audit` fica na CI para não obrigar `cargo-audit` na máquina de todo mundo;
quem quiser rodar antes instala com `cargo install cargo-audit --locked` e
executa `cargo audit`.

## Hooks locais

O script `prepare` do `package.json` liga `.githooks` via `core.hooksPath` após
`npm install`/`npm ci`:

- `commit-msg` valida Conventional Commits e o header de 72 caracteres;
- `pre-push` roda `npm run verify` quando o push tem código; push só de `*.md`
  ou `.claude/**` é liberado como no CI.

Emergência: `git push --no-verify` pula o hook, mas a CI continua rodando o gate
completo. Não use como rotina.

## Supply chain

- `cargo audit` no job Rust, instalado com `taiki-e/install-action`, cobre o
  `Cargo.lock` da raiz e o do `native/src-tauri`; advisory falha o PR.
- `npm audit --audit-level=high --omit=dev` no job Frontend e no `verify`;
  vulnerabilidade alta/crítica em dependência de produção falha.
- Dependabot semanal para Cargo raiz, Cargo do `native/src-tauri`, npm e GitHub
  Actions em `.github/dependabot.yml`; atualizações minor/patch chegam agrupadas.
- Confirme `Secret scanning` e `Push protection` em **Settings → Code security**
  (repositório público). Nunca comite `.env`, token ou chave Cloudflare.

## Runner: pré-requisitos do servidor

Instale, na máquina que vai rodar os jobs:

- git e Docker (o service container do Postgres depende dele; o usuário do runner
  precisa estar no grupo `docker`);
- Rust stable via `rustup`, com `rustfmt` e `clippy`;
- Node 24 e npm (o `package.json` aceita `^22.18`, `^24.11` ou `>=26`);
- dependências Linux do Tauri:
  `libwebkit2gtk-4.1-dev build-essential curl wget file libxdo-dev libssl-dev librsvg2-dev libayatana-appindicator3-dev`.

O runner precisa das labels `self-hosted`, `linux`, `x64` (automáticas) e
`claudemon` (customizada). O workflow usa as quatro.

## Registrar o runner

Em **Settings → Actions → Runners → New self-hosted runner** no GitHub, escolha
Linux x64 e siga o comando exibido. Na máquina, os passos são:

```sh
mkdir -p ~/actions-runner-claudemon && cd ~/actions-runner-claudemon
# baixe e extraia o pacote Linux x64 indicado pela tela do GitHub
./config.sh \
  --url https://github.com/ferforastieri/Claudemon \
  --token <TOKEN_DE_REGISTRO> \
  --labels claudemon \
  --unattended
sudo ./svc.sh install "$USER"
sudo ./svc.sh start
```

O token de registro é de curta duração: não versione, não cole em Issue e não
reuse o de outra máquina. Para remover ou atualizar o runner, gere um **token de
remoção** na mesma tela de Runners e rode
`./config.sh remove --token <TOKEN_DE_REMOCAO>`; o token de registro não serve
para remover. Depois baixe a versão nova e configure de novo.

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
npm run verify
```

O hook `pre-push` repete esse comando. A CI precisa de crates.io, npm e GitHub
para baixar dependências, mas **não** chama PokéAPI nem TCGdex: os testes usam
fake e o build não busca dados externos. Rede para essas APIs só é necessária ao
rodar a aplicação em desenvolvimento.

Se o PR tocar `native/`, rode também o que o job Native executa:

```sh
npm run native:test
cargo fmt --manifest-path native/src-tauri/Cargo.toml --check
cargo check --manifest-path native/src-tauri/Cargo.toml --locked
```

## Deploy

Ainda não há deploy automático. A CI valida; publicação do Laravel Rust e do
Postgres no servidor será uma Issue de `área: ci` quando domínio, processo
(systemd ou container) e backups forem definidos. Segredos de produção não
entram no workflow nem no repositório.
