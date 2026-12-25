# Guia do frontend Dioxus

Normas curtas para a crate Dioxus em `src/` (web, servidor e Android nativo).

## Estrutura

- Rotas no enum `Route` em `src/main.rs` (`#[derive(Routable)]`). Páginas ficam em `src/pages/`, agrupadas por domínio; componentes reutilizáveis em `src/components/`. Editar `assets/app.source.css` e gerar o `assets/app.css` distribuído com a CLI do Tailwind 4.1.18; não há runtime Node.
- `AppLayout` em `src/components/layout.rs` envolve todas as rotas via `#[layout(...)]` e oferece skip link, header com símbolo e wordmark Ziken, navegação de seis seções (com `/avaliacao`), footer e, no celular, um sheet de navegação que desce de baixo do header (`#os-sheet`) sem duplicá-lo. Times ficam em Competitivo, sem busca global.
- `MobileNavToggle` só renderiza o botão de menu depois do mount: com a hidratação SSR do Dioxus 0.8 alpha, listeners presos a nós hidratados do header não disparam; o botão criado no cliente funciona no web e no Android nativo. Não troque por um botão com `onclick` direto no primeiro render.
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
- Ícones da navegação usam sprites de itens em `assets/brand/`. Imagens do banco usam URLs remotas/relativas retornadas pela API; em nativo, `src/api.rs` prefixa caminhos `/media/...` com a URL do portal.

## Plataformas

- **Web**: feature `web` (`dioxus/web`, `web-sys`). Token de sessão em `localStorage` (`claudemon.auth`).
- **Servidor**: feature `server` (`dioxus/server`, SQLx PostgreSQL, bcrypt, reqwest/feed-rs, etc.). O schema fica em `database/schema.sql` e os serviços em `src/services/`.
- **Ziken Grade**: `/avaliacao` exige login e tem envio único de imagens, sem abas de carta/jogo e sem campos digitáveis; o primeiro envio chama `/api/grading/identify`, que classifica carta ou print de summary. Carta exige frente, verso e 4 lados e mostra os dados reconhecidos no catálogo interno somente para leitura; videogame aceita de 1 a 4 prints de summary. O histórico fica em "Meus laudos". `/certificado/:code` é público, não listado e com `noindex`. O slab 3D gira por arraste/botões sem animação infinita. No Android nativo, o campo de arquivo do Blitz não funciona: o botão de foto chama `MainActivity.openImagePicker` via JNI, o Kotlin devolve a imagem comprimida em base64 por callback nativo e o hook `use_photo_result` drena o resultado em eventos de janela, sem polling, roteando pelo slot que iniciou a escolha.
- **Teclado mobile**: `Input`, `Select`, `Textarea` e `FocusInput` (inputs crus de busca/times) guardam o `MountedData` no foco e chamam `scroll_to_with_options` centralizando o campo; `src/keyboard.rs` re-centraliza no resize da janela nativa. No Android, `MainActivity.onCreate` usa `SOFT_INPUT_ADJUST_RESIZE`. No web, `scripts/build-web.sh` injeta `interactive-widget=resizes-content` e `viewport-fit=cover` no meta viewport, o hook JS reage ao `visualViewport` e o CSS mobile usa `scroll-padding-bottom: 38vh` e `font-size: 16px` nos campos para evitar zoom no iOS.
- **Android nativo**: feature `native` (`dioxus/native`). `android/MainActivity.kt` estende `android.app.NativeActivity`; `src/main.rs` exporta `android_main`, chama `blitz_shell::set_android_app` e `dioxus::launch`. Build: `dx bundle --platform android --renderer native`, com LTO thin, `codegen-units=1` e strip no `scripts/build-android.sh`. Evite animação CSS infinita e thread de polling contínuo no nativo: o Blitz/Vello redesenha a janela inteira a cada quadro enquanto há animação e o aparelho esquenta; a safe area é remedida por eventos da janela (`use_window_event`), não por loop.

## Build e verificação

```sh
scripts/build-web.sh
DIOXUS_PUBLIC_PATH="$PWD/public" cargo run --features server
cargo fmt --check
cargo clippy --all-targets --features server -- -D warnings
cargo clippy --target wasm32-unknown-unknown --features web -- -D warnings
scripts/build-android.sh   # quando o pacote Android/nativo for afetado
```
