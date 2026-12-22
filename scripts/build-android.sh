#!/usr/bin/env bash
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root/frontend"

if ! command -v dx >/dev/null 2>&1; then
    echo "dx (Dioxus CLI) não encontrado no PATH. Instale com: cargo install dioxus-cli --version 0.7.10 --locked" >&2
    exit 1
fi

export ANDROID_HOME="${ANDROID_HOME:-${ANDROID_SDK_ROOT:-}}"
if [ -z "$ANDROID_HOME" ]; then
    echo "Defina ANDROID_HOME ou ANDROID_SDK_ROOT com o Android SDK." >&2
    exit 1
fi
export NDK_HOME="${NDK_HOME:-$(find "$ANDROID_HOME/ndk" -mindepth 1 -maxdepth 1 -type d | sort | tail -n 1)}"
export CLAUDEMON_PORTAL_URL="${CLAUDEMON_PORTAL_URL:-https://claudemon.vira.ia.br}"
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$root/frontend/target}"

dx bundle --platform android --release --package-types apk "$@"

apk="$(find "$CARGO_TARGET_DIR/dx" -type f -name '*.apk' -printf '%T@ %p\n' 2>/dev/null | sort -n | tail -n 1 | cut -d' ' -f2-)"
if [ -z "$apk" ]; then
    echo "APK não encontrado após o build Android." >&2
    exit 1
fi

mkdir -p "$root/dist"
cp "$apk" "$root/dist/claudemon.apk"
echo "APK copiado para dist/claudemon.apk (origem: $apk)"
