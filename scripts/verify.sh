#!/usr/bin/env bash
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"

source "${HOME}/.cargo/env" 2>/dev/null || true

if ! command -v dx >/dev/null 2>&1; then
    echo "dx (Dioxus CLI) não encontrado no PATH. Instale com: baixe o dx em https://github.com/DioxusLabs/dioxus/releases/tag/v0.8.0-alpha.4" >&2
    exit 1
fi

cargo fmt --check
cargo clippy --all-targets --features server -- -D warnings
cargo clippy --target wasm32-unknown-unknown --features web -- -D warnings
cargo test --features server
scripts/build-web.sh

if [ "${RUN_NATIVE_CHECK:-0}" = "1" ]; then
    cargo check --features native
fi

if [ "${RUN_ANDROID_CHECK:-0}" = "1" ]; then
    scripts/build-android.sh
fi
