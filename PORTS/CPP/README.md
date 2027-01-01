# Cat — C++17 port

**Status:** source present; native build verification pending. The ESP32-S3 firmware is maintained separately in [ESP/CPP](../ESP/CPP/README.md).

## Layout

- `RES/TEXT/3Df.txt` — full Main animation (standalone copy).
- `RES/TEXT/3Df2.txt` — full Mini animation (standalone copy).
- `RES/WORK/src/main.cpp` — C++17 player; no animation frames are embedded in source.
- `RES/WORK/CMakeLists.txt` — build definition.
- `RUN/build.sh`, `RUN/run.sh` — build and launch wrappers.
- `RES/LOGS/latest.log` — reserved per-port diagnostic log location; crash-log wiring will be completed after the log files are added.

## Build and run

From this directory:

```sh
sh RUN/build.sh
sh RUN/run.sh
```

Requires CMake and a C++17 compiler (GCC, Clang or MSVC). The menu selects Main or Mini. Q/Esc exits playback. Output is clipped to the detected terminal dimensions.

## Target boundary

This is a desktop terminal reference, not proof of support for every platform with a C++ compiler. ESP32-S3 has its own Arduino/M5Unified implementation and LittleFS assets. Legacy and embedded targets need separate toolchains, OS/board adapters and memory measurements.

The generic player streams the selected external text file frame-by-frame. See [the common architecture](../ARCHITECTURE.md) and [memory rules](../MEMORY.md).
