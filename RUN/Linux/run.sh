#!/bin/sh
set -eu
SCRIPT_DIR=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
cd "$SCRIPT_DIR/../../RES/WORK"
command -v cargo >/dev/null 2>&1 || { echo "Install Rust: https://rustup.rs/"; exit 1; }
cargo run --release
