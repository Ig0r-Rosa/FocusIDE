#!/usr/bin/env bash
# Abre o terminal do sistema na pasta do projeto.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"
cd "$root"

open_term() {
  case "$1" in
    gnome-terminal) exec gnome-terminal --working-directory="$root" ;;
    konsole) exec konsole --workdir "$root" ;;
    xterm) exec xterm -e "cd '$root'; exec ${SHELL:-bash}" ;;
    *) exec "$1" --working-directory "$root" ;;
  esac
}

if [ -n "${TERMINAL:-}" ] && command -v "$TERMINAL" >/dev/null; then
  open_term "$TERMINAL"
fi

for term in kitty alacritty ghostty foot gnome-terminal konsole xterm; do
  if command -v "$term" >/dev/null; then
    open_term "$term"
  fi
done

echo "Nenhum terminal encontrado." >&2
exit 1
