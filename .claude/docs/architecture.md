# Arquitetura

## Visão geral

```
navegador / app Android (Dioxus)
              │  JSON /api/*
              ▼
Laravel for Rust (rotas → handlers → services)
              │                 │
              ▼                 ▼
PostgreSQL + pgvector      PokeAPI / TCGdex / Smogon
```

O frontend é um único código Dioxus em Rust (`frontend/`) compilado para web
(wasm32) e Android (nativo pelo Dioxus CLI). O backend expõe JSON em `/api/*`;
as rotas de página apenas servem o shell HTML com metadados de SEO, token CSRF
e o bundle Dioxus. Não há Inertia, React, Vite, Tailwind, Node ou Tauri.

## Layout

| Caminho | Papel |
|---|---|
| `src/routes/web.rs` | rotas de página (shell Dioxus) e redirects de autenticação |
| `src/routes/api.rs` | API JSON em `/api/*` (público e autenticado) |
| `src/http/handlers/` | handlers finos por recurso (`home`, `pokedex`, `cards`, `search`, `news`, `news_admin`, `competitive`, `teams`, `chat`, `auth`, `passwords`, `verification`, `profile`, `account`, `session`, `pages`) |
| `src/http/middleware/` | origem canônica e headers de segurança/CSP |
| `src/services/` | cliente das APIs externas, DTOs, cache e regras de dados |
| `src/models/` | models, factories e policies |
| `database/migrations/` | migrations forward-only |
| `frontend/src/main.rs` | enum `Route`, `AppState` (sessão/flash) e bootstrap |
| `frontend/src/api.rs` | HTTP web (gloo-net + cookies) e nativo (reqwest + cookie store) |
| `frontend/src/types.rs` | DTOs serde espelhando a API JSON |
| `frontend/src/components/` | layout, chat, tiles, gráficos, formulários e estados |
| `frontend/src/pages/` | páginas Dioxus por domínio |
| `frontend/assets/app.css` | CSS responsivo e tokens visuais |
| `resources/views/app.html` | shell HTML com head, CSRF e entrypoint Dioxus |
| `scripts/build-web.sh` | build `dx --web --release` + cópia para `public/assets` |
| `scripts/build-android.sh` | build `dx bundle --platform android` → `dist/claudemon.apk` |
| `scripts/verify.sh` | portão local (fmt, clippy, testes, frontend web) |

## Fluxo de uma requisição

1. Uma rota de página em `src/routes/web.rs` valida a sessão (quando privada) e
   renderiza `pages::shell` com título/descrição via `head::merge`.
2. O navegador ou o app Android carrega o bundle Dioxus e resolve a rota em
   `frontend/src/main.rs`.
3. A página usa `use_resource` para chamar `/api/*` via `frontend/src/api.rs`.
4. O handler Rust valida `Query<T>`/`Valid<T>`, chama um service e devolve
   `Json<Value>` em camelCase (ou erro de validação/abort em JSON).
5. A página renderiza o estado, aplica `document::Title` e navega com
   `use_navigator` usando o campo `redirect` das mutações.

Não há chamada a APIs externas no cliente: PokéAPI, TCGdex e Smogon são
sincronizados por commands/jobs no servidor e lidos do PostgreSQL.

## Autenticação e sessão

Cadastro, login, logout, verificação de e-mail, recuperação de senha e perfil
usam a sessão do framework. A API devolve `user` em `/api/session`; o frontend
guarda o token CSRF retornado e o envia em `X-CSRF-TOKEN` nas mutações. Rotas
protegidas de página redirecionam para `/login`; rotas `/api/*` protegidas
respondem `401` para clientes JSON. O app Android mantém cookies via
`reqwest` com cookie store em memória.

## Notícias

Fontes RSS/Atom ficam em `news_sources`; a ingestão (`news:sync` e o job
`IngestNewsSource`) deduplica por URL canônica, normaliza a data de publicação e
sanitiza o conteúdo com `feed-rs`. Todo artigo entra como `draft`; publicar ou
rejeitar exige `AdminPolicy` e registra revisor, data e nota em `news_reviews`.
O primeiro admin é criado por `user:admin <email>`. O painel
`/admin/noticias` lista rascunhos, histórico e a saúde das execuções. O portal
público `/noticias` e `/noticias/{slug}` expõe apenas artigos `published`, com
filtros por fonte/data, fonte original linkada e conteúdo sanitizado.

## Competitivo

`competitive:sync <mês> <formato> <rating>` baixa o JSON de caos do Smogon,
valida mês/formato/rating, calcula SHA-256 do conteúdo e importa snapshots,
uso por Pokémon e breakdowns (moves, itens, habilidades, parceiros e spreads)
em uma transação. O checksum evita reimportar o mesmo recorte; um recorte
alterado substitui as linhas daquele período. `/competitivo` lista períodos e
filtra por geração/formato/mês/rating; o detalhe mostra percentuais e a
tendência contra o mês anterior. A fonte e a data de importação aparecem na UI.

## Acessibilidade e SEO

`AppLayout` no Dioxus oferece skip link para `#main-content`, landmarks e foco
visível. Formulários usam `FormField` (label + erro associados); estados
vazios/erro usam `EmptyState`/`ErrorState`; `PageSkeleton` cobre carregamento.
Metadados de página são renderizados no servidor em `resources/views/app.html`
via `head::merge` (canonical, OG, Twitter, noindex em áreas privadas) e o
Dioxus atualiza o título no cliente. `/robots.txt` e `/sitemap.xml` ficam em
`src/http/handlers/seo.rs`.

## Times

Usuários autenticados criam até seis slots em `/times`, com espécie existente na
Pokédex, quatro moves, item, habilidade, natureza, EVs (0–252 por stat e até 508
no total) e IVs (0–31). O formato precisa existir nos snapshots competitivos.
`TeamPolicy` limita leitura/edição/exclusão ao dono. A validação aplica cláusula
de espécie, cláusula de item em formatos `vgc`/`doubles` e bans cadastrados em
`team_format_bans` para o formato. Cada time recebe um token público usado em
`/times/publico/{token}`, que expõe apenas nome, formato e slots — nunca dados da
conta.

## Operação

`deploy/systemd/` traz unidades para app, worker e backup diário; `deploy/Caddyfile`
é o template HTTPS. O runbook em [`deployment.md`](deployment.md) cobre deploy,
rollback, restore, cron do scheduler, rotação de segredo e limites atuais.
Backups usam `scripts/backup-postgres.sh` (pg_dump custom, checksum, retenção) e
`scripts/restore-postgres.sh` (restore destrutivo em banco separado). O deploy
Gitea builda os assets web com `scripts/build-web.sh` antes de compilar o
binário. Observabilidade e alertas não fazem parte desta entrega.

## Segurança

Rate limits ficam nas rotas (`Throttle`) e no login, que conta apenas falhas por
e-mail + IP. `security_headers` adiciona CSP (com `wasm-unsafe-eval` para o
Dioxus), `X-Frame-Options: DENY`, `nosniff`, Referrer-Policy,
Permissions-Policy e HSTS quando `APP_URL` é HTTPS. O body é limitado globalmente
a 1 MB (2 MB em multipart) e a ingestão de notícias rejeita URLs internas/loopback
em cadastro e execução. Sessões usam os defaults seguros do framework (HttpOnly,
SameSite=Lax, Secure conforme `APP_URL`). Detalhes e limites ajustáveis estão em
[`security.md`](security.md).

## Chat, RAG e avaliações

O chat autenticado usa Workers AI através do AI Gateway (`src/services/ai_chat.rs`),
com histórico em `chat_conversations`/`chat_messages` e autorização por dono.
Mensagens são limitadas a 2.000 caracteres, 10 envios/min por usuário e 40
mensagens por conversa. Ferramentas tipadas (`src/services/tools.rs`) consultam
Pokédex, cartas, notícias, competitivo e documentos RAG, retornando dados com
fonte, URL e data; falhas de provedor retornam erro honesto (`502`) sem resposta
simulada. `documents`/`document_chunks` guardam notícias publicadas chunkadas
com embeddings de 768 dimensões e índice pgvector; `rag:index` e `IndexDocuments`
são idempotentes. `evals/assistant_cases.json` e `tests/assistant_eval.rs` rodam
no CI com provedor fake. Detalhes em [`ai-chat.md`](ai-chat.md), [`rag.md`](rag.md)
e [`assistant-evals.md`](assistant-evals.md).

## Busca global

`/buscar?q=` consulta Pokémon, cartas, notícias publicadas e competitivo em
quatro queries agrupadas, com limite de 5 por grupo e links diretos. O termo é
preservado no cabeçalho; vazio mostra estado inicial e sem correspondência mostra
sugestões. Índices GIN com `pg_trgm` aceleram os `contains` em `pokemon.name`,
`cards.name`, `news_articles.title/summary` e `competitive_usage.pokemon_name`.
Rascunhos/rejeitados nunca aparecem.

## Dano e privacidade

O motor de dano roda em Rust (`src/services/damage.rs`), sem chamada externa por
request: usa stats da Pokédex, EVs/IVs, natureza, item, habilidade, STAB,
efetividade, clima/terreno e crítico, de forma determinística (nível 100,
rolagem de 85%–100% do dano máximo). `/privacidade`, `/termos`, `/cookies` e
`/contato` são públicas; usuários autenticados exportam dados em
`/api/account/export` e excluem a conta em `/api/account/delete` confirmando a
senha e `EXCLUIR`.
