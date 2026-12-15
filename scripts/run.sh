#!/usr/bin/env bash
# Compila, se precisar, e abre o FocusIDE.
set -euo pipefail
cd "$(dirname "$0")/.."
cargo build --release
exec ./target/release/focuside "$@"
