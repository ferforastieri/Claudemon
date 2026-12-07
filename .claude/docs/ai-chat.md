# Chat com IA

## Configuração

Variáveis (nunca no frontend):

| Variável | Uso |
|---|---|
| `CLOUDFLARE_ACCOUNT_ID` | Conta Cloudflare |
| `CLOUDFLARE_API_TOKEN` | Token com permissão de Workers AI |
| `CLOUDFLARE_AI_GATEWAY_ID` | Gateway do AI Gateway (`default` se vazio) |
| `CLOUDFLARE_AI_MODEL` | Modelo Workers AI |
| `AI_CHAT_TIMEOUT` | Timeout em segundos (padrão 30) |

O backend monta `gateway.ai.cloudflare.com/v1/{account}/{gateway}/workers-ai/v1/chat/completions`.
Sem configuração válida, o chat responde com erro honesto; não há mock.

## Limites e persistência

- Requer login. Histórico por conta em `chat_conversations`/`chat_messages`.
- 2.000 caracteres por mensagem, 10 envios/min por usuário, 40 mensagens por conversa.
- Prompt de sistema em pt-BR; o modelo deve admitir quando não sabe.
- Tokens de prompt/completion/total e modelo são gravados quando retornados.
- UI cobre envio, cancelamento, erro e retry; não há streaming token a token nesta versão.

## Falhas esperadas

- `429`: limite de envios; aguarde o `Retry-After`.
- `502/504`: provedor indisponível/timeout; a mensagem do usuário permanece no histórico e a UI oferece retry.
- Configuração ausente: erro de provedor; verifique as variáveis no servidor.

## Fora de escopo

Ferramentas, citações estruturadas, RAG, uploads, voz e simulação de batalha.
