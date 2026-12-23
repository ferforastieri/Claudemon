# Guia do frontend Dioxus

Normas curtas para a crate Dioxus em `src/` (web, servidor e Android WebView).

## Estrutura

- Rotas no enum `Route` em `src/main.rs` (`#[derive(Routable)]`). Páginas ficam em `src/pages/`, agrupadas por domínio; componentes reutilizáveis em `src/components/`. Editar `assets/app.source.css` e gerar o `assets/app.css` distribuído com a CLI do Tailwind 4.1.18; não há runtime Node.
- `AppLayout` em `src/components/layout.rs` envolve todas as rotas via `#[layout(...)]` e oferece skip link, header com símbolo e wordmark Ziken, navegação de cinco seções, footer e aviso de projeto de fã. Times ficam em Competitivo, sem busca global.
- Use `Link` para navegação interna e `use_navigator().push(...)` após mutações. Filtros e paginação vivem na query string e aparecem como campos `Option<String>`/`Option<u32>` no enum `Route`.

## Dados e formulários

- Carregue dados com `use_resource` chamando `api::get`/`api::post`/`api::put`/`api::delete` de `src/api.rs`; nunca chame HTTP diretamente nas páginas.
- Enquanto `None`, renderize `PageSkeleton`; em `Err`, `ErrorState` com `error.status`/`error.message` (use `error.is_not_found()`/`is_unauthorized()`).
- Formulários usam `FormField` (label + erro + dica), `StatusBanner` e `FormErrorSummary`. Erros de validação chegam em `ApiError.errors` com chaves como `email`, `password_confirmation`, `slots.0.species`.
- Mutações enviam JSON, desabilitam o botão durante o envio (`processing`), atualizam `AppState.flash`, chamam `api::refresh_session(state)` quando a sessão muda e navegam para `response.redirect`.
- Todo texto visível fica em pt-BR. Datas, moedas e rótulos de tipo usam `src/format.rs`.

## Acessibilidade e imagens

- Tenha um único `h1` por página; use `section`, `header`, `main`, `nav` e `footer` como landmarks.
- Não remova o `:focus-visible` global. Botões só com ícone precisam de `aria_label`.
- Imagens informativas têm `alt`; decorativas usam `alt: ""` e `aria_hidden: "true"`.
- Estados vazios usam `EmptyState` com título, descrição e ação opcional.
- Ícones da navegação usam sprites de itens em `assets/brand/`. Imagens do banco usam URLs remotas/relativas retornadas pela API; no Android, `src/api.rs` prefixa caminhos `/media/...` com a URL do portal.

## Plataformas

- **Web**: feature `web` (`dioxus/web`, `web-sys`). Token de sessão em `localStorage` (`claudemon.auth`).
- **Servidor**: feature `server` (`dioxus/server`, SQLx PostgreSQL, bcrypt, reqwest/feed-rs, etc.). O schema fica em `database/schema.sql` e os serviços em `src/services/`.
- **Android (WebView)**: feature `mobile` (`dioxus/mobile`, wry + WebView do sistema). `android/MainActivity.kt` estende `WryActivity`; `src/main.rs` chama `dioxus::launch` também no Android. Build: `dx bundle --platform android --renderer webview`. A feature `native` (`dioxus/native`, Blitz/Vello/WGPU) fica como opção experimental.

## Build e verificação

```sh
scripts/build-web.sh
DIOXUS_PUBLIC_PATH="$PWD/public" cargo run --features server
cargo fmt --check
cargo clippy --all-targets --features server -- -D warnings
cargo clippy --target wasm32-unknown-unknown --features web -- -D warnings
scripts/build-android.sh   # quando o pacote Android for afetado
```
