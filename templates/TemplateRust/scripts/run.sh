#!/usr/bin/env bash
# Abre o programa compilado. Compila antes se ainda não existir.
set -euo pipefail
cd "$(dirname "$0")/.."

if [ ! -x compilado/executavel ]; then
  ./scripts/build.sh
fi

exec ./compilado/executavel
