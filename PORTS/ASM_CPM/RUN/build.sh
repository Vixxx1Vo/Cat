#!/bin/sh
set -eu
ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
command -v pasmo >/dev/null 2>&1 || {
  echo "Pasmo is required (Z80 assembler)." >&2
  exit 1
}
mkdir -p "$ROOT/build"
pasmo --bin "$ROOT/RES/WORK/cat.asm" "$ROOT/build/CAT.COM"
test -s "$ROOT/build/CAT.COM"
echo "Built: $ROOT/build/CAT.COM"
