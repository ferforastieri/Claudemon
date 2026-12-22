---
name: dioxus-frontend
description: Builds and changes the single Dioxus (Rust) frontend for web and Android in Claudemon. Use when editing files under frontend/ (components, pages, router, API client, CSS, assets, Dioxus.toml) or scripts/build-web.sh / scripts/build-android.sh.
---

# Dioxus Frontend (web + Android)

The frontend lives in `frontend/` and shares one component tree across web (wasm32) and native mobile (Android) builds. The Laravel for Rust backend exposes a JSON API under `/api/*`; page routes only serve the HTML shell in `resources/views/app.html`.

## Layout

- `frontend/src/main.rs` — `Route` enum (`#[derive(Routable)]`), `AppState` context (session user, auth flag, flash), app bootstrap.
- `frontend/src/api.rs` — HTTP abstraction: `gloo-net` + browser cookies on `web`; `reqwest` + cookie store and `CLAUDEMON_API_URL` on native. CSRF token is cached from `/api/session` and sent as `X-CSRF-TOKEN`.
- `frontend/src/types.rs` — serde DTOs matching the JSON API (`camelCase` except model rows such as `User`, `NewsSource`, `AdminNewsArticle` which stay snake_case).
- `frontend/src/format.rs` — pt-BR labels, money/date/month formatting and type helpers.
- `frontend/src/components/` — shared UI: layout/header/footer, chat, tiles, charts, team slots and form primitives.
- `frontend/src/pages/` — page components grouped by domain (`home`, `pokedex`, `cards`, `search`, `news`, `competitive`, `teams`, `auth`, `profile`, `admin`, `legal`, `error`).
- `frontend/assets/app.css` — plain CSS with design tokens, responsive rules and component classes. No Tailwind build step.
- `frontend/index.html` and `resources/views/app.html` — custom HTML shells for standalone DX builds and Laravel page routes.

## Patterns

- Add a route in `frontend/src/main.rs` (`#[derive(Routable)]`) and a matching page route in `src/routes/web.rs` (via `src/http/handlers/pages.rs`) plus the JSON endpoint in `src/routes/api.rs`. Public pages belong outside the auth group; account/admin pages belong in the protected group and use `.with_head(Head::new().hidden_from_robots())`.
- Fetch data with `use_resource(use_reactive!(|(deps,)| async move { ... }))`; render `PageSkeleton` while pending and `ErrorState` on failure. Match on the cloned `resource.read()` snapshot.
- Use `Link` for internal navigation and `use_navigator().push(route_string)` after mutations. Query filters are query props on the `Route` enum (`Option<String>` / `Option<u32>`) so URLs stay shareable.
- Mutations send JSON to `/api/*`; on success update `AppState.flash`, call `api::refresh_session(state)` when auth/profile changes, and navigate to `response.redirect`. On errors render field messages from `failure.errors` (keys are snake_case / dotted paths like `slots.0.species`).
- Forms use `FormField` and `StatusBanner`; disable buttons while processing; keep all copy in pt-BR and preserve accessibility labels, skip link and visible focus.
- Use `type_label`/`type_class`, `format_money`, `format_date`, `format_month` helpers instead of duplicating formatting.
- Native builds resolve the backend URL at compile time from `CLAUDEMON_PORTAL_URL` (or `CLAUDEMON_API_URL`), defaulting to `http://10.0.2.2:8000` (Android emulator host).

## Commands

```sh
scripts/build-web.sh        # dx build --web --release + copy assets to public/assets
scripts/build-android.sh    # dx bundle --platform android --release --package-types apk -> dist/claudemon.apk
cargo fmt --manifest-path frontend/Cargo.toml --check
cargo clippy --manifest-path frontend/Cargo.toml --target wasm32-unknown-unknown --features web -- -D warnings
cd frontend && dx serve --web   # preview the Dioxus web app during UI work
```

Requires Dioxus CLI 0.7.10 (`dx`), Rust wasm32 target for web and Android Rust targets/SDK/NDK for APK builds.
