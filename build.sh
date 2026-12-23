#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"

cargo build --release --target wasm32-unknown-unknown --target-dir target
wasm-bindgen --target web --no-typescript --out-dir web/pkg target/wasm32-unknown-unknown/release/berluti.wasm
rm -f web/pkg/*.bin
cp assets/*.bin web/pkg/
