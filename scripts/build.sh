#!/usr/bin/env bash
# Compila o FocusIDE.
set -euo pipefail
cd "$(dirname "$0")/.."
cargo build --release
echo "Pronto: target/release/focuside"
