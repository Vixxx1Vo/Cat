# CAT1 packed animation format

CAT1 is a compact, streaming-friendly resource format. Resources live in ROM/Flash or read-only storage; a decoder must never expand the complete animation into RAM.

## Binary layout

All integers are unsigned 8-bit values; the format is byte-order independent.

- Bytes 0–3: ASCII magic and version: CAT1.
- Byte 4: frame count (currently 72).
- Byte 5: glyph count (currently 8).
- Each frame: one byte row count (height), followed by each row:
  - one byte visible width;
  - repeated two-byte runs until run lengths sum to width: nonzero run length, then glyph index.

Glyph palette: 0=space (0x20), 1=^ (0x5E), 2=@ (0x40), 3=# (0x23), 4=~ (0x7E), 5=o (0x6F), 6=w (0x77), 7=| (0x7C).

Trailing spaces are omitted; leading spaces are retained. Empty rows have width zero and no run records. Frames are self-delimiting through height and row widths.

## Decoder contract

- Decode one row at a time into caller-owned storage.
- Reject short output buffers, zero-length runs, unknown glyph indices, truncated input, and runs exceeding declared width.
- No heap allocation, recursion, global mutable state, or full-animation decompression.
- Render each decoded row immediately and reuse the same row buffer.
- Supplied assets have a maximum visible row width of 43 bytes; 64 bytes is a convenient reference buffer, not a required allocation.

## Resources and regeneration

- RES/TEXT/main.cat1: main cat, 72 frames.
- RES/TEXT/mini.cat1: mini cat, 72 frames.
- Original text files remain the human-editable source assets. Regenerate CAT1 resources whenever they change and verify round-trip equivalence in CI.

## Generator

Run `python3 tools/generate_cat1.py` from the repository root to regenerate both binary assets. Run `python3 tools/generate_cat1.py --check` to verify that committed assets match the editable text sources. CI runs this check before the Rust unit tests.
