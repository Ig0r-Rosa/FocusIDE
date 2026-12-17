#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
node --check main.js
echo "JavaScript: sintaxe válida."
