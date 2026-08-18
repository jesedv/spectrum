#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."

echo "== cargo test =="
cargo test --workspace

echo "== cargo clippy =="
cargo clippy --workspace --all-targets -- -D warnings

echo "== svelte-check =="
(cd ui && npm run check)

echo "== ui build =="
(cd ui && npm run build)

echo "check: OK"
