#!/bin/sh
# Tests du MVP : cœur Rust puis interface React.
set -e
cd "$(dirname "$0")/.."
(cd src-tauri && cargo test)
npm test
