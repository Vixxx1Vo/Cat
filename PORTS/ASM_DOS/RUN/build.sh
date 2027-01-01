#!/bin/sh
set -eu
ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
command -v nasm >/dev/null 2>&1 || {
  echo "NASM is required (https://www.nasm.us/)." >&2
  exit 1
}
mkdir -p "$ROOT/build"
nasm -f bin "$ROOT/RES/WORK/cat.asm" -o "$ROOT/build/CAT.COM"
echo "Built: $ROOT/build/CAT.COM"
