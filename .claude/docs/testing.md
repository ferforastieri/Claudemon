# Testes

Teste comportamento do produto, não o framework. O alvo é confiança para
refatorar e para mudar a UI sem quebrar contrato.

## Comandos

```sh
DATABASE_URL=postgres://postgres:password@127.0.0.1:5432/claudemon cargo test --features server
cargo clippy --all-targets --features server -- -D warnings
cargo clippy --target wasm32-unknown-unknown --features web -- -D warnings
cargo fmt --check
scripts/verify.sh                # portão local completo
```

O backend usa PostgreSQL com `pgvector` (`pgvector/pgvector:pg18` na CI). Os
testes de integração usam `DATABASE_URL`; o schema é criado por
`database/schema.sql` quando o banco está vazio.

## O que testar

- Serviços de domínio: Pokédex, cartas, competitivo, notícias, times, análise e
  calculadora de dano (testes puros em `src/services/damage.rs`).
- Fluxos RPC: cadastro/login/perfil/sessão, recuperação de senha e verificação
  de e-mail, CRUD de times com cláusulas/banlist, moderação de notícias.
- RAG e IA: indexação idempotente (`documents`/`document_chunks`), busca
  vetorial/textual, ferramentas e citações; em testes automatizados use um
  provedor HTTP fake ou as variáveis de override de teste, sem rede real.
- Frontend Dioxus: `clippy` wasm + `scripts/build-web.sh`; mudanças visuais são
  verificadas no navegador e anexadas na PR.
- Android: `scripts/build-android.sh` quando `src/`, `android/`, `Cargo.toml`
  ou `Dioxus.toml` forem tocados.

## Banco e fakes

- Nunca rode testes destrutivos no banco de produção; use banco de teste/CI.
- O schema de teste deve ser o mesmo de `database/schema.sql`; trate o schema
  como contrato imutável (mesmas tabelas/colunas).
- Chamadas externas (PokéAPI, TCGdex, Smogon, Workers AI) não devem depender
  de rede nos testes da CI.

## O que não testar

- Comportamento interno do Dioxus, do router ou do Axum.
- Snapshot de HTML inteiro: quebra por mudança visual legítima e não prova contrato.

## Ziken Grade

- `cargo test --features server` cobre parsers/validação da escala ZKN 0 a 10,
  normalização de número/nome, casamento por sigla sincronizada da coleção
  contra duplicata do Pocket, nome exato de coleção (Base Set × Base Set 2),
  total impresso e empate ainda não resolvido, além do fluxo completo de
  integração com um provedor de IA falso: scan de carta (casando no catálogo
  interno `cards`/`card_sets`), scan de print de summary, scan de imagem
  desconhecida, 6 fotos obrigatórias de carta (frente, verso e 4 lados),
  avaliação de videogame só por prints (sem aceitar campos de texto), histórico
  privado, certificado público sem login, autorização e imagem inválida. O
  teste confirma também que `evaluate_game_rarity` não existe mais nas
  ferramentas do chat.
- O teste usa `CLAUDEMON_AI_API_BASE` apontando para um servidor HTTP local
  efêmero; nenhuma chamada real ao Workers AI é feita na suíte.

## Teclado mobile

- No fluxo E2E mobile (390 px), focar campos de cadastro, chat e times/busca e reduzir a altura do viewport para simular o teclado deve manter o campo focado dentro da área visível, com `interactive-widget=resizes-content` no meta viewport e `font-size: 16px` nos campos. A tela `/avaliacao` não tem campos de texto: o teste confere que o envio único não contém inputs digitáveis.
- No Android nativo, validar no aparelho que o campo focado sobe acima do teclado ao abrir o IME; `MainActivity` usa `SOFT_INPUT_ADJUST_RESIZE` e `src/keyboard.rs` re-centraliza o campo ativo em `SurfaceResized`.
