#!/usr/bin/env bash
set -euo pipefail
command -v node >/dev/null || { echo "Instale Node.js para executar este projeto."; exit 1; }
echo "Node.js disponível: $(node --version)"
