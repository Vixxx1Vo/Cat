#!/bin/sh
set -eu
ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
cd "$ROOT/RES/WORK"
TARGET=x86_64-unknown-uefi
if ! rustup target list --installed | grep -Fxq "$TARGET"; then
  rustup target add "$TARGET"
fi
cargo build --release --target "$TARGET"
printf 'Built: %s\n' "$ROOT/RES/WORK/target/$TARGET/release/cat_uefi.efi"
