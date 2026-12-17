#!/bin/sh
# Contrôles : types TypeScript et clippy (avertissements = erreurs).
set -e
cd "$(dirname "$0")/.."
npx tsc --noEmit
(cd src-tauri && cargo clippy --all-targets -- -D warnings)
