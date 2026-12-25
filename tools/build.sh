#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
target=${CARGO_TARGET_DIR:-target}
cargo build --quiet --release --target wasm32-unknown-unknown
wasm-bindgen --target web --no-typescript --out-dir web/pkg "$target/wasm32-unknown-unknown/release/waterslide.wasm"
if [ "${1:-}" != fast ]; then
  wasm-opt -O3 --enable-bulk-memory --enable-nontrapping-float-to-int --enable-sign-ext --enable-mutable-globals \
    --enable-reference-types --enable-multivalue -o web/pkg/waterslide_bg.wasm web/pkg/waterslide_bg.wasm
fi
wc -c < web/pkg/waterslide_bg.wasm | awk '{printf "wasm %.0f KB\n", $1 / 1024}'
