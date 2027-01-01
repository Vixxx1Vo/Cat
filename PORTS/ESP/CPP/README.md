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
