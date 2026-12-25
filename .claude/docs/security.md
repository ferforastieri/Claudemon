# Segurança e limites

## Sessão e autenticação

- Senhas usam bcrypt `$2y$` (`BCRYPT_ROUNDS`, padrão 12), compatível com os
  hashes existentes da tabela `users`.
- Login/cadastro geram token opaco de 32 bytes em `sessions.id` (tabela
  original), com `user_id`, `payload` e `last_activity`. A validação faz
  `sessions JOIN users`.
- O token trafega no `RpcRequest` e é guardado em memória; no web também em
  `localStorage` (`claudemon.auth`). Logout remove a linha e devolve
  `clear_token`.
- O primeiro admin é promovido via `user:admin <email>` ou `UPDATE users SET
  is_admin = true`. Rotas `/api/admin/*` exigem `is_admin` (403/401).

## Rate limits

Limites por janela de 60s no servidor: login 5 falhas por e-mail, cadastro 5,
perfil 10, senha 5, chat 10 por usuário, exportação 5, exclusão 3, escrita de
times 10, análise de dano 30, escrita admin 30, fontes admin 10,
busca/pokédex/cartas 60, Ziken Grade (identificar/avaliar) 6 por usuário,
histórico de laudos 60, consulta pública de certificado 120.

## Entrada e validação

- Toda entrada do cliente passa por validação no servidor com mensagens pt-BR e
  resposta `422 { "message", "errors": { campo: ["..."] } }`.
- Senhas exigem ao menos 8 caracteres e confirmação; senhas antigas continuam
  válidas até serem trocadas (hash bcrypt compatível).
- Times validam espécie existente, formato existente, 1–6 slots, moves 1–4,
  obrigatórios, EVs (0–252 por atributo, soma ≤ 508), IVs (0–31), cláusula de
  espécie/item e banlist em `team_format_bans`.
- SQL usa queries parametrizadas (`$1`, `$2`, ...); nunca concatene entrada em SQL.
- O Ziken Grade recebe imagens apenas em data URLs base64 via RPC autenticado
  (`POST /api/grading/identify`, `/api/grading/card/evaluate`,
  `/api/grading/game/evaluate`), sem campos de texto na avaliação. Limita 6 MB
  por foto, 36 MB por avaliação (6 fotos de carta, 4 prints de videogame), aceita
  só JPEG/PNG/WebP reais (magic bytes e dimensões verificados), rejeita
  dimensões abusivas e normaliza para JPEG de até 1280 px no servidor antes de
  chamar o Workers AI. A carta só é avaliada após reconhecimento no catálogo
  interno `cards` e envio de frente, verso e 4 lados; videogame exige 1 a 4
  prints de summary. O limite de corpo do router é 64 MB; o visitante não acessa
  rotas de avaliação nem histórico (401).
- Certificados públicos usam código aleatório longo (12 caracteres em
  `ZKN-XXXX-XXXX-XXXX`), link não listado com `noindex`, exibem apenas o laudo
  virtual (sem fotos, e-mail ou id de usuário) e não são certificação oficial
  PSA/TAG.

## SSRF

Fontes de notícias só aceitam HTTP(S) público. Cadastro e ingestão rejeitam
`localhost`, `.local`, `.internal`, loopback, IP privado, link-local, broadcast,
unspecified e multicast. Redirecionamentos e DNS rebinding ainda exigem revisão
em uma futura camada de egress.

## Dados e privacidade

- PostgreSQL é a única fonte de verdade; o schema em `database/schema.sql` é
  aplicado quando o banco está vazio. Em banco existente nunca há migrations
  destrutivas: só adições idempotentes (`grading_reports` e
  `card_sets.abbreviation`).
- Exportação (`/api/account/export`) e exclusão exigem autenticação; exclusão
  pede senha atual e `EXCLUIR`, removendo conta, sessões, times, chat e revisões
  associadas via FK/cascade.
- Chaves Cloudflare ficam apenas no servidor; nunca no frontend.

## Dependências

`cargo audit` roda no CI e o Dependabot abre atualizações semanais. Nunca
versione `.env` ou tokens.


## Auditoria de dependências

O `cargo audit` roda no CI. As duas advisories `RUSTSEC-2026-0194` e
`RUSTSEC-2026-0195` (quick-xml 0.30) estão ignoradas em `.cargo/audit.toml`
porque vêm apenas de `zbus_xml` no stack opcional de acessibilidade desktop
Linux (o XML é do D-Bus do sistema, não de entrada do usuário) e não são
compiladas no servidor, web ou Android. O SQLx usa apenas o driver PostgreSQL
(`sqlx-core` + `sqlx-postgres`), sem drivers SQLite/MySQL no lockfile.
