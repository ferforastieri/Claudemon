# Laravel for Rust Application

This is a full-stack Laravel for Rust application with an Inertia + React + TypeScript + Tailwind frontend.

## Workflow

- Every change starts with a GitHub Issue classified as `tipo: correção`, `tipo: melhoria` or `tipo: nova função`, plus the applicable `área:*` labels. Use the templates in `.github/ISSUE_TEMPLATE/` and create one issue at a time.
- Work on a branch from `main`: `<type>/<short-description>` (for example `feat/pokedex-filtros`). Never push to `main`.
- One PR delivers one complete feature, including API, frontend and tests, and closes its Issue. Use `.github/pull_request_template.md`.
- Before opening a PR, run the full gate locally: `npm run verify` (npm audit, Rust fmt/clippy/test, frontend types/lint/build and native test). The `pre-push` hook runs it automatically. Rust dependency audit (`cargo audit`) runs in CI; run it locally when changing `Cargo.lock` if `cargo-audit` is installed.
- The normative details are in `.claude/docs/workflow.md`, `.claude/docs/git-conventions.md` and `.claude/docs/quality-pipeline.md`.

## Project Layout

- `src/app.rs` — Application configuration (`Application::configure()`), migrations, auth, routing, and middleware.
- `src/routes/` — Route definitions (`web.rs`, `api.rs`, `channels.rs`).
- `src/http/handlers/` — Request handlers organized by resource.
- `src/http/middleware/` — Application middleware (including `HandleInertiaRequests`).
- `src/models/` — Database models and factories.
- `src/config/` — Application configuration structs.
- `src/console/` — Console commands.
- `src/events/` & `src/listeners/` — Application events and listeners.
- `database/migrations/` — SQL migrations.
- `resources/js/pages/` — Inertia React page components.
- `tests/` — Feature and direct component tests (`#[laravel::test]`).

## Commands

- Run the full local gate: `npm run verify`
- Run tests: `cargo test` (filter by name, e.g. `cargo test posts`)
- Audit Rust dependencies: `cargo audit` (when `cargo-audit` is installed)
- Run app commands: `laravel <command>` (e.g. `laravel route:list`, `laravel list`, `laravel migrate`), or `cargo run -- <command>` if the `laravel` CLI is not installed
- Lint Rust: `cargo clippy --all-targets`
- Format Rust: `cargo fmt`
- Typecheck frontend: `npm run types:check`
- Lint/format frontend: `npm run check` / `npm run check:fix`
- Build frontend assets: `npm run build` (or `npm run build:ssr` for SSR)
- Test the native shell configuration: `npm run native:test`
- CI: `.github/workflows/ci.yml` runs Rust, frontend and native jobs on GitHub-hosted runners. Every PR runs the full gate, so the check can block a broken merge; docs-only pushes to `main` do not trigger it.

## Conventions

- Check the installed framework docs first. Never guess Laravel for Rust APIs from Laravel PHP or other Rust frameworks—use the `writing-laravel-rust-apps` skill to locate and read the exact Markdown docs for the installed `laravel-rust` version.
- Check sibling files before adding new code and match the application's existing patterns. Be disciplined about creating new folders—organize cleanly by domain, keep a model's factory and policy in the same file as the model, and group small sets of events or listeners together rather than splitting every type into its own file.
- Keep handlers lean and resource-oriented, using standard CRUD actions (`index`, `show`, `create`, `store`, `edit`, `update`, `destroy`). When an operation doesn't fit those verbs, create a focused sub-resource handler module rather than adding custom verb functions to an existing resource.
- Write expressive, direct, idiomatic Rust. Favor clear domain names, short cohesive functions, and shallow structure over layers of indirection (no speculative repositories or abstract wrappers). Use comments sparingly—only for a non-obvious *why*, never to narrate what the code does.
- Keep tests straightforward and focused on app behavior. Write HTTP feature tests (`app.get`, `app.post`, etc.) with subsystem fakes (`queue::fake`, `mail::fake`, etc.), and test jobs, listeners, and scheduled logic directly in their own test files. Verify changes with real tests rather than throwaway scripts, and do not test framework behavior itself.

## Skills

Load the relevant skill under `.agents/skills/` when working on these areas:

- `writing-laravel-rust-apps` — Locating version-matched framework docs, application structure, resource handlers, action functions, and Rust style.
- `database-and-models` — Models, typed queries, relationships, forward-only migrations, schema builder, and factories.
- `validation-and-input` — Typed request bodies (`Valid<T>`), query structs (`Query<T>`), authorization hooks, and custom rules.
- `auth-and-authorization` — Session/request authentication, auth pages, `#[policy]` structs, and permission checks.
- `queues-and-workflows` — Queued jobs, durable workflows, events, listeners, and scheduled tasks.
- `testing-laravel-rust-apps` — Writing feature tests, database/factory/seeder setup, faking subsystems, and testing jobs and scheduled code directly.
- `inertia-frontend` — Building Inertia v3 + React + TypeScript pages, forms, shared props, and Vite Plus assets.
- `upgrading-laravel-rust` — Upgrading `laravel-rust` to the latest release and applying applicable changes from the bundled `docs/upgrade.md`.

## Claudemon Git conventions

- Commit only when requested. Never commit on main or master.
- Use task branches: `<type>/<TASK-KEY>-<description>` or `<type>/<description>`.
- Conventional Commits in English: imperative lowercase summary, maximum 72 characters, no final period.
- Stage only task files; no AI attribution footers.
- The public portal uses the standard React/Inertia frontend. `native/` contains only the Tauri shell; do not duplicate screens or embed the Laravel server in it.
