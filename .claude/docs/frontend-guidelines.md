# Guia do frontend Dioxus

Normas curtas para páginas e componentes em `frontend/`.

## Estrutura

- Rotas no enum `Route` em `frontend/src/main.rs` (`#[derive(Routable)]`), com a
  rota de página correspondente em `src/routes/web.rs` (via `pages::shell`) e o
  endpoint JSON em `src/routes/api.rs`.
- Páginas em `frontend/src/pages/`, agrupadas por domínio; componentes
  reutilizáveis em `frontend/src/components/`. CSS em
  `frontend/assets/app.css` (sem Tailwind).
- `AppLayout` envolve todas as rotas via `#[layout(AppLayout)]` e oferece skip
  link para `#main-content`, header, busca global, navegação e footer.
- Use `Link` para navegação interna e `use_navigator().push(String)` após
  mutações. Filtros e paginação vivem na query string e aparecem como campos
  `Option<String>`/`Option<u32>` no enum `Route`.

## Dados e formulários

- Carregue dados com `use_resource(use_reactive!(|(deps)| async move { ... }))`
  chamando `api::get`/`api::post`/`api::put`/`api::delete`.
- Enquanto `None`, renderize `PageSkeleton`; em `Err`, `ErrorState` com
  `error.status`/`error.message` (use `error.is_not_found()`/`is_unauthorized()`
  para mensagens específicas).
- Formulários usam `FormField` (label + erro + dica associados), `StatusBanner`
  para mensagens e `FormErrorSummary` para resumo. Erros de validação vêm em
  `ApiError.errors` com chaves como `email`, `password_confirmation`,
  `slots.0.species`.
- Mutações enviam JSON, desabilitam o botão durante o envio (`processing`),
  atualizam `AppState.flash`, chamam `api::refresh_session(state)` quando a
  sessão muda e navegam para `response.redirect`.
- Todo texto visível fica em pt-BR. Datas, moedas e rótulos de tipo usam
  `frontend/src/format.rs`.

## Acessibilidade e imagens

- Tenha um único `h1` por página; use `section`, `header`, `main`, `nav` e
  `footer` como landmarks.
- Não remova o `:focus-visible` global. Botões só com ícone precisam de
  `aria_label`.
- Imagens informativas têm `alt`; decorativas usam `alt: ""` e `aria_hidden:
  "true"` quando aplicável. Áreas com mensagens dinâmicas usam `role="status"`
  ou `role="alert"`.
- Estados vazios usam `EmptyState` com título, descrição e ação opcional.

## Metadados e rotas privadas

- `pages::shell(title, description)` chama `head::merge` e renderiza o shell
  com canonical, OG e Twitter configurados em `src/app.rs`.
- Áreas de conta/admin ficam no grupo autenticado em `src/routes/web.rs` com
  `.with_head(Head::new().hidden_from_robots())`.
- Rotas públicas novas entram em `/sitemap.xml` e não nas regras `Disallow` do
  `robots.txt`.

## Build e verificação

```sh
scripts/build-web.sh
cargo fmt --manifest-path frontend/Cargo.toml --check
cargo clippy --manifest-path frontend/Cargo.toml --target wasm32-unknown-unknown --features web -- -D warnings
scripts/build-android.sh   # quando o empacotamento Android for afetado
```
