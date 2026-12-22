# Segurança e limites

## Rate limits

| Rota | Limite | Bucket |
|---|---|---|
| `POST /api/login` | 5 falhas/min por e-mail + IP | `login:<email>|<ip>` |
| `POST /api/register` | 5/min | `register` |
| `POST /api/forgot-password` | 3/min | `forgot-password` |
| `POST /api/reset-password` | 5/min | `reset-password` |
| `POST /api/profile` | 10/min | `profile` |
| `POST /api/profile/password` | 5/min | `password` |
| `GET /api/account/export` | 5/min | `export` |
| `POST /api/account/delete` | 3/min | `delete-account` |
| `GET /api/pokedex`, `GET /api/cartas` | 60/min | `search` |
| `POST /api/admin/*` | 10–30/min | `admin-*` |
| Verificação de e-mail | 6/min | `verification-*` |

`Throttle` usa o usuário autenticado como chave e cai para o IP em convidados. O
login usa `rate_limit` manual para contar apenas falhas. A resposta é `429` com
`Retry-After`. Em produção use cache `database` ou `redis`, não `memory`.

## Headers

- CSP: modo debug libera localhost/hot reload; produção usa `'self'` com `wasm-unsafe-eval` e
  `upgrade-insecure-requests`.
- `X-Frame-Options: DENY`, `frame-ancestors 'none'`, `X-Content-Type-Options:
  nosniff`, `Referrer-Policy: strict-origin-when-cross-origin`,
  `Permissions-Policy` restritiva.
- HSTS é enviado quando `APP_URL` começa com `https://`.
- Se a Cloudflare gerenciar headers, mantenha uma única fonte de verdade para não
  duplicar/contrariar CSP.

## Cookies e CSRF

O framework define `HttpOnly`, `SameSite=Lax` e `Secure` quando `APP_URL` é
HTTPS. Não desative `SESSION_HTTP_ONLY`. CSRF é aplicado pelo middleware web do
framework; o cliente Dioxus envia `X-CSRF-TOKEN` em toda mutação.

## Body e uploads

- Corpo em memória: até 1 MB; multipart: até 2 MB.
- O app não aceita upload de arquivos hoje. Se adicionar, use `LimitUploads` e
  valide tamanho/tipo no servidor.
- Entrada é validada por `Valid<T>`; não confie em limites do cliente.

## SSRF

Fontes de notícias só aceitam HTTP(S) público. Cadastro e ingestão rejeitam
`localhost`, `.local`, `.internal`, loopback, IP privado, link-local, broadcast,
unspecified e multicast. Redirecionamentos e DNS rebinding ainda exigem revisão
em uma futura camada de egress; não remova essa checagem.

## Dependências

`cargo audit` roda no CI e o Dependabot abre atualizações semanais.
Nunca versione `.env` ou tokens. `.env.example` só contém placeholders.
