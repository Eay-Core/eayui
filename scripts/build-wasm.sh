#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
OUT_DIR="${ROOT_DIR}/landing/pkg"
TARGET_DIR="${CARGO_TARGET_DIR:-/tmp/eayui-target}"
export CARGO_TARGET_DIR="${TARGET_DIR}"

if ! command -v wasm-bindgen >/dev/null 2>&1; then
  echo "error: wasm-bindgen CLI not found. Install with: cargo install wasm-bindgen-cli" >&2
  exit 1
fi

echo "==> Building eayui-docs for wasm32-unknown-unknown (release)..."
cargo build -p eayui-docs --lib --target wasm32-unknown-unknown --release --manifest-path "${ROOT_DIR}/Cargo.toml"

mkdir -p "${OUT_DIR}"
rm -rf "${OUT_DIR}/snippets"
echo "==> Generating JS bindings into ${OUT_DIR}..."
wasm-bindgen \
  --target web \
  --no-typescript \
  --remove-name-section \
  --remove-producers-section \
  --out-dir "${OUT_DIR}" \
  --out-name eayui_docs \
  "${TARGET_DIR}/wasm32-unknown-unknown/release/eayui_docs.wasm"

# The page shows how much of this has arrived; the server only tells the compressed size.
wc -c < "${OUT_DIR}/eayui_docs_bg.wasm" | tr -d ' ' > "${OUT_DIR}/eayui_docs_bg.size"

# The app loads this after its start (see `on_start` of eayui-docs).
mkdir -p "${ROOT_DIR}/landing/fonts"
cp "${ROOT_DIR}/crates/eayui-emoji-font/src/NotoColorEmoji.ttf" "${ROOT_DIR}/landing/fonts/"

echo "==> Done! Serve landing/ over HTTP (e.g. node server.mjs)."
