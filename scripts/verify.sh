#!/usr/bin/env bash
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"

source "${HOME}/.cargo/env" 2>/dev/null || true

cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test

cargo fmt --manifest-path frontend/Cargo.toml --check
cargo clippy --manifest-path frontend/Cargo.toml --target wasm32-unknown-unknown --features web -- -D warnings
scripts/build-web.sh

if [ "${RUN_ANDROID_CHECK:-0}" = "1" ]; then
    scripts/build-android.sh
fi
