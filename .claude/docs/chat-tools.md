# Ferramentas do chat

## Catálogo

| Nome | Entrada | Fonte |
|---|---|---|
| `search_pokemon` | `query` | Pokédex local |
| `pokemon_detail` | `name` | Pokédex local |
| `search_card` | `query` | Cartas TCG persistidas |
| `card_price` | `card_id` | Cartas/preços persistidos |
| `published_news` | `query` opcional | Notícias `published` |
| `competitive_stats` | `pokemon`, `format?`, `rating?` | Smogon |

Cada execução retorna `data` e citações com `source`, `url` quando houver,
`retrievedAt` e `label`. Somente nomes registrados em `tools::definitions()` são
executados; argumentos inválidos retornam erro seguro.

## Limites

- Até 3 ferramentas por mensagem.
- Ferramenta com erro não derruba o chat: o erro vai ao modelo como resultado.
- Sem SQL livre, execução de código ou ferramenta fora do registro.
- Stats competitivos usam o snapshot mais recente que combine formato/rating.

## Como adicionar

1. Defina um struct de argumentos com `Deserialize`.
2. Adicione a definição em `definitions()` com JSON Schema estrito.
3. Implemente o braço em `execute` usando service/model existente.
4. Retorne `ToolResult` com citações verificáveis.
5. Adicione teste de contrato e de chat com fake do provedor.
