#!/usr/bin/env bash
# Compila e copia o binário para compilado/executavel.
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

if ! command -v cargo >/dev/null; then
  ./scripts/instalar.sh
fi

mkdir -p compilado
if ! cargo build --release; then
  hold_fail
fi
cp -f target/release/executavel compilado/executavel
echo "Pronto: compilado/executavel"
