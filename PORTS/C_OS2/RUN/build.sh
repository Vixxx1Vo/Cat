#!/bin/sh
set -eu
ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
command -v wcl >/dev/null 2>&1 || {
  echo "Open Watcom wcl is required; initialize the Watcom environment first." >&2
  exit 1
}
mkdir -p "$ROOT/build"
cd "$ROOT"
wcl -bt=os2 -fe=build/CAT.EXE RES/WORK/cat.c
echo "Build command completed. Verify the resulting executable on OS/2."
