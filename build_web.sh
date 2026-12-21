#!/bin/sh
# Compile la version web (WebAssembly) dans docs/, pour GitHub Pages.
# Usage : sh build_web.sh
set -e
cd "$(dirname "$0")"
rustup target add wasm32-unknown-unknown
cargo build --lib --release --target wasm32-unknown-unknown
cp target/wasm32-unknown-unknown/release/chip_8.wasm docs/chip_8.wasm
cp roms/dinorun.ch8 docs/dinorun.ch8
echo
echo "OK : docs/ est prêt."
echo "Tester : python3 -m http.server -d docs 8000  puis http://localhost:8000"
