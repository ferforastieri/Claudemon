#!/usr/bin/env bash
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"

if ! command -v dx >/dev/null 2>&1; then
    echo "dx (Dioxus CLI) não encontrado no PATH. Instale com: baixe o dx em https://github.com/DioxusLabs/dioxus/releases/tag/v0.8.0-alpha.4" >&2
    exit 1
fi

export ANDROID_HOME="${ANDROID_HOME:-${ANDROID_SDK_ROOT:-}}"
if [ -z "$ANDROID_HOME" ]; then
    echo "Defina ANDROID_HOME ou ANDROID_SDK_ROOT com o Android SDK." >&2
    exit 1
fi
export NDK_HOME="${NDK_HOME:-${ANDROID_NDK_HOME:-$(find "$ANDROID_HOME/ndk" -mindepth 1 -maxdepth 1 -type d | sort | tail -n 1)}}"
if [ -n "${JAVA_HOME:-}" ]; then
    export PATH="$JAVA_HOME/bin:$PATH"
fi
export CLAUDEMON_PORTAL_URL="${CLAUDEMON_PORTAL_URL:-https://ziken.vira.ia.br}"
export CLAUDEMON_API_URL="${CLAUDEMON_API_URL:-$CLAUDEMON_PORTAL_URL}"
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$root/target}"
export ANDROID_TARGET="${ANDROID_TARGET:-aarch64-linux-android}"
# Trim and optimize the release native library shipped inside the APK.
export CARGO_PROFILE_RELEASE_LTO="${CARGO_PROFILE_RELEASE_LTO:-thin}"
export CARGO_PROFILE_RELEASE_CODEGEN_UNITS="${CARGO_PROFILE_RELEASE_CODEGEN_UNITS:-1}"
export CARGO_PROFILE_RELEASE_STRIP="${CARGO_PROFILE_RELEASE_STRIP:-symbols}"

bundle_args=(--platform android --renderer native --release --package-types apk --fullstack=false)
if [[ " $* " != *" --target "* ]]; then
    bundle_args+=(--target "$ANDROID_TARGET")
fi

# Regenerate the Gradle project from the current renderer's template so stale
# Kotlin files from an earlier renderer (for example WebView) cannot leak in.
find "$CARGO_TARGET_DIR/dx" -type d -path '*/release/android/app' -exec rm -rf {} + 2>/dev/null || true

dx bundle "${bundle_args[@]}" "$@"

manifest="$(find "$CARGO_TARGET_DIR/dx" -type f -path '*/release/android/app/app/src/main/AndroidManifest.xml' -printf '%T@ %p\n' 2>/dev/null | sort -n | tail -n 1 | cut -d' ' -f2-)"
if [ -n "$manifest" ]; then
    main_dir="$(dirname "$manifest")"
    res_dir="$main_dir/res"
    module_dir="$(dirname "$(dirname "$main_dir")")"
    project_dir="$(dirname "$module_dir")"
    rm -f "$res_dir"/mipmap-*/ic_launcher.webp
    rm -rf "$res_dir/mipmap-anydpi-v26"
    rm -f "$res_dir/drawable/ic_launcher_background.xml" "$res_dir/drawable-v24/ic_launcher_foreground.xml"
    cp -R "$root/android/res/." "$res_dir/"
    case "$ANDROID_TARGET" in
        aarch64-linux-android) abi=arm64-v8a; openssl_dir=android.arm64-v8a ;;
        armv7-linux-androideabi) abi=armeabi-v7a; openssl_dir=android.armeabi-v7a ;;
        x86_64-linux-android) abi=x86_64; openssl_dir=android.x86_64 ;;
        i686-linux-android) abi=x86; openssl_dir=android.x86 ;;
    esac
    jni_dir="$module_dir/src/main/jniLibs/$abi"
    mkdir -p "$jni_dir"
    for lib in libssl.so libcrypto.so; do
        source_lib="$(find "$HOME/.local/share/.dx/prebuilt" -path "*/ssl/libs/$openssl_dir/$lib" -print -quit 2>/dev/null || true)"
        if [ -n "$source_lib" ]; then
            cp -f "$source_lib" "$jni_dir/$lib"
        fi
    done
    (cd "$project_dir" && ./gradlew assembleDebug)
    apk="$module_dir/build/outputs/apk/debug/app-debug.apk"
else
    apk="$(find "$CARGO_TARGET_DIR/dx" -type f -name '*.apk' -printf '%T@ %p\n' 2>/dev/null | sort -n | tail -n 1 | cut -d' ' -f2-)"
fi
if [ -z "$apk" ] || [ ! -f "$apk" ]; then
    echo "APK não encontrado após o build Android." >&2
    exit 1
fi

mkdir -p "$root/dist"
cp "$apk" "$root/dist/ziken.apk"
echo "APK copiado para dist/ziken.apk (origem: $apk)"
