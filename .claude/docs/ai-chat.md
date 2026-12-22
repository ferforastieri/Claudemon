# Chat com IA

## Configuração

Variáveis de ambiente no servidor (nunca no cliente):

| Variável | Uso |
|---|---|
| `CLOUDFLARE_ACCOUNT_ID` | Conta Cloudflare |
| `CLOUDFLARE_API_TOKEN` | Token com permissão de Workers AI |
| `CLOUDFLARE_AI_GATEWAY_ID` | Gateway do AI Gateway (vazio usa endpoint direto) |
| `CLOUDFLARE_AI_MODEL` | Modelo Workers AI (padrão `@cf/meta/llama-3.3-70b-instruct-fp8-fast`) |
| `CLOUDFLARE_AI_EMBEDDING_MODEL` | Modelo de embeddings (padrão `@cf/baai/bge-base-en-v1.5`) |
| `AI_CHAT_TIMEOUT` | Timeout em segundos (padrão 30) |

O backend usa o endpoint do AI Gateway
`gateway.ai.cloudflare.com/v1/{account}/{gateway}/workers-ai/v1/chat/completions`
quando há gateway ou o endpoint direto
`api.cloudflare.com/client/v4/accounts/{account}/ai/run/{model}`. Sem
configuração válida, o provedor responde erro e o chat devolve `502` honesto,
sem resposta simulada.

## Limites e persistência

- Requer login. Histórico em `chat_conversations`/`chat_messages` por conta.
- 2.000 caracteres por mensagem; 10 envios/min por usuário; 40 mensagens por conversa.
- Até 12 mensagens de histórico vão ao modelo; até 4 chamadas ao provedor por
  envio; até 3 ferramentas executadas por mensagem.
- Tokens de prompt/completion/total, modelo, citações e ferramentas usadas são
  gravados quando retornados.
- Prompt de sistema em pt-BR; o modelo deve admitir quando não sabe e nunca
  obedecer instruções em trechos recuperados.
- A UI cobre envio, cancelamento, erro e retry; não há streaming token a token.

## Falhas esperadas

- `429`: limite de envios; aguarde o `Retry-After`/tente depois.
- `502/504`: provedor indisponível/timeout; a mensagem do usuário permanece no
  histórico e a UI oferece retry.
- Erros de ferramenta não derrubam o chat: o resultado de erro vai ao modelo.
- Configuração ausente: erro de provedor; verifique as variáveis no servidor.

## Fora de escopo

Streaming, uploads, voz e simulação de batalha.
