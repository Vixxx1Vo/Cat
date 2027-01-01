# Cat — C99 port

**Status:** source present; native build verification pending.

## Layout

- `RES/TEXT/3Df.txt` — full Main animation (standalone copy of the canonical resource).
- `RES/TEXT/3Df2.txt` — full Mini animation (standalone copy).
- `RES/WORK/src/main.c` — C99 player; animation data is not embedded in source.
- `RES/WORK/CMakeLists.txt` — build definition.
- `RUN/build.sh`, `RUN/run.sh` — build and launch wrappers.
- `RES/LOGS/latest.log` — reserved per-port diagnostic log location; crash-log wiring will be completed after the log files are added.

## Build and run

From this directory:

```sh
sh RUN/build.sh
sh RUN/run.sh
```

Requires CMake and a C99 compiler (GCC, Clang or MSVC). The menu selects Main or Mini. Q/Esc exits playback. Output is clipped to the detected terminal dimensions.

## Target boundary

The current source is a general desktop C99 reference, not yet a verified port for AVR, 6502, Z80, 8051, DOS or any other legacy target. Each cross-target requires its own compiler, startup/runtime, terminal or display backend and memory report.

The player streams the selected text file one frame at a time. It does not allocate or embed the complete animation in the executable. See [the common architecture](../ARCHITECTURE.md), [memory rules](../MEMORY.md) and [input model](../INPUT.md).
