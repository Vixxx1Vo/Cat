#!/usr/bin/env sh
set -eu
cd "$(dirname "$0")/../RES/WORK"
pio run -e sticks3 -t upload
pio run -e sticks3 -t uploadfs
