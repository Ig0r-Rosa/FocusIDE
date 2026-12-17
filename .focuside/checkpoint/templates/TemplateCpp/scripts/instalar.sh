#!/usr/bin/env bash
# Instala o que falta e atualiza se já houver versão nova.
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
self="$here/$(basename "$0")"
if [ "$(id -u)" -ne 0 ]; then
  exec sudo bash "$self" "$@"
fi
cd "$here"

mapfile -t pkgs < <(grep -vE '^[[:space:]]*(#|$)' requirements.txt)
if [ "${#pkgs[@]}" -eq 0 ]; then
  echo "requirements.txt vazio."
  exit 0
fi

pacman -Sy --noconfirm
pacman -S --noconfirm "${pkgs[@]}"
echo "Requisitos em dia: ${pkgs[*]}"
