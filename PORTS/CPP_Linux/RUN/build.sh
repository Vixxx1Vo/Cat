#!/bin/sh
set -eu
ROOT=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
cd "$ROOT"
cmake -S RES/WORK -B build -DCMAKE_BUILD_TYPE=Release
cmake --build build --parallel
