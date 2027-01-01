#!/usr/bin/env python3
"""Verify that each native port carries byte-identical standalone animation files."""
from pathlib import Path
import sys

ROOT = Path(__file__).resolve().parents[1]
CANONICAL = ROOT / "RES" / "TEXT"
PORTS = (
    "C",
    "C_Linux",
    "C_Windows",
    "Rust_UEFI",
    "CPP",
    "CPP_Linux",
    "CPP_Windows",
    "ASM",
    "ASM_Linux",
    "BASIC",
    "BASIC_Linux",
    "BASIC_Windows",
    "ESP/CPP",
    "ESP/JS",
)
ASSETS = ("3Df.txt", "3Df2.txt")

def main() -> int:
    errors = []
    for port in PORTS:
        for name in ASSETS:
            source = CANONICAL / name
            copy = ROOT / "PORTS" / port / "RES" / "TEXT" / name
            if not copy.is_file():
                errors.append(f"MISSING: {copy.relative_to(ROOT)}")
            elif copy.read_bytes() != source.read_bytes():
                errors.append(f"OUT OF SYNC: {copy.relative_to(ROOT)}")
    if errors:
        print("\n".join(errors), file=sys.stderr)
        return 1
    print("All standalone port animation resources match RES/TEXT byte-for-byte.")
    return 0

if __name__ == "__main__":
    raise SystemExit(main())
