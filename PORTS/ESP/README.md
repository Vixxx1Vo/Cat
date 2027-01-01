# Espressif ESP-family targets

This document inventories Espressif MCU families and records the implementation and verification status of Cat's embedded ports. A listed chip family is not automatically a supported board.

## Scope and implementation split

- The primary application remains the Rust desktop/terminal edition.
- Embedded ESP firmware uses a board-specific rendering and input backend; it cannot use the desktop terminal frontend unchanged.
- The current C++ firmware is under `CPP/` and targets M5Stack StickS3 / ESP32-S3.
- `JS/` is a browser-based reference edition. It is not ESP firmware and does not run directly on bare-metal ESP hardware.
- The C++ prototype is independent of Bruce Firmware. A future Bruce adapter may be added, but no Bruce integration is currently claimed.
- Display controller, display bus, GPIO, buttons/encoder, flash layout and PSRAM must be configured for each board.

## ESP target inventory

| Family / SoC | CPU architecture | Current Cat status |
|---|---|---|
| ESP8266 / ESP8285 | Xtensa | Planned |
| ESP32 classic | Xtensa | Planned |
| ESP32-S2 | Xtensa | Planned |
| ESP32-S3 | Xtensa LX7 | C++ prototype and PlatformIO profile present; physical validation pending |
| ESP32-C2 | RISC-V | Planned |
| ESP32-C3 | RISC-V | Planned |
| ESP32-C5 | RISC-V | Planned |
| ESP32-C6 | RISC-V | Planned |
| ESP32-C61 | RISC-V | Planned |
| ESP32-H2 | RISC-V | Planned |
| ESP32-H4 | RISC-V | Planned; verify toolchain availability |
| ESP32-H21 | RISC-V | Planned; verify toolchain availability |
| ESP32-P4 | RISC-V | Planned |
| ESP32-S31 | RISC-V | Planned; verify toolchain availability |

This inventory is a roadmap, not a claim that every chip/module or third-party board is supported. Check the exact SoC against the selected ESP-IDF release and toolchain.

## Verification levels

1. **Listed** — family appears in this inventory.
2. **Configured** — a target-specific build configuration exists.
3. **Build-verified** — the Cat port compiles with the documented toolchain.
4. **Board-tested** — firmware boots on a named physical board and its display/input peripherals work.
5. **Bruce-integrated** — the Cat-BFW application builds and runs inside a documented Bruce Firmware version on that board.

Only claim the highest level supported by recorded evidence. Cross-compilation is not a physical hardware test.

## Architecture notes

- Xtensa and RISC-V are different instruction-set architectures and require different compiler targets/toolchains.
- ESP32-S3 uses Xtensa LX7. Several ESP32-C/H/P families use RISC-V; do not assume all ESP32 devices share one ISA.
- ESP8266/ESP8285 are legacy Espressif targets and are not interchangeable with ESP32-series Arduino packages.
- Board-level peripherals and memory configuration can differ even between boards using the same SoC.

## Current implementations

- [C++ ESP32-S3 firmware](CPP/README.md) — PlatformIO/Arduino environment for StickS3. It now loads the independent Main/Mini text files from LittleFS, streams one frame at a time and uses a bounded row buffer; its 24 KiB profile is not measured and the board is not yet hardware-verified.
- [JavaScript browser edition](JS/README.md) — browser player using the original text frame resources; not a microcontroller firmware port.

## Memory and controls

The strict core follows the [shared 1 KiB RAM contract](../MEMORY.md); ESP firmware additionally exposes 24 KiB and 1024 KB ceilings. Animation assets should remain in Flash/ROM; decode incrementally, reuse bounded scratch storage and avoid heap allocation. Framework, RTOS, display driver and external framebuffer memory must be reported separately. The ESP32-S3 port is not claimed to meet the strict 1 KiB core ceiling; its selectable 24 KiB profile still requires physical measurement.

Use physical buttons, encoder or a documented GPIO mapping. Shared logical actions are defined in [INPUT.md](../INPUT.md).


## Current memory profile and startup flow

The ESP32-S3 frontend selects Main/Mini first, then a 24 KiB or 1024 KB Cat-owned RAM ceiling. The 24 KiB profile is a ceiling, not an allocation request. DDR6/ECC DDR6 are future compatibility targets only. The firmware should stream resources from Flash and render bounded rows; its physical memory profile remains unverified until tested on the named board.
