# Claudemon

Assistente amplo de Pokémon em português: Pokédex, competitivo, TCG e notícias com fontes.

## Arquitetura

O backend é uma aplicação Laravel for Rust (`src/`) com PostgreSQL, autenticação por sessão, filas, scheduler e API JSON em `/api/*`. O frontend inteiro é um único código Dioxus em Rust (`frontend/`), usado no navegador (compilado para WebAssembly) e no aplicativo Android (build nativo do Dioxus). Não há Inertia, React, Vite, Tailwind, Node ou shell Tauri.

As rotas de página em `src/routes/web.rs` entregam o shell HTML (`resources/views/app.html`) com metadados de SEO, token CSRF e o bundle Dioxus. O Dioxus lê e grava dados pela API `/api/*`; no navegador usa `fetch` com cookies da mesma origem e, no Android, `reqwest` com cookie store apontando para `CLAUDEMON_PORTAL_URL`.

Base Laravel: https://github.com/laravel/rust, revisão `436322600d3171a138559a9b3f37b4893772dbb2`. Framework instalado: 0.2.0. Consulte as skills e a documentação da versão instalada antes de mudar APIs.

## Estado atual

- Portal responsivo em Dioxus com home, Pokédex, cartas e preços, busca global, notícias, competitivo, times, conta, moderação e páginas legais.
- Pokédex persistida no PostgreSQL, alimentada por sincronização idempotente da PokéAPI (`pokemon:sync`) e servida sem chamada externa no request.
- Cartas persistidas no PostgreSQL, com sincronização TCGdex (`cards:sync`) para TCG tradicional e Pocket, snapshots de preço por variante/moeda/dia, listagem e detalhe (`/cartas/{id}`) com histórico acessível.
- Contas com cadastro, login/logout, verificação de e-mail, recuperação de senha e perfil, usando sessão do framework e mensagens em pt-BR.
- Ingestão de notícias por fontes RSS/Atom, sempre como rascunho, com painel administrativo para publicar/rejeitar e portal público apenas com artigos aprovados.
- Área competitiva com estatísticas mensais do Smogon por geração, formato, mês e rating, incluindo uso, tendência, moves, itens, habilidades, parceiros e spreads.
- Team builder autenticado com até seis Pokémon, validação de EVs/IVs, cláusulas de espécie/item, banlist por formato e link público somente leitura.
- Análise de time com fraquezas/resistências, cobertura ofensiva, tiers de velocidade e calculadora de dano determinística em Rust.
- Páginas legais em pt-BR (privacidade, termos, cookies e contato), aviso de projeto de fã e exportação/exclusão de conta pelo perfil.
- Base de acessibilidade e SEO: skip link, foco visível, landmarks, metadados sociais, `robots.txt`, `sitemap.xml` e estados vazios/erro reutilizáveis.
- Hardening de borda: rate limit por IP/usuário, CSP e headers de segurança, cookies de sessão seguros, limite de body e bloqueio de URLs internas em feeds.
- Home com destaques e chat real via Workers AI/AI Gateway, histórico por conta, limite de uso, ferramentas tipadas com fontes/citações e estado de erro honesto.
- RAG com pgvector: notícias publicadas são chunkadas/embedadas de forma idempotente e recuperadas como dados citados, com proteção contra prompt injection.
- Harness de avaliação do assistente com dataset dourado, métricas de fatos/ferramentas/citações/idioma/atualidade e baseline no CI.
- Busca global no cabeçalho e em `/buscar`, agrupando Pokémon, cartas, notícias publicadas e competitivo com índices trigram.
- Aplicativo Android gerado pelo Dioxus no workflow `.github/workflows/android.yml` (APK como artefato); publicação em lojas não faz parte do escopo atual.
- Deploy de produção com systemd/Caddy e backup diário do PostgreSQL com retenção e restauração testada; observabilidade fica fora do escopo atual.

## Documentação e fluxo

Toda mudança começa com uma Issue (`tipo: correção`, `tipo: melhoria` ou
`tipo: nova função`) e entra por PR, nunca por push direto no `main`.

| Documento | Conteúdo |
|---|---|
| [Fluxo de trabalho](.claude/docs/workflow.md) | Issue → branch → PR, critérios e merge |
| [Convenções de git](.claude/docs/git-conventions.md) | Conventional Commits, branches e PR |
| [Pipeline de qualidade](.claude/docs/quality-pipeline.md) | CI, runner self-hosted e portão local |
| [Arquitetura](.claude/docs/architecture.md) | Backend, frontend Dioxus, API JSON, services e limites |
| [Guia do frontend](.claude/docs/frontend-guidelines.md) | Componentes Dioxus, rotas, formulários e CSS |
| [Testes](.claude/docs/testing.md) | Feature tests, fakes, API JSON e banco de teste |

Os templates estão em `.github/ISSUE_TEMPLATE/` e
`.github/pull_request_template.md`.

## Desenvolvimento web

Requer Rust >= 1.99, PostgreSQL e o CLI Dioxus 0.7.10 (`dx`). Node não é necessário.

```sh
# Instale o CLI Dioxus (binário pré-compilado ou cargo install):
curl -fsSL -o /tmp/dx.tar.gz https://github.com/DioxusLabs/dioxus/releases/download/v0.7.10/dx-x86_64-unknown-linux-gnu.tar.gz
mkdir -p ~/.local/bin && tar -xzf /tmp/dx.tar.gz -C ~/.local/bin
rustup target add wasm32-unknown-unknown

cargo run -- key:generate
# Configure DATABASE_URL no .env e crie o banco claudemon.
cargo run -- migrate
scripts/build-web.sh
cargo run
```

Para iterar no frontend com recarga rápida, rode o backend em um terminal
(`cargo run`) e use `cd frontend && dx serve --web` (ajuste a URL da API se
necessário no arquivo `frontend/src/api.rs` / para builds nativos use
`CLAUDEMON_PORTAL_URL`).

Cadastro, verificação e recuperação de senha enfileiram e-mail; rode
`cargo run -- queue:work` em outro terminal (ou via systemd em produção).

Administração:

```sh
# Promova o primeiro admin (o usuário precisa existir).
cargo run -- user:admin voce@exemplo.com

# Cadastre uma fonte e importe os feeds como rascunhos.
cargo run -- news:source:add "Fonte" https://exemplo.com/feed.xml --site-url https://exemplo.com
cargo run -- news:sync
```

Depois, acesse `/admin/noticias` com o usuário admin para revisar e publicar.

Competitivo:

```sh
cargo run -- competitive:sync 2024-01 gen9ou 1825
```

O comando baixa o recorte mensal do Smogon, valida o checksum e importa uso e
breakdowns de forma idempotente. A página fica em `/competitivo`.

```sh
scripts/verify.sh
```

O `verify` roda fmt, clippy, testes, fmt/clippy do frontend Dioxus e
`scripts/build-web.sh`. O hook `pre-push` executa o mesmo comando após
`git config core.hooksPath .githooks`; `cargo audit` roda na CI e pode ser
rodado localmente quando `cargo-audit` estiver instalado.

Nunca exponha chaves Cloudflare no frontend. As variáveis Cloudflare em `.env.example` são reservas para integração futura.

A CI roda em um runner self-hosted no servidor pessoal, com as labels
`self-hosted`, `linux`, `x64` e `claudemon`. PR de fork é bloqueado por
segurança. Instalação e pré-requisitos estão em
[Pipeline de qualidade](.claude/docs/quality-pipeline.md).

## Aplicativo Android (Dioxus)

O app Android é gerado a partir do mesmo código em `frontend/`, sem shell ou
WebView customizada de terceiros. O build de release recebe a URL do portal em
`CLAUDEMON_PORTAL_URL` (HTTPS) e embute o bundle Dioxus; a API continua no
servidor.

```sh
export ANDROID_HOME=/caminho/android-sdk
export NDK_HOME=$ANDROID_HOME/ndk/27.1.12297006
export JAVA_HOME=/caminho/jdk21
export CLAUDEMON_PORTAL_URL=https://seu-dominio.example
rustup target add aarch64-linux-android armv7-linux-androideabi i686-linux-android x86_64-linux-android
scripts/build-android.sh   # gera dist/claudemon.apk
```

O workflow `.github/workflows/android.yml` gera o APK como artefato em
`workflow_dispatch` ou tags `v*`. O identificador do aplicativo fica em
`frontend/Dioxus.toml`. Para testar no emulador Android durante o
desenvolvimento, use `cd frontend && dx serve --android` com
`CLAUDEMON_PORTAL_URL=http://10.0.2.2:8000` (ou o IP da máquina) e o servidor
Laravel acessível.


## Capturas

As telas abaixo foram geradas pelo frontend Dioxus (`scripts/build-web.sh`) em
`docs/screenshots/`:

| Tela | Arquivo |
|---|---|
| Home (desktop) | [`docs/screenshots/home.png`](docs/screenshots/home.png) |
| Pokédex | [`docs/screenshots/pokedex.png`](docs/screenshots/pokedex.png) |
| Detalhe de Pokémon | [`docs/screenshots/pokedex-detail.png`](docs/screenshots/pokedex-detail.png) |
| Cartas e preços | [`docs/screenshots/cards.png`](docs/screenshots/cards.png) |
| Detalhe de carta e histórico | [`docs/screenshots/card-detail.png`](docs/screenshots/card-detail.png) |
| Busca global | [`docs/screenshots/search.png`](docs/screenshots/search.png) |
| Notícias | [`docs/screenshots/news.png`](docs/screenshots/news.png) |
| Competitivo | [`docs/screenshots/competitive-index.png`](docs/screenshots/competitive-index.png) |
| Detalhe competitivo | [`docs/screenshots/competitive-detail.png`](docs/screenshots/competitive-detail.png) |
| Análise de time | [`docs/screenshots/teams-analysis.png`](docs/screenshots/teams-analysis.png) |
| Formulário de time | [`docs/screenshots/team-form.png`](docs/screenshots/team-form.png) |
| Perfil | [`docs/screenshots/account-profile.png`](docs/screenshots/account-profile.png) |
| Moderação de notícias | [`docs/screenshots/admin-news.png`](docs/screenshots/admin-news.png) |
| Login | [`docs/screenshots/login.png`](docs/screenshots/login.png) |
| Mobile (390px) | [`docs/screenshots/mobile-home.png`](docs/screenshots/mobile-home.png), [`docs/screenshots/mobile-pokedex.png`](docs/screenshots/mobile-pokedex.png) |

## Operação e pendências

Hospedar Laravel Rust e PostgreSQL com backups; Cloudflare fornece borda, IA e futuramente R2. Custos não são garantidos gratuitos. Definir domínio, identificador do aplicativo, fontes editoriais e orçamento antes do lançamento.

Publicação mobile exige SDKs, assinatura, contas de loja e testes em aparelhos. O identificador em `frontend/Dioxus.toml` é de desenvolvimento até a definição do produto. Nenhum binário foi publicado. Os testes HTTP do backend precisam de PostgreSQL; a CI sobe o banco com pgvector em service container e o ambiente local usa `DATABASE_URL`.
