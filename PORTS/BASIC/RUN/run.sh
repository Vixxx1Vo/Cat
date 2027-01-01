#!/usr/bin/env sh
set -eu
ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
cd "$ROOT"
if command -v qb64pe >/dev/null 2>&1; then
  exec qb64pe -x RES/WORK/qb64/cat.bas
elif command -v qb64 >/dev/null 2>&1; then
  exec qb64 -x RES/WORK/qb64/cat.bas
else
  echo "QB64-PE not found. Install: https://qb64phoenix.com/" >&2
  exit 127
fi
