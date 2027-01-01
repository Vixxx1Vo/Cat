#!/usr/bin/env python3
"""Generate or verify the compact CAT1 animation resources."""
from __future__ import annotations

import argparse
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
SEPARATOR = "\n---FRAME---\n"
GLYPHS = " ^@#~ow|"
HEADER = b"CAT1" + bytes((72, len(GLYPHS)))


def encode(source: Path) -> bytes:
    """Convert one 72-frame text asset into the CAT1 row-RLE byte stream."""
    text = source.read_text(encoding="utf-8").replace("\r\n", "\n")
    frames = text.rstrip("\n").split(SEPARATOR)
    if len(frames) != 72:
        raise ValueError(f"{source}: expected 72 frames, got {len(frames)}")

    output = bytearray(HEADER)
    for frame_index, frame in enumerate(frames):
        rows = frame.rstrip("\n").split("\n")
        if len(rows) > 255:
            raise ValueError(f"{source}: frame {frame_index} is too tall")
        output.append(len(rows))
        for row_index, row in enumerate(rows):
            row = row.rstrip(" ")
            if len(row) > 255:
                raise ValueError(f"{source}: frame {frame_index}, row {row_index} is too wide")
            output.append(len(row))
            cursor = 0
            while cursor < len(row):
                glyph = row[cursor]
                glyph_index = GLYPHS.find(glyph)
                if glyph_index < 0:
                    raise ValueError(
                        f"{source}: unsupported glyph {glyph!r} in frame {frame_index}, row {row_index}"
                    )
                run = 1
                while cursor + run < len(row) and row[cursor + run] == glyph and run < 255:
                    run += 1
                output.extend((run, glyph_index))
                cursor += run
    return bytes(output)


def main() -> int:
    """Regenerate CAT1 resources, or verify committed outputs with --check."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true", help="fail if generated resources are stale")
    args = parser.parse_args()

    pairs = (
        (ROOT / "RES/TEXT/3Df.txt", ROOT / "RES/TEXT/main.cat1"),
        (ROOT / "RES/TEXT/3Df2.txt", ROOT / "RES/TEXT/mini.cat1"),
    )
    failed = False
    for source, target in pairs:
        generated = encode(source)
        if args.check:
            if not target.exists() or target.read_bytes() != generated:
                print(f"STALE: {target.relative_to(ROOT)}")
                failed = True
            else:
                print(f"OK: {target.relative_to(ROOT)} ({len(generated)} bytes)")
        else:
            target.write_bytes(generated)
            print(f"WROTE: {target.relative_to(ROOT)} ({len(generated)} bytes)")
    return 1 if failed else 0


if __name__ == "__main__":
    raise SystemExit(main())
