#!/usr/bin/env sh
set -eu
ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
cd "$ROOT"
mkdir -p build
nasm -f elf64 RES/WORK/x86_64-linux/cat.asm -o build/cat.o
ld build/cat.o -o build/cat
