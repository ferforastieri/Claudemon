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

Uma única crate Dioxus 0.7 em Rust provê web, backend e Android. O backend é
compilado com `server` e executado por `dioxus::serve`/`dioxus::server::router`
(Axum). O cliente web usa `web` (WebAssembly); o Android usa `native`
(`dioxus/native`, Blitz/Vello/WGPU/Winit) com uma `NativeActivity`. Não há
Laravel, SQLite, HTML shell separado, Inertia, React, Vite, Tailwind, Node,
Tauri ou WebView.

## Layout

| Caminho | Papel |
|---|---|
| `Cargo.toml` | Crate única; features `web`, `native` e `server` |
| `src/main.rs` | `main`, `Route` (`#[derive(Routable)]`), `AppState`, CLI e lançamento por plataforma |
| `src/rpc.rs` | Server functions `api_rpc` (`POST /api/rpc`) e `account_export` |
| `src/server.rs` | Dispatch da API, validação, auth/sessões, times, chat, admin, CLI |
| `src/db.rs` | Pool PostgreSQL (`DATABASE_URL`) e bootstrap do schema |
| `src/config.rs` | Configuração de ambiente (IA/Cloudflare, APP_KEY, bcrypt, HTTP) |
| `src/mail.rs` | E-mails de verificação/reset (Resend ou log) |
| `src/error.rs` | `AppError` e formato JSON de erros de validação |
| `src/services/` | Pokédex, cartas, competitivo, notícias, times, dano, busca, IA, embeddings, RAG, ferramentas e sincronizações |
| `src/api.rs` | Cliente RPC unificado para web/native, token e URLs |
| `src/types.rs` | DTOs serde compartilhados (camelCase) |
| `src/format.rs` | Formatação de datas, preços, tipos e rótulos |
| `src/pages/` | Páginas por domínio |
| `src/components/` | Layout, chat, ícones, sprites, tiles e primitivos |
| `database/schema.sql` | Schema PostgreSQL exato (37 tabelas, extensões, índices e constraints) |
| `assets/` | CSS e marca, empacotados via `asset!` e `dx` |
| `android/MainActivity.kt` | Subclasse de `android.app.NativeActivity` |
| `Dioxus.toml` / `build.rs` | Configuração Dioxus e injeção de `CLAUDEMON_API_URL` |

## Banco de dados

- PostgreSQL via SQLx (`DATABASE_URL`), com as extensões `vector` e `pg_trgm`.
- O schema em `database/schema.sql` replica exatamente as migrations antigas:
  `users`, `sessions`, `cache`, `cache_locks`, `jobs`, `failed_jobs`,
  `job_batches`, `job_batch_jobs`, `pokemon*`, `card_*`, `cards`,
  `news_*`, `competitive_*`, `teams`, `team_pokemon`, `team_format_bans`,
  `chat_conversations`, `chat_messages`, `documents`, `document_chunks`,
  `migrations` e sequências/índices/constraints.
- Em um banco existente (com `public.users`), o app **não** executa DDL nem
  altera dados. Em banco vazio, `migrate`/primeira inicialização aplica o schema
  completo.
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
- Recuperação de senha usa a tabela `cache` (chave `password_reset:web:{id}`,
  token com hash e validade de 60 minutos, janela de reenvio de 60s).
- Verificação de e-mail gera link assinado com `APP_KEY` e validade de 60
  minutos; a rota `/verify-email/:id/:hash` confirma pelo cliente autenticado.
- O primeiro admin é promovido pelo comando `user:admin <email>`.

## IA, RAG e ferramentas

- `src/services/embeddings.rs` chama Workers AI/AI Gateway e valida vetores de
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
