#!/bin/sh
set -eu
if ! command -v cargo >/dev/null 2>&1; then
  echo "Rust/Cargo is not installed."
  echo "Install Rust: https://rustup.rs/"
  exit 1
fi
cargo run --release
