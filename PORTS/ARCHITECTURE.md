# Architecture and data flow

## Project layers

Cat is split into reusable animation data/decoding and platform-specific frontends. A frontend owns the display, clock and input backend; it should not duplicate animation semantics.

```text
Editable animation text
  RES/TEXT/3Df.txt + 3Df2.txt
          |
          +--> Rust text Animation (current desktop frontend)
          |
          +--> tools/generate_cat1.py --> main.cat1 / mini.cat1
                                      |
                                      +--> Rust PackedAnimation decoder
                                      +--> future embedded/legacy decoders

Frontends:
  PORTS/C/src/main.c               C99 terminal reference
  PORTS/CPP/src/main.cpp           C++17 terminal reference
  PORTS/ASM/x86_64-linux/cat.asm   NASM Linux x86-64 smoke port
  PORTS/BASIC/qb64/cat.bas         QB64-PE reference
  RES/WORK/Script.rs                 Rust + std + crossterm terminal
  PORTS/ESP/CPP/.../main.cpp         Arduino + M5Unified display/buttons
  PORTS/ESP/JS/.../cat.js            Browser DOM + keyboard
```

## Rust desktop application

- `RES/WORK/Cargo.toml` defines package `cat`, library path `Core.rs`, executable path `Script.rs`, and the optional `terminal` feature.
- The default feature enables `crossterm` for terminal input/output. Disabling default features leaves the `no_std` library build.
- `Core.rs` contains the text animation view/iterator and the packed CAT1 view/decoder.
- `Script.rs` implements the interactive terminal application, menu, terminal-mode guard, frame timing and quit handling.

The terminal executable currently selects the text `Animation` resources. CAT1 is generated and tested, and its decoder is exposed by the core, but the terminal frontend has not yet been migrated to CAT1.

## CAT1 resource pipeline

1. Edit the canonical text assets in `RES/TEXT/`.
2. Run `python3 tools/generate_cat1.py` from the repository root.
3. Commit the generated `.cat1` resources with the source text.
4. Run `python3 tools/generate_cat1.py --check` to detect stale generated assets.
5. CI runs the generator check and Rust core unit tests.

CAT1 is byte-order independent and uses a glyph palette plus row-level run-length encoding. See [FORMAT.md](FORMAT.md). The Rust decoder reads a frame view and decodes one row into caller-provided memory; it does not allocate or expand the full animation.

## Port boundaries

Each port adapts the logical animation to its host:
- **Input:** convert keys/buttons/encoders into actions from [INPUT.md](INPUT.md).
- **Output:** render to terminal, LCD, framebuffer, serial console or browser DOM.
- **Timing:** schedule frame changes at the desired rate (currently 10 FPS).
- **Resources:** load immutable text or CAT1 assets from the appropriate storage class.

The Rust terminal application, ESP32-S3 prototype and browser edition are separate frontends. A port must document its actual resource format and backend rather than implying all ports share one implementation.

## Memory model

The 1024-byte limit applies only to mutable memory owned or reserved by Cat, not the entire host process or firmware. It includes Cat globals, stack, buffers, input state and heap. Host OS, language runtime, framework, terminal, display driver and external framebuffer memory must be reported separately. See [MEMORY.md](MEMORY.md).

The Rust core is designed for allocation-free use, but this design intent is not itself a measured 1 KiB proof. The ESP32-S3 source is being changed to Flash-streamed frame lookup and a bounded row buffer; its 24 KiB profile is not yet measured. It is not claimed to fit the strict 1 KiB core profile. No port is currently marked 1KIB-VERIFIED.

## CI and support claims

- `.github/workflows/ci.yml` checks the Rust desktop application across a maintained target matrix, checks the no_std core on a separate target matrix, verifies generated CAT1 resources, and runs core tests on the native Linux job.
- `.github/workflows/experimental-targets.yml` is a scheduled/manual best-effort probe for additional targets. It uses nightly Rust and `continue-on-error`; it is not a release gate.
- CI compile checks do not prove a linked executable, working terminal, correct peripheral configuration or physical hardware runtime.

See [README.md](../README.md) for user installation and [PORTS/README.md](README.md) for the port catalog.
