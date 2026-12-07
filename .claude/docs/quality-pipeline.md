# Pipeline de qualidade

A esteira roda em **runner self-hosted no servidor pessoal**, não em
`ubuntu-latest`. O workflow é `.github/workflows/ci.yml`.

## O que roda

| Job | Comandos |
|---|---|
| Rust | `cargo fmt --check` · `cargo clippy --all-targets -- -D warnings` · `cargo test` |
| Frontend | `npm ci` · `npm run types:check` · `npm run check` · `npm run build` |
| Native | `npm run native:test` · `cargo fmt --manifest-path native/src-tauri/Cargo.toml --check` · `cargo check --manifest-path native/src-tauri/Cargo.toml --locked` |

Os testes Rust usam um Postgres real. O workflow sobe `postgres:18-alpine` como
service container na porta `55432` e aponta `DATABASE_URL` para ele; o harness de
teste cria e recria os bancos descartáveis, então o servidor não precisa de um
Postgres de teste permanente.

Mudança que só toca `*.md` ou `.claude/**` não dispara a esteira. Qualquer
alteração em `.github/` dispara.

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
reuse o de outra máquina. Para atualizar o runner, baixe a versão nova, rode
`./config.sh remove --token <NOVO_TOKEN>` e configure de novo.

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

Rode localmente o mesmo portão, com o Postgres de desenvolvimento disponível:

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
npm run types:check
npm run check
npm run build
npm run native:test
```

O servidor também precisa alcançar `pokeapi.co`, `api.tcgdex.net`, crates.io e
o registro npm durante o build.

## Deploy

Ainda não há deploy automático. A CI valida; publicação do Laravel Rust e do
Postgres no servidor será uma Issue de `área: ci` quando domínio, processo
(systemd ou container) e backups forem definidos. Segredos de produção não
entram no workflow nem no repositório.
