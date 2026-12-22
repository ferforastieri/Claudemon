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
- Recuperação de senha guarda token com hash na tabela `cache`, validade de
  60 minutos, uso único e janela de reenvio de 60s; o e-mail usa Resend quando
  configurado ou transporte `log`.
- Verificação de e-mail usa link assinado com `APP_KEY` e validade de 60 min.

## Rate limits

Limites por janela de 60s no servidor: login 5 falhas por e-mail, cadastro 5,
esqueci a senha 3, reset 5, perfil 10, senha 5, reenvio de verificação 6, chat
10 por usuário, exportação 5, exclusão 3, escrita de times 10, análise de dano
30, escrita admin 30, fontes admin 10, busca/pokédex/cartas 60.

## Entrada e validação

- Toda entrada do cliente passa por validação no servidor com mensagens pt-BR e
  resposta `422 { "message", "errors": { campo: ["..."] } }`.
- Senhas exigem ao menos 8 caracteres e confirmação; senhas antigas continuam
  válidas até serem trocadas (hash bcrypt compatível).
- Times validam espécie existente, formato existente, 1–6 slots, moves 1–4,
  obrigatórios, EVs (0–252 por atributo, soma ≤ 508), IVs (0–31), cláusula de
  espécie/item e banlist em `team_format_bans`.
- SQL usa queries parametrizadas (`$1`, `$2`, ...); nunca concatene entrada em SQL.
- Não há upload de arquivos nem execução de código pelo cliente.

## SSRF

Fontes de notícias só aceitam HTTP(S) público. Cadastro e ingestão rejeitam
`localhost`, `.local`, `.internal`, loopback, IP privado, link-local, broadcast,
unspecified e multicast. Redirecionamentos e DNS rebinding ainda exigem revisão
em uma futura camada de egress.

## Dados e privacidade

- PostgreSQL é a única fonte de verdade; o schema em `database/schema.sql` é
  aplicado somente quando o banco está vazio. Nunca há migrations destrutivas
  automáticas em banco existente.
- Exportação (`/api/account/export`) e exclusão exigem autenticação; exclusão
  pede senha atual e `EXCLUIR`, removendo conta, sessões, times, chat e revisões
  associadas via FK/cascade.
- Chaves Cloudflare/Resend ficam apenas no servidor; nunca no frontend.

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
