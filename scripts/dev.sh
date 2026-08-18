#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."

if [ ! -d ui/src/lib/wasm/pkg ]; then
  echo "wasm pkg missing; building…"
  bash scripts/wasm-build.sh
fi

cd ui
exec npm run dev
