# Arquitetura

## Visão geral

```
navegador / Tauri WebView
        │
        ▼
Laravel for Rust (rotas → handlers → services)
        │                 │
        ▼                 ▼
Inertia + React      PokeAPI / TCGdex
```

O backend renderiza páginas Inertia; o React recebe props prontas e não chama
APIs externas. O shell Tauri em `native/` abre o portal remoto, sem duplicar
telas e sem embarcar o servidor.

## Layout

| Caminho | Papel |
|---|---|
| `src/routes/` | rotas web, API e canais |
| `src/http/handlers/` | handlers finos por recurso (`home`, `chat`, `pokedex`, `cards`, `competitive`, `teams`, `auth`, `account`, `legal`, `profile`, `passwords`, `verification`, `news_admin`) |
| `src/services/` | cliente das APIs externas, DTOs, cache e regras de dados |
| `src/models/` | models, factories e policies |
| `database/migrations/` | migrations forward-only |
| `resources/js/pages/` | páginas Inertia (`Home`, `Pokedex/Index`, `Pokedex/Show`, `Cards/Index`, `News/*`, `Competitivo/*`, `Teams/*`, `Legal/*`, `Auth/*`, `Account/Profile`, `Admin/News/*`) |
| `resources/js/components/` | componentes compartilhados, incluindo `EmptyState`, `ErrorState`, `Skeleton`, `LegalPage` e `Pagination` |
| `resources/js/lib/` | utilitários de apresentação (tipos, formatação) |
| `native/` | shell Tauri 2; nenhuma regra de negócio |

## Fluxo de uma página

1. Rota em `src/routes/web.rs` aponta para o handler.
2. Handler lê `Query<T>`/parâmetros, chama um service e devolve `Inertia::render`
   com props em `camelCase`.
3. Service lê o banco (Pokédex) ou o cache (cartas); na Pokédex, a API externa
   só é chamada pelo job de sincronização, que grava os DTOs no PostgreSQL.
4. A página React renderiza; não há fetch externo no cliente.

Erros de rede viram resposta de erro do Laravel, não página meio renderizada. A
UI mostra estado vazio ou mensagem em português quando a API não tem dados.

## Autenticação

Cadastro, login, logout, verificação de e-mail, recuperação de senha e perfil usam
o guard de sessão registrado em `src/app.rs` e `Authenticated<User>` nos handlers.
As rotas de convidado passam por `RedirectIfAuthenticated`; as de conta, por
`Authenticate`. O login preserva a URL pretendida, e o perfil exige a senha atual
para alterar nome, e-mail ou senha. E-mails de verificação e reset são
enfileirados; o reset guarda tokens no cache compartilhado. As mensagens de
validação e os estados das páginas estão em pt-BR.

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

Todas as páginas usam `AppLayout`, que oferece skip link para `#main-content`,
landmarks e foco visível. Formulários usam `FormField` (label + erro associados);
estados vazios/erro usam `EmptyState`/`ErrorState`, e `Skeleton`/`PageSkeleton`
ficam disponíveis para conteúdo carregado depois. Metadados são definidos com
`head::merge`: defaults em `src/app.rs`, títulos/descrições nos handlers e
`hidden_from_robots` nas áreas de conta/admin. `/robots.txt` e `/sitemap.xml`
são gerados em `src/http/handlers/seo.rs`; páginas privadas ficam fora do índice.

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
`scripts/restore-postgres.sh` (restore destrutivo em banco separado). Observabilidade
e alertas não fazem parte desta entrega.

## Segurança

Rate limits ficam nas rotas (`Throttle`) e no login, que conta apenas falhas por
e-mail + IP. `security_headers` adiciona CSP, `X-Frame-Options: DENY`,
`nosniff`, Referrer-Policy, Permissions-Policy e HSTS quando `APP_URL` é HTTPS.
O body é limitado globalmente a 1 MB (2 MB em multipart) e a ingestão de notícias
rejeita URLs internas/loopback em cadastro e execução. Sessões usam os defaults
seguros do framework (HttpOnly, SameSite=Lax, Secure conforme `APP_URL`). Detalhes
e limites ajustáveis estão em [`security.md`](security.md).

## Ferramentas do chat

`src/services/tools.rs` registra apenas ferramentas tipadas: buscar/detalhar
Pokémon, buscar carta, preço de carta, notícias publicadas e stats competitivos.
Cada chamada valida argumentos por `serde`, retorna dados + `source`, `url`,
`retrievedAt` e rótulo, e é limitada a três execuções por mensagem. O chat envia
as definições ao provedor, executa somente nomes registrados e persiste as
citações junto da resposta. Falha de ferramenta vira resultado de erro no
contexto, sem derrubar o chat. Catálogo e extensão em [`chat-tools.md`](chat-tools.md).

## Chat

O chat autenticado usa Workers AI através do AI Gateway (`src/services/ai_chat.rs`),
com histórico em `chat_conversations`/`chat_messages` e autorização por dono.
Mensagens são limitadas a 2.000 caracteres, 10 envios/min por usuário e 40
mensagens por conversa; tokens/modelo são registrados quando o provedor informa.
O backend usa prompt de sistema em pt-BR e retorna erro honesto quando o provedor
falha, sem resposta simulada. Ferramentas/citações e RAG ficam para #16/#17.
Configuração e falhas esperadas estão em [`ai-chat.md`](ai-chat.md).

## Busca global

`/buscar?q=` consulta Pokémon, cartas, notícias publicadas e competitivo em
quatro queries agrupadas, com limite de 5 por grupo e links diretos. O termo é
preservado no cabeçalho; vazio mostra estado inicial e sem correspondência mostra
sugestões. Índices GIN com `pg_trgm` aceleram os `contains` em `pokemon.name`,
`cards.name`, `news_articles.title/summary` e `competitive_usage.pokemon_name`.
Rascunhos/rejeitados nunca aparecem.

## RAG

`documents`/`document_chunks` guardam notícias publicadas chunkadas com embeddings
de 768 dimensões e índice vetorial pgvector. `rag:index` e o job `IndexDocuments`
são idempotentes por hash de conteúdo e substituem chunks ao reindexar; apenas
artigos `published` entram. A busca combina similaridade vetorial e texto, com
top-k, filtros de tipo/idioma e limite de custo. O resultado vira ferramenta do
chat (`search_documents`) com trechos delimitados como dados não confiáveis e
citações de documento/trecho. Detalhes em [`rag.md`](rag.md).

## Avaliações do assistente

`evals/assistant_cases.json` versiona perguntas, ferramentas esperadas, fatos,
fontes e prazo de atualidade. O harness em `tests/assistant_eval.rs` roda no CI
com provedor fake e falha se factual, ferramentas, citações, idioma ou atualidade
ficarem abaixo do baseline. A mesma suíte pode ser executada com o provedor real
via teste `--ignored`, fora da suíte padrão. Casos subjetivos têm roteiro de
revisão humana em `evals/human-review.md`. Detalhes em
[`assistant-evals.md`](assistant-evals.md).

## Dano e análise

O motor roda em Rust (`src/services/damage.rs`), sem chamada externa por
request. Ele usa stats base da Pokédex, EVs/IVs, natureza, item, habilidade,
STAB, efetividade, clima/terreno e crítico. A análise deriva fraquezas,
resistências, imunidades, cobertura e velocidade. O cálculo é determinístico:
nível 100, rolagem de 85%–100% do dano máximo, sem RNG. O catálogo de moves é
estático e cobre os principais moves competitivos; moves fora dele retornam erro
claro. Fórmula e limites estão em [`damage-formula.md`](damage-formula.md).

## Privacidade e dados

`/privacidade`, `/termos`, `/cookies` e `/contato` são públicas e linkadas no
rodapé e no cadastro. O rodapé declara o projeto de fã sem vínculo com Nintendo,
The Pokémon Company, Creatures ou Game Freak. Usuários autenticados podem baixar
um JSON com seus dados em `/conta/dados` e excluir a conta em `/conta/excluir`,
confirmando a senha atual e a palavra `EXCLUIR`; a exclusão remove o usuário e
encerra a sessão. Backups podem permanecer por até 30 dias, como documentado.

## Dados externos e cache

- **PokéAPI** (`src/services/pokeapi.rs`): usada apenas pela sincronização. O
  comando `pokemon:sync` e o job `SyncPokemon` percorrem a listagem em lotes,
  fazem upsert por id com retries/backoff e registram origem, data da fonte e
  contagens em `pokemon_sync_runs`. As páginas leem `src/services/pokedex.rs`
  diretamente do PostgreSQL; não há chamada externa no request.
- **TCGdex** (`src/services/tcgdex.rs`): usada apenas pela sincronização. O
  comando `cards:sync` e o job `SyncCards` percorrem os sets por domínio (`tcg`
  e `pocket`) em lotes, com retries/backoff e contagens em `card_sync_runs`.
  Sets, cartas, variantes e snapshots de preço ficam no PostgreSQL; `/cartas`,
  `/cartas/{id}` e os destaques da home leem `src/services/cards.rs`, sem
  chamada externa no request. O detalhe monta o histórico por dia e variante a
  partir dos snapshots. Preços vêm de `pricing.tcgplayer` (USD) e `pricing.cardmarket`
  (EUR), mantendo variante e data da fonte; imagens usam a base do TCGdex com
  `/high.webp`.

Regras:

- Toda chamada externa nova passa por um service com cache e tratamento de 404.
- Timeout, status inesperado e payload inválido são erro do service, não do
  handler.
- Novos dados externos só entram em tabela por uma Issue de sincronização com
  origem, data e idempotência; a Pokédex e as cartas seguem esse contrato.
- Formatos e valores de preço são exibidos como vêm da fonte; converta moeda só
  quando houver regra explícita.

## Banco e estado

A Pokédex é persistida no Postgres (Pokémon, tipos, habilidades, stats,
espécie e execuções de sync). As cartas também são persistidas (sets, cartas,
variantes e snapshots de preço por variante/moeda/dia), separadas por domínio
`tcg` e `pocket`. O Postgres também guarda sessões e cache quando configurado.
pgvector está aprovado apenas para a fase de busca/RAG; não introduza
embeddings antes da Issue correspondente.

## Ferramentas do chat

`src/services/tools.rs` registra apenas ferramentas tipadas: buscar/detalhar
Pokémon, buscar carta, preço de carta, notícias publicadas e stats competitivos.
Cada chamada valida argumentos por `serde`, retorna dados + `source`, `url`,
`retrievedAt` e rótulo, e é limitada a três execuções por mensagem. O chat envia
as definições ao provedor, executa somente nomes registrados e persiste as
citações junto da resposta. Falha de ferramenta vira resultado de erro no
contexto, sem derrubar o chat. Catálogo e extensão em [`chat-tools.md`](chat-tools.md).

## Chat

A home tem um chat **demonstrativo**: responde localmente e deixa claro que a IA
ainda não está conectada. Não simule uma resposta de provedor nem exponha chave
de IA no frontend. A integração real (Workers AI/AI Gateway, limites e citações)
tem Issue própria.

## Native

`native/` contém só o shell Tauri. O portal continua sendo o React/Inertia
servido pelo Laravel. Configuração de release exige URL HTTPS e identificador
explícitos; os testes de configuração rodam com `npm run native:test`.

## Diretrizes

- Handlers lean e resource-oriented; regra de domínio fica no service.
- DTOs com `serde(rename_all = "camelCase")` para o frontend.
- Sem segredo, token ou chave Cloudflare em `resources/js/`.
- Toda chamada externa tem teste com fake; nenhum teste depende de rede.
- Novas páginas seguem os componentes e o visual slate/emerald existentes.
