# Testes

Teste comportamento do produto, não o framework. O alvo é confiança para
refatorar e para mudar a UI sem quebrar contrato.

## Comandos

```sh
cargo test                    # toda a suíte Rust do backend
cargo test pokedex            # filtra por nome
cargo clippy --all-targets -- -D warnings
cargo fmt --check

cargo fmt --manifest-path frontend/Cargo.toml --check
cargo clippy --manifest-path frontend/Cargo.toml --target wasm32-unknown-unknown --features web -- -D warnings
scripts/verify.sh             # portão local completo
```

`cargo test` precisa de `DATABASE_URL` apontando para um Postgres real. O harness
em `src/testing.rs` usa `CACHE_STORE=memory`, `SESSION_DRIVER=memory`,
`QUEUE_CONNECTION=sync` e `refresh_database()`, que recria os bancos
descartáveis a cada teste. O CI sobe Postgres/pgvector em service container.

## Feature tests HTTP

Use `#[laravel::test]`, receba `app: Application` e exercite a rota de verdade.
Rotas de página devolvem o shell Dioxus (`assert_ok().assert_see(...)` /
headers); dados e mutações ficam em `/api/*` e são validados como JSON:

```rust
#[laravel::test]
async fn the_pokedex_lists_persisted_pokemon(app: Application) {
    let _http = client::fake()
        .with("pokeapi.co/api/v2/pokemon?*", |_| json!({ "results": [{ "name": "pikachu" }] }))
        .with("pokeapi.co/api/v2/pokemon/*", |_| json!({ /* detail */ }))
        .with("pokeapi.co/api/v2/pokemon-species/*", |_| json!({ /* species */ }));

    app.command("pokemon:sync").await.assert_successful();

    app.get("/api/pokedex")
        .await
        .assert_ok()
        .assert_json_count_at("listing.items", 1)
        .assert_json_path_where("listing.items.0.types", |types: Vec<String>| types == vec!["electric"]);
}
```

- `client::fake()` substitui a API externa; **nenhum teste toca a rede**.
- A Pokédex e as cartas leem do banco: o fake só é necessário durante
  `pokemon:sync`/`cards:sync`; página vazia e 404 saem do banco, sem chamada
  externa.
- Cartas seguem o mesmo padrão: asserções em `card_sets`, `cards`,
  `card_variants` e `card_prices`, cobrindo separação `tcg`/`pocket`, carta sem
  preço/imagem e idempotência dos snapshots.
- Contas usam `acting_as`, `with_cookies_from`, `assert_guest` e
  `assert_authenticated_as`; e-mails de verificação/reset são testados com
  `mail::fake` e os links/tokens lidos do mailable. Mutações usam `.json(...)` e
  asserções como `.assert_json_path("redirect", "/perfil")` ou validação `422`.
- Notícias usam um feed RSS inline no `client::fake`, `queue::fake` para o retry
  e asserções em `news_articles`, `news_reviews` e `news_ingestion_runs`.

Arquivos atuais:

| Arquivo | Cobre |
|---|---|
| `tests/home.rs` | home e destaques (`/api/home`) |
| `tests/pokedex.rs` | sync idempotente, banco vazio, listagem, busca, detalhe e 404 |
| `tests/competitive.rs` | sync/idempotência, checksum, período indisponível, filtros, tendência, detalhe e banco vazio |
| `tests/cards.rs` | sync de sets/cartas/variantes/preços, TCG × Pocket, carta sem preço/imagem e banco vazio |
| `tests/card_detail.rs` | detalhe com variantes, preços, histórico, relacionadas, sem preço e 404 |
| `tests/auth.rs` | cadastro, login, logout, validação e mensagens pt-BR |
| `tests/passwords.rs` | recuperação sem enumeração, token válido/expirado e nova senha |
| `tests/verification.rs` | aviso, reenvio, link válido, expirado/adulterado e convidado |
| `tests/profile.rs` | guard, dados do perfil, e-mail único, senha atual e troca de senha |
| `tests/legal.rs` | páginas legais, shell, exportação JSON, exclusão com senha/confirmação e guard |
| `tests/teams.rs` | CRUD, EVs, cláusulas de espécie/item, banlist, autorização, link público e exclusão |
| `tests/damage_analysis.rs` | análise, calculadora, entradas inválidas e autorização |
| `tests/chat.rs` | histórico, sucesso, erro/timeout do provedor, convidado, limites, registro de ferramentas e citações |
| `tests/rag.rs` | indexação idempotente, filtro publish, busca, citação e injection |
| `tests/assistant_eval.rs` | dataset dourado, métricas e baseline; avaliação real via `--ignored` |
| `tests/search.rs` | grupos Pokémon/cartas/notícias/competitivo, draft excluído, vazio e sem resultado |
| `tests/seo.rs` | robots, sitemap, canonical/OG/Twitter e noindex em páginas privadas |
| `tests/security.rs` | headers, rate limit de login, body acima do limite e SSRF em feed |
| `tests/news.rs` | ingestão RSS, dedupe, sanitização, admin, publicação, rejeição e retry |
| `tests/news_public.rs` | listagem publicada, filtros, paginação, artigo, rascunho/rejeitado e 404 |

## O que testar ao mudar

- Rota de API nova ou alterada: status, forma do JSON e regras/erros.
- Rota de página: status, `content-type`, shell HTML e metadados quando aplicável.
- Regra em service: entrada/saída e fallback (ex.: preço USD ausente, EUR presente).
- Erro externo: fake com 500/404 e resposta esperada.
- Página Dioxus: `cargo clippy --manifest-path frontend/Cargo.toml --target
  wasm32-unknown-unknown --features web -- -D warnings` e `scripts/build-web.sh`;
  se a mudança for visual, confira no navegador e anexe na PR.
- Android: `scripts/build-android.sh` quando `frontend/` ou o empacotamento mudar.

## O que não testar

- Comportamento do Laravel for Rust (sessão, middleware, cache do framework).
- Cliente HTTP do framework.
- Snapshot de HTML inteiro: quebra por mudança visual legítima e não prova contrato.

## Banco e fakes

- `refresh_database()` cria bancos por teste; não compartilhe estado entre testes.
- `queue::fake`, `mail::fake` e equivalentes entram quando o fluxo usar fila ou e-mail.
- Fake de HTTP deve casar com a URL real (incluindo query string) e devolver JSON no formato da API externa. Se o service mudar de endpoint, o teste deve falhar.
