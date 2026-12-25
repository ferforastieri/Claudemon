# Ziken TVCG

![Ziken TVCG](assets/brand/ziken-tvcg.svg)

O portal e o assistente usam o nome **Ziken**. Consulte a [identidade visual](DESIGN.md) para os arquivos da marca e as regras de layout. O pacote Cargo se chama `ziken`. Identificadores de instalação, banco, domínio e serviços existentes permanecem compatíveis com a implantação anterior.

Assistente amplo de Pokémon em português: Pokédex, competitivo, TCG e notícias com fontes.

## Arquitetura

O projeto é uma única crate Dioxus 0.8 (alpha) em Rust, sem Laravel, React, Inertia, Vite, Tailwind, Node, Tauri ou WebView.

- **Web (fullstack Dioxus)**: `web` compila o cliente para WebAssembly e `server` executa o backend Axum gerado por `dioxus::serve` no mesmo binário.
- **Android (Dioxus Native)**: o mesmo código de UI usa `dioxus/native` (Blitz/Vello/WGPU/Winit), com `NativeActivity` em `android/MainActivity.kt`. Não há WebView.
- **Comunicação**: `src/api.rs` envia comandos para a server function `POST /api/rpc` (`src/rpc.rs`). No web fica na mesma origem; no Android usa `CLAUDEMON_API_URL`/`CLAUDEMON_PORTAL_URL`.
- **Banco**: PostgreSQL com as **37 tabelas originais, sequências, índices e constraints** do backend anterior, incluindo `pgvector` (`vector(768)` em `document_chunks` com índice HNSW) e `pg_trgm`. O schema completo está em `database/schema.sql`; em banco vazio ele é aplicado inteiro e, em banco existente, só recebe DDL aditiva idempotente: a tabela `grading_reports` (laudos e certificados do Ziken Grade) e a coluna `card_sets.abbreviation` (sigla oficial da coleção sincronizada do TCGdex para o reconhecimento do Grade), sem remover nem reescrever dados originais.
- **IA e RAG**: chat com **Cloudflare Workers AI**, embeddings de 768 dimensões, indexação de notícias publicadas, Pokédex, cartas e competitivo em `documents`/`document_chunks`, busca vetorial + textual e ferramentas tipadas com citações.
- **Arquivos estáticos**: CSS e marca são embutidos pelo pipeline de assets do Dioxus (`assets/`).

## Funcionalidades

- Portal responsivo em Dioxus com home, Pokédex, cartas e preços, busca global, notícias, competitivo, times, conta, moderação de notícias e páginas legais.
- Contas com cadastro, login, logout e perfil. Senhas usam bcrypt compatível com os hashes antigos (`$2y$`); sessões ficam na tabela `sessions`.
- Times privados com até seis Pokémon, validação de EVs/IVs, cláusula de espécie/item, banlist por formato, link público somente leitura, análise de fraquezas/cobertura/tiers de velocidade e calculadora de dano determinística.
- Notícias por fontes RSS/Atom (ingestão como rascunho, deduplicação, sanitização, moderação e fila de revisão).
- Sincronizações com PokéAPI, TCGdex (TCG e Pocket) e Smogon, além de `rag:index` e `news:source:add`.
- Chat autenticado com histórico por conta, limite de mensagens, ferramentas tipadas e RAG com citações e aviso de dados não confiáveis.
- Aplicativo Android nativo gerado no workflow `.github/workflows/android.yml` (APK como artefato).
- **Ziken Grade**: avaliação com IA em envio único e sem campos digitáveis. Cartas Pokémon TCG exigem frente, verso e os 4 lados (nota ZKN 0 a 10, inspeção em preto e branco e slab 3D virtual) e são identificadas automaticamente contra o catálogo interno (`cards`/`card_sets`, com a sigla oficial da coleção sincronizada do TCGdex, sem catálogo público). Pokémon de videogame usam de 1 a 4 prints da tela de summary (raridade e indícios, sem garantir legitimidade), lidos somente das imagens. Cada laudo fica salvo na conta e gera um certificado digital com link público não listado. Laudo virtual, não é certificação oficial PSA/TAG; o chat não avalia nem aceita dados de avaliação.

## Desenvolvimento

Requer Rust >= 1.99, PostgreSQL com extensões `vector` e `pg_trgm`, o CLI Dioxus 0.8.0-alpha.4 (`dx`) e o alvo `wasm32-unknown-unknown`.

```sh
# PostgreSQL com pgvector (ou use seu servidor local)
docker run -d --name claudemon-db -p 5432:5432 \
  -e POSTGRES_PASSWORD=password -e POSTGRES_DB=claudemon \
  pgvector/pgvector:pg18

cp .env.example .env
# Ajuste DATABASE_URL, APP_KEY e CLOUDFLARE_* no .env

rustup target add wasm32-unknown-unknown
# Baixe o CLI Dioxus 0.8.0-alpha.4 em ~/.local/bin
curl -fsSL -o /tmp/dx.tar.gz https://github.com/DioxusLabs/dioxus/releases/download/v0.8.0-alpha.4/dx-x86_64-unknown-linux-gnu.tar.gz
mkdir -p ~/.local/bin && tar -xzf /tmp/dx.tar.gz -C ~/.local/bin

# Cria o schema se o banco estiver vazio (não mexe em banco existente)
cargo run --features server -- migrate

scripts/build-web.sh
DIOXUS_PUBLIC_PATH="$PWD/public" cargo run --features server
```

O servidor escuta por padrão em `127.0.0.1:8080`; ajuste com `IP` e `PORT`. Em produção, coloque o binário ao lado de `public/` (ou defina `DIOXUS_PUBLIC_PATH`).

Comandos de manutenção:

```sh
cargo run --features server -- pokemon:sync
cargo run --features server -- cards:sync all
cargo run --features server -- competitive:sync 2024-01 gen9ou 1825
cargo run --features server -- news:source:add "Fonte" https://exemplo.com/feed.xml --site-url https://exemplo.com
cargo run --features server -- news:sync
cargo run --features server -- rag:index
cargo run --features server -- user:admin voce@exemplo.com
```

## IA e variáveis de ambiente

O chat e os embeddings usam Cloudflare Workers AI:

| Variável | Uso |
|---|---|
| `CLOUDFLARE_ACCOUNT_ID` | Conta Cloudflare |
| `CLOUDFLARE_API_TOKEN` | Token com permissão Workers AI |
| `CLOUDFLARE_AI_MODEL` | Modelo de chat (padrão `@cf/meta/llama-3.3-70b-instruct-fp8-fast`) |
| `CLOUDFLARE_AI_VISION_MODEL` | Modelo com visão do Ziken Grade (padrão `@cf/meta/llama-4-scout-17b-16e-instruct`) |
| `CLOUDFLARE_AI_EMBEDDING_MODEL` | Modelo de embeddings (padrão `@cf/baai/bge-base-en-v1.5`, 768 dimensões) |
| `AI_CHAT_TIMEOUT` | Timeout em segundos (padrão 30) |

## Testes e qualidade

```sh
scripts/verify.sh
```

O `verify` roda fmt, clippy (servidor e wasm), testes com `--features server` e `scripts/build-web.sh`. Os testes de integração precisam de `DATABASE_URL` apontando para um PostgreSQL com pgvector; a CI sobe `pgvector/pgvector:pg18`. `cargo audit` roda na CI.

A CI do GitHub roda em `ubuntu-latest` com PostgreSQL/pgvector em service container. O deploy de produção é feito pelo Gitea Actions em `.gitea/workflows/deploy.yml` no runner Gitea com label `claudemon`. Detalhes em [Pipeline de qualidade](.claude/docs/quality-pipeline.md) e [Deploy](.claude/docs/deployment.md).

## Aplicativo Android (Dioxus Native)

O app usa o renderer nativo (`dioxus/native`, Blitz/Vello/WGPU/Winit) e `NativeActivity`. O backend continua no servidor Dioxus/PostgreSQL.

```sh
export ANDROID_HOME=/caminho/android-sdk
export NDK_HOME=$ANDROID_HOME/ndk/27.1.12297006
export JAVA_HOME=/caminho/jdk21
export CLAUDEMON_PORTAL_URL=https://seu-dominio.example
# padrão do script: aarch64-linux-android (celulares arm64)
# para emulador x86_64: ANDROID_TARGET=x86_64-linux-android
rustup target add aarch64-linux-android
scripts/build-android.sh   # gera dist/ziken.apk
```

Para desenvolvimento no emulador use `CLAUDEMON_PORTAL_URL=http://10.0.2.2:8000`.

## Capturas

As telas estão em `docs/screenshots/`:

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

## Deploy (Gitea Actions)

O deploy de produção roda no Gitea (`.gitea/workflows/deploy.yml`) no runner local com label `claudemon`, em push para `main` ou `workflow_dispatch`. O workflow atualiza `/opt/claudemon`, roda `scripts/build-web.sh`, instala o binário fullstack e chama `scripts/deploy-server.sh` com os secrets (`APP_KEY`, `DB_PASSWORD`, `CLOUDFLARE_ACCOUNT_ID`, `CLOUDFLARE_API_TOKEN`, `CLOUDFLARE_TUNNEL_TOKEN`). O script configura `/etc/claudemon/claudemon.env`, unidades systemd, backup diário e Cloudflare Tunnel; em banco existente o comando `migrate` não altera o schema.

## Operação

A instalação sobre um banco PostgreSQL existente preserva os dados: o app não roda migrations destrutivas nem altera tabelas existentes. Faça backup antes de atualizar; veja [Deploy e backups](.claude/docs/deployment.md). Publicação em lojas e assinatura do APK ficam fora do escopo atual.
