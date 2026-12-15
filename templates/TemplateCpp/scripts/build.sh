#!/usr/bin/env bash
# Compila main.cpp para compilado/executavel.
set -euo pipefail
cd "$(dirname "$0")/.."

hold_fail() {
  echo
  echo "Não compilou."
  if [ -t 0 ] && [ -z "${FOCUSIDE_HOLD:-}" ]; then
    echo "Pressione uma tecla para fechar."
    read -n 1 || true
  fi
  exit 1
}

if ! command -v g++ >/dev/null; then
  ./scripts/instalar.sh
fi

mkdir -p compilado
if ! g++ -Wall -Wextra -std=c++17 main.cpp -o compilado/executavel; then
  hold_fail
fi
echo "Pronto: compilado/executavel"
