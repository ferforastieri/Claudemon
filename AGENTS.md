# Dioxus Fullstack + Native Application

This is a Dioxus 0.8 (alpha) fullstack application: one Rust codebase provides the Axum server (`server` feature), the web client (`web` feature, WebAssembly) and the native Android client (`native` feature, Blitz/Vello/WGPU/Winit). The backend uses PostgreSQL with pgvector and the original schema; there is no Laravel backend, SQLite fallback, WebView shell, Tauri, React/Inertia layer or duplicate screen implementation.

## Workflow

- Every change starts with a GitHub Issue classified as `tipo: correção`, `tipo: melhoria` or `tipo: nova função`, plus the applicable `área:*` labels. Use the templates in `.github/ISSUE_TEMPLATE/` and create one issue at a time.
- Work on a branch from `main`: `<type>/<short-description>` (for example `feat/pokedex-filtros`). Never push to `main`.
- One PR delivers one complete feature, including RPC/server changes, Dioxus UI and tests, and closes its Issue. Use `.github/pull_request_template.md`.
- Before opening a PR, run the full gate locally: `scripts/verify.sh` (fmt, clippy server, clippy wasm, tests with `--features server`, web build). Rust dependency audit (`cargo audit`) runs in CI; run it locally when changing `Cargo.lock` if `cargo-audit` is installed. The optional `pre-push` hook runs `scripts/verify.sh` after `git config core.hooksPath .githooks`.
- The Android APK pipeline is `.github/workflows/android.yml` and can be reproduced locally with `scripts/build-android.sh` (requires Android SDK/NDK, JDK 21, Android Rust targets and DX CLI 0.8.0-alpha.4). Run it whenever `src/`, `android/`, `Cargo.toml` or Android packaging changes.
- Production deploy runs through Gitea Actions (`.gitea/workflows/deploy.yml`) on the Gitea runner labeled `claudemon`; it runs `scripts/build-web.sh --locked` to build the web assets and the fullstack `server` binary (with the `dx` asset manifest), installs that binary, and runs `/opt/claudemon/scripts/deploy-server.sh`. Keep `deploy/systemd/*` and `deploy/Caddyfile` consistent with the Dioxus server/worker/backup units.
- The normative details are in `.claude/docs/workflow.md`, `.claude/docs/git-conventions.md` and `.claude/docs/quality-pipeline.md`.

## Project Layout

- `src/main.rs` — Application entrypoint, route enum, shared `AppState`, CLI dispatch and client/server/native launch.
- `src/rpc.rs` — Dioxus server functions (`POST /api/rpc` and `GET /api/account/export`).
- `src/server.rs` — Server-only RPC dispatch, validation, auth/session, teams, chat, admin moderation, account export and CLI commands.
- `src/db.rs` — PostgreSQL pool (`DATABASE_URL`), schema bootstrap (`database/schema.sql`) only when `public.users` is absent, plus additive `IF NOT EXISTS` for `grading_reports`.
- `src/config.rs` — Environment config (AI/Cloudflare, APP_URL/APP_KEY, bcrypt rounds, HTTP client).
- `src/mail.rs` — Verification/reset e-mails (Resend if configured, otherwise log transport).
- `src/error.rs` — `AppError` and JSON validation error shape.
- `src/services/` — Domain services: `pokedex`, `cards`, `competitive`, `news`, `teams`, `damage`, `search`, `ai_chat`, `embeddings`, `rag`, `grading`, `tools`, `news_ingest`, `pokeapi`, `pokemon_sync`, `tcgdex`, `cards_sync`, `competitive_sync`, `http`.
- `src/api.rs` — Client RPC bridge for web and native, auth token storage (localStorage on web), media URL resolution and error shaping.
- `src/types.rs` — Shared DTOs serialized as camelCase JSON.
- `src/format.rs` — Locale/date/money/type formatting helpers.
- `src/pages/` — Dioxus pages by domain (`home`, `grading`, `pokedex`, `cards`, `search`, `news`, `competitive`, `teams`, `auth`, `profile`, `admin`, `legal`, `error`).
- `src/components/` — Shared layout, chat, tiles, icons, sprites and UI primitives.
- `database/schema.sql` — Exact PostgreSQL schema (the original 37 tables plus the additive `grading_reports` table, sequences, indexes, constraints, pgvector HNSW, pg_trgm).
- `assets/` — CSS and brand assets bundled by Dioxus.
- `android/MainActivity.kt` — `NativeActivity` subclass used by the pure native Android renderer, including the JNI image-picker bridge for Ziken Grade.
- `evals/assistant_cases.json` — Assistant evaluation dataset.
- `scripts/verify.sh` — Local quality gate.
- `scripts/build-web.sh` — `dx build --platform web --release` and asset copy into `public/assets`.
- `scripts/build-android.sh` — `dx bundle --platform android --renderer native --release --package-types apk` → `dist/ziken.apk`.
- `scripts/backup-postgres.sh` / `restore-postgres.sh` — PostgreSQL backup/restore helpers.
- `Dioxus.toml` / `build.rs` — Dioxus app/bundle config and native API URL injection.

## Commands

- Run the full local gate: `scripts/verify.sh` (needs `DATABASE_URL` for PostgreSQL tests)
- Run backend tests: `cargo test --features server`
- Audit Rust dependencies: `cargo audit` (when `cargo-audit` is installed)
- Apply schema to an empty database: `cargo run --features server -- migrate`
- Run the server locally: `scripts/build-web.sh && DIOXUS_PUBLIC_PATH="$PWD/public" cargo run --features server` (uses `IP`/`PORT`, defaults `127.0.0.1:8080`; reads `.env`)
- Sync commands: `pokemon:sync`, `cards:sync [all|tcg|pocket]`, `competitive:sync <month> <format> <rating>`, `news:sync [slug]`, `news:source:add <name> <feed> [--site-url <url>]`, `rag:index`, `user:admin <email>`
- Build web assets: `scripts/build-web.sh` (needs `dx` 0.8.0-alpha.4 and `wasm32-unknown-unknown`)
- Check native desktop client: `cargo check --features native` (needs system OpenSSL development files)
- Format Rust: `cargo fmt`
- Lint server: `cargo clippy --all-targets --features server -- -D warnings`
- Lint wasm client: `cargo clippy --target wasm32-unknown-unknown --features web -- -D warnings`
- Build Android APK: `scripts/build-android.sh`
- CI: `.github/workflows/ci.yml` (GitHub-hosted `ubuntu-latest`, PostgreSQL pgvector + Rust + Dioxus web), `.github/workflows/android.yml` (native APK artifact) and Gitea deploy `.gitea/workflows/deploy.yml`.
- Production deploy script: `scripts/deploy-server.sh` (config units/env, Postgres extensions, backup timer and Cloudflare tunnel).

## Conventions

- Check sibling files before adding new code and match the application's existing patterns. Keep domain modules cohesive and group small related types rather than splitting every type into its own file.
- Keep the API in `src/server.rs` resource-oriented under `/api/*` logical paths, dispatched through `src/rpc.rs`. Mutations return JSON in camelCase and validation errors in `{ "message": "...", "errors": { "field": ["..."] } }` shape with status 422.
- Keep the original 37 PostgreSQL tables/columns/indexes intact, including `pgvector`. `grading_reports` is the only additive table (saved Ziken Grade reports/certificates); `ensure_schema` creates it with `IF NOT EXISTS` on existing databases and never drops or destructively alters tables in a running installation.
- Open web/chat/tools/RAG/embeddings/sync services live under `src/services/`. Do not reintroduce SQLite or embedded seed catalogs.
- The frontend is one Dioxus codebase for web and native. Use `src/api.rs` for all server calls so both targets stay in sync; pages use `use_resource` and `api::get`/`post`/`put`/`delete`. Keep pages in `src/pages/`, shared UI in `src/components/`, styles in `assets/app.css`.
- Keep the mobile renderer native: `dioxus/native` with `--renderer native`, `android/MainActivity.kt` extending `android.app.NativeActivity`, and `src/main.rs`'s `android_main` forwarding the `AndroidApp` to `blitz_shell::set_android_app`. Do not reintroduce `dioxus/mobile`, `dioxus/desktop`, `wry` or WebView activity glue.
- Write expressive, direct, idiomatic Rust. Favor clear domain names, short cohesive functions, and shallow structure. Use comments sparingly—only for a non-obvious *why*.
- Keep tests straightforward and focused on app behavior. Verify changes with real tests rather than throwaway scripts.

## Skills

Load the relevant skill under `.agents/skills/` when working on this area:

- `dioxus-frontend` — Dioxus fullstack/native components, router, resources/forms, PostgreSQL-backed API, AI/RAG services, web + Android native builds, assets and CSS.
