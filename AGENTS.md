# Laravel for Rust + Dioxus Application

This is a full-stack Laravel for Rust application with a single Dioxus (Rust) frontend shared by web, Android and desktop.

## Workflow

- Every change starts with a GitHub Issue classified as `tipo: correção`, `tipo: melhoria` or `tipo: nova função`, plus the applicable `área:*` labels. Use the templates in `.github/ISSUE_TEMPLATE/` and create one issue at a time.
- Work on a branch from `main`: `<type>/<short-description>` (for example `feat/pokedex-filtros`). Never push to `main`.
- One PR delivers one complete feature, including API, Dioxus frontend and tests, and closes its Issue. Use `.github/pull_request_template.md`.
- Before opening a PR, run the full gate locally: `scripts/verify.sh` (Rust fmt/clippy/test, Dioxus fmt/clippy/web build). Rust dependency audit (`cargo audit`) runs in CI; run it locally when changing `Cargo.lock` if `cargo-audit` is installed. The `pre-push` hook runs `scripts/verify.sh` automatically after `git config core.hooksPath .githooks`.
- The Android APK pipeline is `.github/workflows/android.yml` and can be reproduced locally with `scripts/build-android.sh` (requires Android SDK/NDK and DX CLI). Run it whenever `frontend/` or Android packaging changes.
- The normative details are in `.claude/docs/workflow.md`, `.claude/docs/git-conventions.md` and `.claude/docs/quality-pipeline.md`.

## Project Layout

- `src/app.rs` — Application configuration (`Application::configure()`), migrations, auth, routing, and middleware.
- `src/routes/` — Page routes (`web.rs`, serving the Dioxus shell) and JSON API routes (`api.rs`).
- `src/http/handlers/` — Resource handlers returning JSON (`/api/*`) and page shell handlers (`pages.rs`).
- `src/http/middleware/` — Application middleware (security headers and canonical origin).
- `src/models/` — Database models and factories.
- `src/config/` — Application configuration structs.
- `src/console/` — Console commands.
- `src/events/` & `src/listeners/` — Application events and listeners.
- `database/migrations/` — SQL migrations.
- `frontend/src/` — Single Dioxus frontend: `main.rs` (router/state), `api.rs` (web + native HTTP), `types.rs`, `format.rs`, `components/`, `pages/`.
- `frontend/assets/` — CSS and app icon bundled into web and Android builds.
- `resources/views/app.html` — HTML shell with SEO head, CSRF meta and Dioxus web entrypoint.
- `tests/` — Feature and component tests (`#[laravel::test]`).

## Commands

- Run the full local gate: `scripts/verify.sh`
- Run backend tests: `cargo test` (filter by name, e.g. `cargo test pokedex`)
- Audit Rust dependencies: `cargo audit` (when `cargo-audit` is installed)
- Run app commands: `laravel <command>` (e.g. `laravel route:list`, `laravel list`), or `cargo run -- <command>` if `laravel` is not installed
- Build web assets for Laravel: `scripts/build-web.sh` (needs `dx` 0.7.10 and wasm32 target)
- Serve Dioxus web in dev: `cd frontend && dx serve --web` (API defaults to same origin; for Laravel backend run `cargo run` and build assets)
- Lint Rust: `cargo clippy --all-targets`
- Format Rust: `cargo fmt`
- Check Dioxus frontend: `cargo fmt --manifest-path frontend/Cargo.toml --check` and `cargo clippy --manifest-path frontend/Cargo.toml --target wasm32-unknown-unknown --features web -- -D warnings`
- Build Android APK: `scripts/build-android.sh` (or `cd frontend && dx bundle --platform android --release --package-types apk`)
- CI: `.github/workflows/ci.yml` (backend + Dioxus web on the self-hosted runner) and `.github/workflows/android.yml` (APK artifact).

## Conventions

- Check the installed framework docs first. Never guess Laravel for Rust APIs from Laravel PHP or other Rust frameworks—use the `writing-laravel-rust-apps` skill to locate and read the exact Markdown docs for the installed `laravel-rust` version.
- Check sibling files before adding new code and match the application's existing patterns. Be disciplined about creating new folders—organize cleanly by domain, keep a model's factory and policy in the same file as the model, and group small sets of events or listeners together rather than splitting every type into its own file.
- Keep handlers lean and resource-oriented, using standard CRUD actions (`index`, `show`, `create`, `store`, `edit`, `update`, `destroy`). Page routes only render the Dioxus shell; data and mutations live under `/api/*` in JSON (camelCase DTOs) and throw validation errors in the framework JSON shape.
- The frontend is one Dioxus codebase for web and mobile. Use `frontend/src/api.rs` for HTTP so it works in the browser (gloo-net + cookies) and natively (reqwest + cookie store). Keep pages in `frontend/src/pages/`, shared UI in `frontend/src/components/`, and styles in `frontend/assets/app.css`.
- Write expressive, direct, idiomatic Rust. Favor clear domain names, short cohesive functions, and shallow structure over layers of indirection (no speculative repositories or abstract wrappers). Use comments sparingly—only for a non-obvious *why*, never to narrate what the code does.
- Keep tests straightforward and focused on app behavior. Write HTTP feature tests (`app.get`, `app.post`, etc.) with subsystem fakes (`queue::fake`, `mail::fake`, etc.), and test jobs, listeners, and scheduled logic directly in their own test files. Verify changes with real tests rather than throwaway scripts, and do not test framework behavior itself.

## Skills

Load the relevant skill under `.agents/skills/` when working on these areas:

- `writing-laravel-rust-apps` — Locating version-matched framework docs, application structure, resource handlers, action functions, and Rust style.
- `dioxus-frontend` — Dioxus components, router, resources/forms, web + Android builds, assets and CSS.
- `database-and-models` — Models, typed queries, relationships, forward-only migrations, schema builder, and factories.
- `validation-and-input` — Typed request bodies (`Valid<T>`), query structs (`Query<T>`), authorization hooks, and custom rules.
- `auth-and-authorization` — Session/request authentication, auth pages, `#[policy]` structs, and permission checks.
- `queues-and-workflows` — Queued jobs, durable workflows, events, listeners, and scheduled tasks.
- `testing-laravel-rust-apps` — Writing feature tests, database/factory/seeder setup, faking subsystems, and testing jobs and scheduled code directly.

## Claudemon Git conventions

- Commit only when requested. Never commit on main or master.
- Use task branches: `<type>/<TASK-KEY>-<description>` or `<type>/<description>`.
- Conventional Commits in English: imperative lowercase summary, maximum 72 characters, no final period.
- Stage only task files; no AI attribution footers.
- The public portal uses the Dioxus frontend for both web and mobile. There is no Tauri shell, React/Inertia layer or duplicate screen implementation.
