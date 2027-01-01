# Espressif ESP-family targets

This document inventories Espressif MCU families and tracks the implementation status of the embedded Cat ports. It does not imply that every listed chip is already supported.

## Scope and implementation split

- The main `Cat` application remains the Rust desktop/terminal edition.
- Embedded ESP support requires a different rendering and input layer: a microcontroller does not provide the desktop terminal APIs used by the current `std` + `crossterm` program.
- The embedded implementations live in this repository under `CPP/` (C++ firmware) and `JS/` (browser JavaScript edition). The C++ port is independent of Bruce source code; a Bruce-specific adapter can be added without moving the project into a separate repository.
- The first C++ hardware target is ESP32-S3 (M5Stack StickS3). The JavaScript edition is a browser reference port, not a bare-metal ESP firmware target. Other MCU targets are added by family and verified against actual boards.
- A chip-family entry is not equivalent to board support. Display controller, display bus, GPIO mapping, buttons/encoder, flash layout and PSRAM must be configured per board.

## ESP target inventory

| Family / SoC | CPU architecture family | Port status |
|---|---|---|
| ESP8266 / ESP8285 | Xtensa | Planned; legacy target |
| ESP32 (classic) | Xtensa | Planned |
| ESP32-S2 | Xtensa | Planned |
| ESP32-S3 | Xtensa | First C++ hardware target; initial implementation added, board validation pending |
| ESP32-C2 | RISC-V | Planned; framework/package constraints apply |
| ESP32-C3 | RISC-V | Planned |
| ESP32-C5 | RISC-V | Planned |
| ESP32-C6 | RISC-V | Planned |
| ESP32-C61 | RISC-V | Planned; framework/package constraints apply |
| ESP32-H2 | RISC-V | Planned |
| ESP32-H4 | RISC-V | Planned; verify toolchain availability |
| ESP32-H21 | RISC-V | Planned; verify toolchain availability |
| ESP32-P4 | RISC-V | Planned |
| ESP32-S31 | RISC-V | Planned; verify toolchain availability |

This inventory covers the major general-purpose Espressif MCU families and notable derivatives. It does not imply every module SKU or every third-party development board is supported. New SoCs should be added only after checking the target against the selected ESP-IDF release and its toolchain.

## Planned validation levels

1. **Listed** — family is recorded in this inventory.
2. **Buildable** — the selected ESP-IDF/Arduino toolchain can compile the Cat embedded port for the target.
3. **Board-tested** — firmware boots on a named physical board and its display/input peripherals work.
4. **Bruce-integrated** — the Cat-BFW application builds and runs inside the supported Bruce Firmware version on that board.

Do not describe a target as supported above the highest level actually verified. A successful cross-build is not a hardware runtime test.

## Architecture notes

- Xtensa and RISC-V are different instruction-set families; they need different compiler/toolchain configurations.
- ESP32-S3 is an Xtensa LX7 dual-core MCU. ESP32-C/S/H/P families include RISC-V-based parts; check each SoC's datasheet and the selected ESP-IDF target rather than assuming all ESP32 chips share one ISA.
- ESP8266/ESP8285 are included as legacy Espressif targets, but they are outside the ESP32-series Arduino core's guaranteed interoperability.
- ESP32-C2 and ESP32-C61 may have different Arduino packaging/integration requirements from the commonly prebuilt Arduino-ESP32 targets. ESP-IDF target support is the source of truth for the embedded implementation.

## References

- [Espressif Product Selector — chip comparison](https://docs.espressif.com/projects/esp-idf/en/latest/esp32/hw-reference/chip-series-comparison.html)
- [Arduino-ESP32 — supported SoCs and board families](https://docs.espressif.com/projects/arduino-esp32/en/latest/getting_started.html)
- [Arduino-ESP32 — boards and SoC families](https://docs.espressif.com/projects/arduino-esp32/en/latest/boards/boards.html)
- [ESP-IDF — build system and target selection](https://docs.espressif.com/projects/esp-idf/en/latest/esp32s3/api-guides/build-system.html)

## Implementations in this repository

- [C++ firmware port](CPP/README.md) — PlatformIO/Arduino, first target M5Stack StickS3 (ESP32-S3).
- [JavaScript edition](JS/README.md) — browser-based player for the same 72-frame resources; intended for JS enthusiasts and desktop testing, not as a universal MCU runtime.


## Memory budget and input

All embedded ports follow the [shared 1 KiB RAM contract](../MEMORY.md): keep animation resources in Flash/ROM, decode one frame or line at a time, reuse bounded scratch storage and avoid heap allocation. ESP-IDF, Arduino core, RTOS, display drivers and framework buffers can consume additional RAM; report them separately and do not claim the entire firmware uses only 1 KiB. Each board profile must list static Cat RAM, stack, scratch buffers and measured peak.

Use the board's physical buttons, encoder or GPIO for input. The shared logical actions and suggested mappings are in [INPUT.md](../INPUT.md).
