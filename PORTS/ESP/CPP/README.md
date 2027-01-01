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

- `setup()` initializes M5Unified and LittleFS without formatting storage automatically.
- `findFrame()` scans the Flash-resident text resource to locate the requested frame; no 72-entry RAM offset table is kept.
- `drawFrame()` reads the frame directly from program memory and reuses a 64-byte row buffer.
- `loop()` processes serial commands and StickS3 buttons, then advances frames every 100 ms.
- The firmware writes `CRUSH.log` to LittleFS when mounted. A `CAT.RUN` marker lets the next boot record an unclean previous session. If LittleFS is unavailable, persistent logging is reported as unavailable.

## Memory status

The previous 2048-byte full-frame buffer and 72-entry offset/length arrays have been removed from the current source. Cat's explicit row scratch is 64 bytes. This is a design improvement, not proof that the complete firmware uses 24 KiB or less.

The 24 KiB profile is a selectable Cat-owned RAM ceiling; the 1024 KB profile is a larger ceiling, not a request to allocate 1 MiB. Both require measurement on the physical StickS3. M5Unified, Arduino, ESP-IDF/FreeRTOS, display-driver and filesystem allocations must be reported separately. The strict 1 KiB core profile is not claimed for this firmware.

`findFrame()` rescans Flash on each frame to save RAM; this trades CPU time for a smaller Cat-owned working set. Measure timing and stack high-water mark on-device before claiming the profile is verified.

## Controls

- Startup stage 1: `0 Main` / `1 Mini`.
- Startup stage 2: `0 1024 KB` / `1 24 KB` Cat RAM ceiling.
- `C`: change Main/Mini while in stage 1; go back to the preceding stage from stage 2 or READY.
- `Enter`: confirm current stage.
- `Q`: quit and clear the run marker.
- `R`: start only after both stages are confirmed.
- Serial accepts literal C, Enter, Q, R and 0/1. StickS3 Button A maps to Enter/start; Button B maps to C/back.

The footer is a solid inverse-color strip. The renderer clips rows to the display width; Mini is preferred for a 10×20 text area.
## Verification status

- Source and PlatformIO environment are present.
- The configured target is ESP32-S3 / Xtensa.
- Physical board validation, display fit, button behavior and measured RAM use must be recorded separately.
- No other ESP SoC is claimed as supported by this environment.
- This is not a Bruce-integrated build.

See [the ESP family inventory](../../README.md), [CAT1 format](../../../FORMAT.md), and [input model](../../../INPUT.md).


## Startup menu and memory profiles

The UI uses two sequential stages: 0 Main / 1 Mini, then 0 = 1024 KB / 1 = 24 KB Cat RAM ceiling. C changes the current choice or returns to the previous stage; Enter confirms; Q exits; R starts only after both stages are confirmed. The footer is a solid inverse-color strip. Serial accepts C, Enter, Q and R; StickS3 Button A maps to Enter/start and Button B maps to C/back. The 24 KiB profile is a ceiling, not an allocation request. Physical measurements are pending.
