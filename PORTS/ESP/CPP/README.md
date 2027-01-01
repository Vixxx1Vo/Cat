# Cat — C++ ESP port 🐈

Embedded C++ edition of Cat for Espressif boards. The first target is **M5Stack StickS3 (ESP32-S3)**, using the M5Unified display/button abstraction.

## Layout

- `RES/TEXT/` — original 72-frame main and mini animations.
- `RES/WORK/` — PlatformIO project source and configuration.
- `RUN/` — build/upload helpers.

## Build and flash

Install PlatformIO Core, connect the board, then run:

```sh
cd RES/WORK
pio run -e sticks3
pio run -e sticks3 -t upload
pio device monitor -b 115200
```

Button A switches between main and mini animation. Button B stops playback. Animation data is compiled into flash (PROGMEM); no network or filesystem is required.

## Status

The first implementation targets StickS3 only. Other ESP families in the parent ESP inventory are not claimed as supported until a matching board profile and build/runtime test exist. Display orientation, font fit, and physical button mapping must be validated on the actual StickS3.


## Toolchain and RAM accounting

Install PlatformIO Core from https://platformio.org/install/ and the ESP32 platform/board package required by the selected environment. ESP32-S3 uses Xtensa; do not assume the RISC-V ESP32-C/H/P families use the same compiler target. Follow the exact board profile's ESP-IDF/Arduino compatibility.

The embedded Cat path must keep mutable Cat-owned RAM at or below 1024 bytes: animation data belongs in Flash, render incrementally, and use fixed buffers. M5Unified, Arduino/ESP-IDF, FreeRTOS and display-driver memory is reported separately. Current 1 KiB status: UNMEASURED until linker-map and stack measurements are recorded. See ../../MEMORY.md.
