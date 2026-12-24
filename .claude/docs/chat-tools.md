# Ferramentas do chat

## Catálogo

| Nome | Entrada | Fonte |
|---|---|---|
| `search_pokemon` | `query` | Pokédex local (PostgreSQL) |
| `pokemon_detail` | `name` | Pokédex local |
| `search_card` | `query` | Cartas TCG persistidas |
| `card_price` | `card_id` | Cartas/preços persistidos |
| `published_news` | `query` opcional | Notícias `published` |
| `competitive_stats` | `pokemon`, `format?`, `rating?` | Snapshots Smogon |
| `search_documents` | `query`, `kind?`, `language?` | RAG em `document_chunks` |
| `evaluate_game_rarity` | `pokemon`, `game`, `origin?`, `year?`, `shiny?`, `event?`, `ribbon?`, `ball?`, `level?`, `notes?` | Ziken Grade (salva laudo e certificado) |

As oito ferramentas são expostas em `tools::definitions()` ao modelo; `evaluate_game_rarity` exige usuário logado, salva o laudo em `grading_reports` e devolve a nota ZKN 0 a 10 e o link `/certificado/:code` (o chat anexa esse link à resposta se o modelo omitir);
`search_documents` alimenta o RAG com dados marcados como não confiáveis. Cada execução retorna `data` e citações com `source`, `url`
quando houver, `retrievedAt` e `label`. Somente nomes registrados no `match` de
`tools::execute` são executados; argumentos inválidos retornam erro seguro
(`422`), e ferramenta não registrada também.

## Limites

- Até 3 ferramentas por mensagem.
- Ferramenta com erro não derruba o chat: o erro vai ao modelo como resultado.
- Sem SQL livre, execução de código ou ferramenta fora do registro.
- Stats competitivos usam o snapshot mais recente que combine formato/rating.
- `evaluate_game_rarity` nunca afirma legitimidade garantida; o laudo marca o que ficou “não confirmado” e é virtual, não certificação oficial.

## Como adicionar

1. Defina um struct de argumentos com `Deserialize`.
2. Adicione a definição em `definitions()` com JSON Schema estrito.
3. Implemente o braço em `execute` usando service existente.
4. Retorne `ToolResult` com `Citation` verificáveis.
5. Adicione teste de contrato e de chat com fake do provedor.
