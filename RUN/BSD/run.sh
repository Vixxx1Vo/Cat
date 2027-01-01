#!/bin/sh
set -eu

SCRIPT_DIR=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
PROJECT_DIR="$SCRIPT_DIR/../../RES/WORK"
cd "$PROJECT_DIR"

if ! command -v cargo >/dev/null 2>&1 || ! command -v rustc >/dev/null 2>&1; then
  echo "Rust/Cargo is not installed. Install it using your BSD package manager or https://rustup.rs/" >&2
  exit 1
fi

if [ "${1-}" = "--list-targets" ]; then
  rustc --print target-list | grep -E '(freebsd|netbsd|openbsd|dragonfly|bsd)' | sort
  echo
  echo "Compiler-known triples only; availability of std, linker and runtime varies by BSD."
  exit 0
fi

HOST_TARGET=$(rustc -vV | sed -n 's/^host: //p')
TARGET="$HOST_TARGET"
BUILD_ONLY=0
APP_ARGS=""

while [ "$#" -gt 0 ]; do
  case "$1" in
    --target)
      [ "$#" -ge 2 ] || { echo "Missing value after --target" >&2; exit 2; }
      TARGET=$2
      shift 2
      ;;
    --build-only)
      BUILD_ONLY=1
      shift
      ;;
    --help|-h)
      echo "Usage: run.sh [--list-targets] [--target TRIPLE] [--build-only] [-- APP_ARGS...]"
      exit 0
      ;;
    --)
      shift
      APP_ARGS="$*"
      break
      ;;
    *)
      APP_ARGS="$*"
      break
      ;;
  esac
done

if [ "$TARGET" != "$HOST_TARGET" ]; then
  if ! command -v rustup >/dev/null 2>&1; then
    echo "Cross-compilation requires rustup to install target components." >&2
    exit 2
  fi
  if ! rustup target list --installed | grep -Fxq "$TARGET"; then
    echo "Rust target '$TARGET' is not installed." >&2
    echo "Install it with: rustup target add $TARGET" >&2
    exit 2
  fi
fi

if [ "$TARGET" = "$HOST_TARGET" ] && [ "$BUILD_ONLY" -eq 0 ]; then
  # Intentional word splitting preserves arguments after --.
  # shellcheck disable=SC2086
  cargo run --release --target "$TARGET" -- $APP_ARGS
else
  cargo build --release --target "$TARGET"
  if [ "$TARGET" != "$HOST_TARGET" ]; then
    echo "Cross-build complete. The launcher will not execute a foreign-architecture binary."
  fi
fi
