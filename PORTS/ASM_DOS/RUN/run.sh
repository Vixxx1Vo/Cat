#!/bin/sh
set -eu
ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
[ -s "$ROOT/build/CAT.COM" ] || sh "$ROOT/RUN/build.sh"
DOSBOX=$(command -v dosbox || command -v dosbox-x || true)
[ -n "$DOSBOX" ] || {
  echo "DOSBox or DOSBox-X is required to run this port." >&2
  exit 1
}
exec "$DOSBOX" -c "mount c $ROOT/build" -c "c:" -c "CAT.COM"
