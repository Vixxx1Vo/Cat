# CAT1 packed animation format

CAT1 is Cat's compact, streaming-friendly animation resource format. It stores frame data in ROM, Flash or read-only storage. A decoder should expand only the current row or other bounded output unit; it must not decompress the complete animation into RAM.

## Binary layout

All integer fields are unsigned 8-bit values, so the format is byte-order independent.

- Bytes 0–3: ASCII magic and version: `CAT1`.
- Byte 4: frame count (current assets: 72).
- Byte 5: glyph count (current assets: 8).
- Each frame: one byte row count (height), followed by each row:
  - one byte visible width;
  - repeated two-byte run records until run lengths sum to the row width: run length, then glyph index.

Glyph palette:

| Index | Byte | Character |
|---:|---:|:---|
| 0 | 0x20 | space |
| 1 | 0x5E | `^` |
| 2 | 0x40 | `@` |
| 3 | 0x23 | `#` |
| 4 | 0x7E | `~` |
| 5 | 0x6F | `o` |
| 6 | 0x77 | `w` |
| 7 | 0x7C | `|` |

Trailing spaces are omitted; leading spaces are retained. Empty rows have width zero and no run records. A frame is self-delimiting because its height is followed by that many width-delimited rows.

## Decoder contract

A conforming constrained decoder must:
- decode one row at a time into caller-owned storage;
- reject short output buffers, zero-length runs, unknown glyph indices, truncated input and runs exceeding declared width;
- avoid heap allocation, recursion, global mutable state and full-animation decompression;
- render each decoded row immediately and reuse the same row buffer.

The supplied assets have a maximum visible row width of 43 bytes. A 64-byte row buffer is a convenient reference size, not a mandatory allocation.

## Current resources and source of truth

- `RES/TEXT/main.cat1` — packed main animation, 72 frames.
- `RES/TEXT/mini.cat1` — packed mini animation, 72 frames.
- `RES/TEXT/3Df.txt` and `RES/TEXT/3Df2.txt` — editable text source assets.

The Rust `PackedAnimation` decoder in `RES/WORK/Core.rs` reads CAT1 resources without allocation. The current Rust desktop frontend still uses the original text `Animation` path; the existence of the packed decoder does not mean every frontend has migrated to CAT1.

The current ESP32-S3 C++ prototype also embeds text resources in `frame_data.hpp` and copies complete frames into a 2048-byte buffer. It does **not** currently use CAT1 and does **not** meet the 1 KiB Cat-owned RAM ceiling.

## Generator and validation

Run from the repository root:

```sh
python3 tools/generate_cat1.py
python3 tools/generate_cat1.py --check
```

The first command regenerates both packed assets from the editable text files. The second compares generated output with committed assets and exits nonzero if either asset is stale. CI runs the check before Rust unit tests.

The generator is build/developer tooling; it is not a runtime dependency of Cat.
