#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."

rustup target add wasm32-unknown-unknown 2>/dev/null || true
command -v wasm-pack >/dev/null || cargo install wasm-pack --locked
(cd ui && npm install)
bash scripts/wasm-build.sh
echo "setup: OK — run ./dev to start"
