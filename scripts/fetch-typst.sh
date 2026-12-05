#!/usr/bin/env bash
# Downloads the pinned typst CLI into src-tauri/resources/bin so Tauri bundles it into the app.
set -euo pipefail

TYPST_VERSION="v0.15.1"
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
OUT="$ROOT/src-tauri/resources/bin"
TMP="$(mktemp -d)"
BASE="https://github.com/typst/typst/releases/download/$TYPST_VERSION"

mkdir -p "$OUT"

# fetch <triple> <tar.xz|zip>: downloads and extracts, prints the extracted directory
fetch() {
  local triple=$1 ext=$2
  curl -fsSL "$BASE/typst-$triple.$ext" -o "$TMP/typst-$triple.$ext"
  case "$ext" in
    tar.xz) tar -xJf "$TMP/typst-$triple.$ext" -C "$TMP" ;;
    zip) unzip -q "$TMP/typst-$triple.$ext" -d "$TMP" ;;
  esac
  echo "$TMP/typst-$triple"
}

case "$(uname -s)" in
  Darwin)
    arm_dir=$(fetch aarch64-apple-darwin tar.xz)
    x86_dir=$(fetch x86_64-apple-darwin tar.xz)
    lipo -create "$arm_dir/typst" "$x86_dir/typst" -output "$OUT/typst"
    chmod +x "$OUT/typst"
    ;;
  Linux)
    dir=$(fetch x86_64-unknown-linux-musl tar.xz)
    cp "$dir/typst" "$OUT/typst"
    chmod +x "$OUT/typst"
    ;;
  MINGW*|MSYS*|CYGWIN*)
    dir=$(fetch x86_64-pc-windows-msvc zip)
    cp "$dir/typst.exe" "$OUT/typst.exe"
    ;;
  *)
    echo "Unsupported OS: $(uname -s)" >&2
    exit 1
    ;;
esac

rm -rf "$TMP"
"$OUT"/typst* --version
