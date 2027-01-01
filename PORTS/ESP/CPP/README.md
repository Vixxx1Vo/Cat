# Cat — C++ ESP32-S3 firmware

This is the embedded C++ firmware port. Its first configured board profile is the M5Stack StickS3 (ESP32-S3, Xtensa LX7). It is a standalone Arduino/PlatformIO application; it does not require Bruce Firmware and does not modify the Rust desktop application.

## Source layout

- `RES/WORK/platformio.ini` — PlatformIO environment, board, framework, build flags and libraries.
- `RES/WORK/src/main.cpp` — firmware lifecycle, streamed frame lookup, bounded row rendering, timing, startup configuration and button handling.
- `RES/WORK/src/frame_data.hpp` — animation strings embedded in program memory.
- `RES/TEXT/3Df.txt`, `3Df2.txt` — editable source animation files.
- `RUN/build.sh`, `RUN/flash.sh` — convenience wrappers for build and upload.

## Toolchain and build

Install PlatformIO Core from https://platformio.org/install/ and a USB serial driver if the host OS requires one. PlatformIO downloads the Espressif32 platform, Arduino framework and declared libraries from the project configuration.

From the repository root:

```sh
cd PORTS/ESP/CPP/RES/WORK
pio run -e sticks3
pio run -e sticks3 -t upload
pio device monitor -b 115200
```

The configured environment is `sticks3`, uses `espressif32@6.12.0`, Arduino, and the `esp32-s3-devkitc-1` PlatformIO board definition. The source includes M5Unified. The board definition and M5Unified configuration must be checked against the exact StickS3 hardware revision before flashing.

## Runtime behavior

- `setup()` initializes M5Unified, rotates the display, configures text rendering and indexes the main animation.
- `findFrame()` scans the Flash-resident text resource to locate one requested frame without retaining a 72-entry RAM index.
- `drawFrame()` reads the selected frame directly from program memory and reuses a 64-byte row buffer.
- `loop()` polls M5Unified buttons and serial commands; Button A confirms/starts, Button B maps to C/back, and frames advance every 100 ms.
- Animation resources are compiled into program memory; no runtime network or filesystem access is used.

## Memory status — important

**1 KiB Cat-owned RAM status: NOT COMPLIANT / UNMEASURED.** The current implementation is a functional prototype, not the constrained-memory implementation.

The source currently declares:
- `frameOffsets[72]` and `frameLengths[72]` as arrays of `size_t` (typically 576 bytes combined on a 32-bit ESP32-S3);
- a static `buffer[2048]` in `drawFrame()`;
- additional counters, flags and framework/display state.

The two arrays plus the 2048-byte render buffer alone exceed the 1024-byte Cat-owned RAM ceiling. M5Unified, Arduino, ESP-IDF/FreeRTOS and display-driver allocations are additional external runtime costs and must be reported separately.

Do not describe this firmware as 1 KiB compliant. A future constrained implementation should use CAT1 resources, stream/decode one row at a time, remove the per-frame offset tables where possible, and publish a linker-map plus stack-usage ledger. See [the shared memory contract](../../../MEMORY.md).

## Controls

- Button A: switch between main and mini animation.
- Button B: stop playback.
- The actual board button mapping must be checked on the physical StickS3.

## Verification status

- Source and PlatformIO environment are present.
- The configured target is ESP32-S3 / Xtensa.
- Physical board validation, display fit, button behavior and measured RAM use must be recorded separately.
- No other ESP SoC is claimed as supported by this environment.
- This is not a Bruce-integrated build.

See [the ESP family inventory](../../README.md), [CAT1 format](../../../FORMAT.md), and [input model](../../../INPUT.md).


## Startup menu and memory profiles

The UI uses two sequential stages: 0 Main / 1 Mini, then 0 = 1024 KB / 1 = 24 KB Cat RAM ceiling. C changes the current choice or returns to the previous stage; Enter confirms; Q exits; R starts only after both stages are confirmed. The footer is a solid inverse-color strip. Serial accepts C, Enter, Q and R; StickS3 Button A maps to Enter/start and Button B maps to C/back. The 24 KiB profile is a ceiling, not an allocation request. Physical measurements are pending.
