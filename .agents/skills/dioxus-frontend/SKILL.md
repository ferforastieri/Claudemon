---
name: dioxus-frontend
description: Builds and changes the single Dioxus 0.8 (alpha) fullstack/mobile crate for web and Android in Ziken TVCG. Use when editing files under src/ (components, pages, router, api client, rpc/server, services, db, config, CSS, assets, Dioxus.toml), database/schema.sql or scripts/build-web.sh / scripts/build-android.sh.
---

# Dioxus Fullstack + Mobile (web + Android)

The whole application lives in the root crate. One component tree and one API client are shared across:

- **web** (`--features web`, wasm32) running in the browser;
- **server** (`--features server`) as an Axum fullstack server with server functions;
- **Android WebView** (`--features mobile`, `dioxus/mobile` = wry + system WebView) with a `WryActivity` in `android/MainActivity.kt`;
- **native desktop (optional/experimental)** (`--features native`, `dioxus/native` = Blitz/Vello/WGPU/Winit), not used by the Android build.

Backend data lives in PostgreSQL with pgvector using the original schema (`database/schema.sql`). There is no Laravel backend, SQLite fallback, seed catalog or separate frontend directory.

## Layout

- `src/main.rs` — `Route` enum (`#[derive(Routable)]`), `AppState`, platform launch (normal `main` for web, server and Android WebView; optional native `android_main`), and CLI entry (`pokemon:sync`, `cards:sync`, `competitive:sync`, `news:sync`, `news:source:add`, `rag:index`, `user:admin`, `migrate`).
- `src/rpc.rs` — Dioxus server functions: `#[post("/api/rpc")] api_rpc(RpcRequest)` and `account_export`.
- `src/server.rs` — server-only dispatch, validation, token sessions (`sessions` table), bcrypt auth (`users.password`), teams, chat, admin moderation, account deletion/export.
- `src/db.rs` — `PgPool` (`DATABASE_URL`), `ensure_schema` applies `database/schema.sql` only when `public.users` is absent.
- `src/config.rs` — env config for Cloudflare Workers AI, Resend/mail defaults, APP_URL/APP_KEY, bcrypt rounds.
- `src/mail.rs` — verification/reset email (Resend when configured, else log).
- `src/error.rs` — `AppError` + validation JSON shape.
- `src/services/` — `pokedex`, `cards`, `competitive`, `news`, `teams`, `damage`, `search`, `ai_chat`, `embeddings`, `rag`, `tools`, `news_ingest`, `pokeapi`, `pokemon_sync`, `tcgdex`, `cards_sync`, `competitive_sync`, `http`.
- `src/api.rs` — client calls `api_rpc` through the fullstack bridge, caches auth token (memory + localStorage on web), resolves `/media/...` on native and formats errors.
- `src/types.rs` — shared serde DTOs (`camelCase` except legacy snake_case rows).
- `src/format.rs` — pt-BR labels, money/date/month formatting and type helpers.
- `src/components/` — shared UI; `src/pages/` — pages by domain.
- `assets/app.css` and `assets/brand/` — bundled CSS/assets via `asset!`.
- `database/schema.sql` — exact PostgreSQL schema with 37 tables, `vector(768)` HNSW index and `pg_trgm`.
- `android/MainActivity.kt` — `package dev.dioxus.main`; `class MainActivity : WryActivity()` with `typealias BuildConfig = dev.claudemon.app.BuildConfig`.
- `Dioxus.toml` — app/bundle config and `application.android_main_activity`.

## Patterns

- Add a page route in `src/main.rs`, a page in `src/pages/`, and any data/mutation as a server function path handled in `src/server.rs` (called through `api::get/post/put/delete`). Domain queries belong in `src/services/`.
- Never remove/rename existing database tables or columns: preserve the original PostgreSQL schema exactly, including `pgvector` (`documents`, `document_chunks`) and chat/news/team tables.
- Fetch data with `use_resource`; render `PageSkeleton` while pending and `ErrorState` on failure.
- Use `Link` for internal navigation and `use_navigator().push(...)` after mutations. Query filters are query props on `Route` enum.
- Mutations call `api::post/put/delete`; on success update `AppState.flash`, call `api::refresh_session(state)` when auth/profile changes, and navigate to `response.redirect`. Errors are `ApiError` with field `errors`.
- Forms use `FormField` and `StatusBanner`; disable buttons while processing; keep all copy in pt-BR and accessibility labels/skip link/visible focus.
- AI/RAG: keep tool schemas in `tools::definitions()`, execute in `tools::execute`, keep retrieved chunks marked as untrusted data and preserve citations (`source`, `url`, `retrievedAt`, `label`). Embeddings are 768-dimensional; search combines vector `<=>` and text search.
- Keep the Android build on WebView: `mobile = ["dioxus/mobile"]`, `dx bundle --platform android --renderer webview`, `android/MainActivity.kt` extends `WryActivity`, and `main` launches the client on Android. Leave `native` only as the optional experimental feature; do not switch Android back to `NativeActivity`/`android_main` without an explicit decision.
- Mobile home order: on screens up to 760 px the chat comes first, then the conversations strip, then highlights; desktop keeps the three columns. `assets/app.source.css` uses `grid-template-areas` for the desktop/tablet layout. Header and footer share the footer height and logo size (`--head` 72/68/54 px and logo 40/36/30 px).

## Commands

```sh
scripts/verify.sh           # fmt, clippy server/wasm, cargo test --features server, build web
scripts/build-web.sh        # dx build --platform web --release + copy assets to public/assets
scripts/build-android.sh    # dx bundle --platform android --renderer webview --release --package-types apk -> dist/ziken.apk
DIOXUS_PUBLIC_PATH="$PWD/public" cargo run --features server # local server (reads .env; IP/PORT default 127.0.0.1:8080)
cargo fmt --check
cargo clippy --all-targets --features server -- -D warnings
cargo clippy --target wasm32-unknown-unknown --features web -- -D warnings
cargo check --features native
```

Requires PostgreSQL with `pgvector` for server/tests, Dioxus CLI 0.8.0-alpha.4 (`dx`), wasm32 target, and Android Rust targets/SDK/NDK/JDK 21 for APK builds.
