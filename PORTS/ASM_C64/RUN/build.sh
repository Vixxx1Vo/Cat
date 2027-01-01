#!/bin/sh
set -eu
ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
cd "$ROOT"
command -v cl65 >/dev/null 2>&1 || { echo "Install cc65 (ca65/cl65) first." >&2; exit 1; }
mkdir -p build
cl65 -t c64 -O -o build/cat-c64.prg RES/WORK/cat.s
printf 'Built: %s\n' "$ROOT/build/cat-c64.prg"
