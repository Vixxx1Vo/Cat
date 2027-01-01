#!/bin/sh
set -eu
ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
cd "$ROOT"
sh RUN/build.sh
if command -v x64sc >/dev/null 2>&1; then
  exec x64sc -autostart build/cat-c64.prg
elif command -v x64 >/dev/null 2>&1; then
  exec x64 -autostart build/cat-c64.prg
else
  echo "VICE x64/x64sc is required to run the PRG in an emulator." >&2
  exit 127
fi
