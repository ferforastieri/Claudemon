# Pipeline de qualidade

A esteira roda no **runner hospedado pelo GitHub** (`ubuntu-latest`), de graça
porque o repositório é público. O workflow é `.github/workflows/ci.yml`.

O mesmo portão local é `npm run verify`; o hook `pre-push` executa esse comando
antes de cada push. A CI repete o gate e acrescenta o `cargo audit`.

## O que roda

| Job | Comandos |
|---|---|
| Rust | `cargo audit` (raiz e native) · `cargo fmt --check` · `cargo clippy --all-targets -- -D warnings` · `cargo test` |
| Frontend | `npm ci` · `npm audit --audit-level=high --omit=dev` · `npm run types:check` · `npm run check` · `npm run build` |
| Native | `npm run native:test` · `cargo fmt --manifest-path native/src-tauri/Cargo.toml --check` · `cargo check --manifest-path native/src-tauri/Cargo.toml --locked` |

Os testes Rust usam um Postgres real. O workflow sobe `pgvector/pgvector:pg18`
como service container na porta `55432` e aponta `DATABASE_URL` para ele; o
harness de teste cria e recria os bancos descartáveis, então o servidor não
precisa de um Postgres de teste permanente.

Todo PR roda o gate completo, inclusive PR que só mexe em `*.md` ou
`.claude/**`: o check é obrigatório no merge e um PR de documentação que pula o
job ficaria travado. No push para `main`, mudança de docs não dispara.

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

## Runner

A esteira usa o runner hospedado pelo GitHub (`ubuntu-latest`). Repositório
público não consome minutos pagos e não há runner para instalar, atualizar ou
remover.

O job não recebe segredo: `permissions: contents: read` e nenhum `secrets.*` no
workflow. Por isso PR de fork roda igual, sem risco para o servidor pessoal.
Não troque para `pull_request_target`: isso daria segredos a código de terceiro.

As dependências de sistema entram por `apt-get` nos jobs Rust (OpenSSL) e Native
(Tauri); Cargo e npm usam cache das actions.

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

O deploy de produção roda no Gitea Actions (`.gitea/workflows/deploy.yml`) a
cada push em `main`, num runner self-hosted da máquina `claudemon`. O GitHub
Actions só valida o código; não publica. Segredos de produção ficam no Gitea e
nunca entram no workflow do GitHub nem no repositório.
