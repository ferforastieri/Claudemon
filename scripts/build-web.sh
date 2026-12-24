#!/usr/bin/env bash
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"
target_dir="${CARGO_TARGET_DIR:-$root/target}"

if ! command -v dx >/dev/null 2>&1; then
    echo "dx (Dioxus CLI) não encontrado no PATH. Instale com: baixe o dx em https://github.com/DioxusLabs/dioxus/releases/tag/v0.8.0-alpha.4" >&2
    exit 1
fi

find "$target_dir/dx" -type d -path '*/release/web/public' -exec rm -rf {} + 2>/dev/null || true
rm -rf "$root/public/assets" "$root/public/index.html"

dx build --platform web --release "$@"

public_dir="$(find "$target_dir/dx" -type f -path '*/release/web/public/index.html' -printf '%h\n' 2>/dev/null | sort | tail -n 1)"

if [ -z "$public_dir" ]; then
    echo "Saída web do Dioxus não encontrada em $target_dir/dx" >&2
    exit 1
fi

# Mobile keyboards: keep focused inputs visible above the keyboard. The
# generated index has a bare viewport meta; add viewport-fit and tell Chrome
# Android to resize the layout viewport when the IME opens.
if grep -q '<meta name="viewport"' "$public_dir/index.html" \
    && ! grep -q 'interactive-widget=resizes-content' "$public_dir/index.html"; then
    sed -i 's#<meta name="viewport" content="\([^"]*\)"#<meta name="viewport" content="\1, viewport-fit=cover, interactive-widget=resizes-content"#' "$public_dir/index.html"
fi

rm -rf "$root/public/assets"
mkdir -p "$root/public/assets"
cp -R "$public_dir/assets/." "$root/public/assets/"
cp "$public_dir/index.html" "$root/public/index.html"

echo "Assets web copiados para public/assets a partir de $public_dir"
