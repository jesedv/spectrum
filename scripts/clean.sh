#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
rm -rf target ui/node_modules ui/.svelte-kit ui/build
echo "clean: OK"
