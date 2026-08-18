#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"

echo "== wasm-pack build (web) =="
wasm-pack build ../crates/spectrum-wasm --target web \
  --out-dir ../ui/src/lib/wasm/pkg --release

echo "== wasm size =="
ls -lh ../ui/src/lib/wasm/pkg/*.wasm | awk '{print $5, $9}'
