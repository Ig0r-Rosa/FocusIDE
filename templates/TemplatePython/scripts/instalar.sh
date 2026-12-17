#!/usr/bin/env bash
set -euo pipefail
command -v python3 >/dev/null || { echo "Instale python3 para executar este projeto."; exit 1; }
echo "Python 3 disponível: $(python3 --version)"
