# Arquitetura

## Visão geral

```
navegador (Dioxus web/wasm)   app Android (Dioxus Native: Blitz/Vello/WGPU)
             │                              │
             └──────── server functions ────┘
                              │  POST /api/rpc
                              ▼
              Dioxus fullstack server (Axum, feature server)
                 │            │               │
                 ▼            ▼               ▼
          PostgreSQL      Workers AI      PokéAPI / TCGdex / Smogon
          (pgvector +     (chat +          (sync por CLI)
           pg_trgm)        embeddings)
```

Uma única crate Dioxus 0.8 (alpha) em Rust provê web, backend e Android. O backend é
compilado com `server` e executado por `dioxus::serve`/`dioxus::server::router`
(Axum). O cliente web usa `web` (WebAssembly); o Android usa `native`
(`dioxus/native`, Blitz/Vello/WGPU/Winit) com uma `NativeActivity`. Não há
Laravel, SQLite, HTML shell separado, Inertia, React, Vite, Tailwind em runtime, Node,
Tauri ou WebView.

## Layout

| Caminho | Papel |
|---|---|
| `Cargo.toml` | Crate única; features `web`, `native` e `server` |
| `src/main.rs` | `main`, `Route` (`#[derive(Routable)]`), `AppState`, CLI e lançamento por plataforma |
| `src/rpc.rs` | Server functions `api_rpc` (`POST /api/rpc`) e `account_export` |
| `src/server.rs` | Dispatch da API, validação, auth/sessões, times, chat, admin, CLI |
| `src/db.rs` | Pool PostgreSQL (`DATABASE_URL`) e bootstrap do schema |
| `src/config.rs` | Configuração de ambiente (IA/Cloudflare, bcrypt, HTTP) |
| `src/error.rs` | `AppError` e formato JSON de erros de validação |
| `src/services/` | Pokédex, cartas, competitivo, notícias, times, dano, busca, IA, embeddings, RAG, ferramentas e sincronizações |
| `src/api.rs` | Cliente RPC unificado para web/native, token e URLs |
| `src/types.rs` | DTOs serde compartilhados (camelCase) |
| `src/format.rs` | Formatação de datas, preços, tipos e rótulos |
| `src/pages/` | Páginas por domínio |
| `src/components/` | Layout, chat, ícones, sprites, tiles e primitivos |
| `database/schema.sql` | Schema PostgreSQL (37 tabelas originais + `grading_reports` e `card_sets.abbreviation` aditivas, extensões, índices e constraints) |
| `assets/` | CSS e marca, empacotados via `asset!` e `dx` |
| `android/MainActivity.kt` | Subclasse de `android.app.NativeActivity` e ponte JNI do seletor de imagens |
| `Dioxus.toml` / `build.rs` | Configuração Dioxus e injeção de `CLAUDEMON_API_URL` |

## Banco de dados

- PostgreSQL via SQLx (`DATABASE_URL`), com as extensões `vector` e `pg_trgm`.
- O schema em `database/schema.sql` replica exatamente as migrations antigas:
  `users`, `sessions`, `cache`, `cache_locks`, `jobs`, `failed_jobs`,
  `job_batches`, `job_batch_jobs`, `pokemon*`, `card_*`, `cards`,
  `news_*`, `competitive_*`, `teams`, `team_pokemon`, `team_format_bans`,
  `chat_conversations`, `chat_messages`, `documents`, `document_chunks`,
  `migrations` e sequências/índices/constraints.
- Em um banco existente (com `public.users`), o app **não** remove nem
  reescreve as 37 tabelas originais; a única DDL automática é aditiva e
  idempotente: `CREATE TABLE IF NOT EXISTS public.grading_reports` (com
  sequência, índices e constraints próprios) e
  `ALTER TABLE public.card_sets ADD COLUMN IF NOT EXISTS abbreviation`
  (sigla oficial da coleção sincronizada do TCGdex). Em banco vazio,
  `migrate`/primeira inicialização aplica o schema completo.
- `document_chunks.embedding` é `vector(768)` com índice HNSW
  (`vector_cosine_ops`); índices `pg_trgm` aceleram as buscas de Pokémon,
  cartas, notícias e competitivo.

## Fluxo de uma requisição

1. O navegador (SSR + hidratação) ou o app Android resolve a rota em `src/main.rs`.
2. A página chama `api::get/post/put/delete` em `src/api.rs`.
3. `api.rs` monta um `RpcRequest` (`method`, `path`, `body`, `token`) e invoca a
   server function Dioxus `api_rpc`; o fullstack transporta a chamada via
   `POST /api/rpc`.
4. `src/server.rs` faz o dispatch do caminho lógico `/api/*`, valida a sessão,
   chama o service em `src/services/` e devolve
   `RpcResponse { status, body, token, clear_token }`.
5. `src/api.rs` propaga o token quando recebido, limpa no logout e converte
   erros para `ApiError` (`status`, `message`, `errors`).
6. Em clientes nativos, caminhos `/media/...` recebem o prefixo da URL do portal.

## Autenticação e sessão

- Senhas são hash bcrypt `$2y$` compatível com os hashes existentes da tabela
  `users` (`BCRYPT_ROUNDS`, padrão 12).
- Login/cadastro criam uma linha em `sessions` (token opaco como `id`,
  `user_id`, `payload`, `last_activity`). O token vai em `RpcResponse.token`,
  fica em memória e em `localStorage` no web; logout remove a sessão.
- O primeiro admin é promovido pelo comando `user:admin <email>`.

## IA, RAG e ferramentas

- `src/services/embeddings.rs` chama Workers AI e valida vetores de
  768 dimensões.
- `src/services/rag.rs` indexa notícias publicadas, Pokédex, cartas e
  competitivo em `documents`/`document_chunks`, de forma idempotente por hash;
  reindexações substituem chunks sem duplicar. A busca combina distância de
  cosseno (`<=>`) e texto (`ILIKE`).
- `src/services/ai_chat.rs` mantém conversas em `chat_conversations`/
  `chat_messages` (histórico de 12 mensagens, até 40 mensagens por conversa),
  chama o provedor com `tools::definitions()` e executa até 3 ferramentas por
  mensagem; salva tokens, modelo, citações e ferramentas usadas.
- `src/services/tools.rs` expõe consultas tipadas a Pokédex, cartas, notícias,
  competitivo e `search_documents` (RAG marcado como `DADOS NÃO CONFIÁVEIS`).
  O Ziken Grade não é ferramenta do chat: toda avaliação acontece no envio único
  de imagens em `/avaliacao`.
- `src/services/grading.rs` valida e normaliza fotos (JPEG/PNG/WebP até 6 MB
  cada, total 36 MB): o scan inicial usa até 896 px e no máximo 400 tokens para
  reduzir custo e latência; as avaliações usam até 1280 px e 1600 tokens.
  `identify_image` classifica a primeira imagem (carta, print de summary ou
  desconhecida) e, para cartas, casa nome, número, total impresso e coleção
  (nome exato ou sigla oficial) com o catálogo interno `cards`/`card_sets`, sem
  chamar catálogo público. A avaliação de carta exige frente, verso e 4 lados
  (6 imagens); a de videogame aceita 1 a 4 prints de summary e não aceita
  campos de texto. Chama o modelo de visão configurável do Workers AI, aplica a
  escala ZKN 0 a 10, salva o laudo em `grading_reports` com hash de integridade
  e emite certificado público não listado em `/certificado/:code` (sem fotos nem
  dados da conta).

## Sincronizações

Comandos CLI (`cargo run --features server -- <comando>`):
`pokemon:sync`, `cards:sync [all|tcg|pocket]`, `competitive:sync`, `news:sync`,
`news:source:add`, `rag:index` e `user:admin`. As sincronizações registram
execuções nas tabelas `*_sync_runs`/`news_ingestion_runs` e são idempotentes
por hash/checksum. A publicação de notícia dispara indexação RAG em background.

## Operação

O servidor é um binário Rust (no deploy, o `server` fullstack gerado por
`scripts/build-web.sh --locked` com o manifesto de assets do `dx`) que serve a
API RPC e os assets do build web. Veja [`deployment.md`](deployment.md).
