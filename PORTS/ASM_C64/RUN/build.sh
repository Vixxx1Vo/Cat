#!/bin/sh
set -eu
ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
cd "$ROOT"
command -v ca65 >/dev/null 2>&1 || { echo "Install cc65 (ca65/ld65) first." >&2; exit 1; }
command -v ld65 >/dev/null 2>&1 || { echo "Install cc65 (ca65/ld65) first." >&2; exit 1; }
mkdir -p build
ca65 -o build/cat.o RES/WORK/cat.s
ld65 -C RES/WORK/c64.cfg -o build/cat.bin build/cat.o
printf '\001\010' > build/cat-c64.prg
cat build/cat.bin >> build/cat-c64.prg
test -s build/cat-c64.prg
printf 'Built: %s\n' "$ROOT/build/cat-c64.prg"
