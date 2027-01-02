#!/bin/sh
# Puts the page together in web/dist: the engine as WebAssembly, the throne room, the use cases, and the page. Serve it with: python3 -m http.server -d web/dist
set -e
cd "$(dirname "$0")/.."
cargo build --release --target wasm32-unknown-unknown
mkdir -p web/dist
cp "${CARGO_TARGET_DIR:-target}"/wasm32-unknown-unknown/release/sevenhelms_engine.wasm web/dist/engine.wasm
cp rooms/throne.json web/index.html web/dist/
{ printf '['; comma=; for f in cases/*.json; do printf '%s' "$comma"; cat "$f"; comma=,; done; printf ']'; } > web/dist/cases.json
