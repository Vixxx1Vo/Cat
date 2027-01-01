# Cat — C++ ESP32-S3 firmware

This is the embedded C++ firmware port. Its configured board profile is M5Stack StickS3 (ESP32-S3, Xtensa LX7). It is a standalone Arduino/PlatformIO application and does not require Bruce Firmware.

## Source layout

- `RES/TEXT/3Df.txt` — full Main animation text resource.
- `RES/TEXT/3Df2.txt` — full Mini animation text resource.
- `RES/WORK/platformio.ini` — PlatformIO environment and LittleFS asset directory.
- `RES/WORK/src/main.cpp` — firmware lifecycle, file-backed frame reader, bounded row rendering, menu and button handling.
- `RUN/build.sh` — compile firmware.
- `RUN/uploadfs.sh` — upload the two text files into LittleFS.
- `RUN/flash.sh` — upload firmware and LittleFS assets.

Animation text is **not embedded in the C++ source**. PlatformIO takes the files from `RES/TEXT` and places them at `/3Df.txt` and `/3Df2.txt` in LittleFS. The firmware reads one frame at a time and uses a 64-byte row buffer.

## Build and flash

Install PlatformIO Core: https://platformio.org/install/

From this directory:

```sh
sh RUN/build.sh
sh RUN/uploadfs.sh
# Or do both uploads in sequence:
sh RUN/flash.sh
```

The PlatformIO environment is `sticks3`, uses `espressif32@6.12.0`, Arduino, the `esp32-s3-devkitc-1` board definition and M5Unified. Verify the exact StickS3 hardware revision before flashing.

## Runtime behavior

- LittleFS is mounted without automatic formatting.
- Startup checks `/CAT.RUN` to detect an unclean previous exit.
- `/CRUSH.log` is written when LittleFS is available.
- Main/Mini is selected first, then the Cat-owned RAM ceiling (1024 KB or 24 KB).
- C returns to the preceding selection; Enter confirms; Q exits; R starts after confirmation.
- StickS3 Button A confirms/starts; Button B goes back.
- Frame data is streamed from LittleFS; no animation text arrays or full-frame RAM buffer are compiled into the firmware.

## Memory status

The explicit Cat-owned row scratch is 64 bytes, but this is **not** a measurement of total firmware RAM. Arduino, M5Unified, ESP-IDF/FreeRTOS, filesystem, display driver, stack and framework allocations must be reported separately. The 24 KiB profile is a target ceiling, not yet physically measured on StickS3. The strict 1 KiB core profile is not claimed.

## Verification

Source and PlatformIO configuration are present. CI compilation is not physical validation. Record actual StickS3 display fit, buttons, filesystem read behavior, peak heap/stack and reset diagnostics before marking this port hardware-tested.
