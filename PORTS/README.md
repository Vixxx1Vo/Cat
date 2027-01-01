# Cat platform ports

Every port is independently selectable. A user should be able to identify the language, compiler, CPU/ISA, bitness, endianness, operating environment, ABI, SDK/linker requirements, input/output backend, memory cost and verification status before downloading a toolchain.

## Documentation map

- [Architecture and data flow](ARCHITECTURE.md) — how source frames, packed resources, core and frontends fit together.
- [CAT1 resource format](FORMAT.md) — binary layout, decoder contract and generator.
- [Input model](INPUT.md) — logical controls and platform mappings.
- [Hardware compatibility: RAM generations and storage](HARDWARE.md) — legacy to future memory classes, storage buses and host-driver boundaries.
- [Memory contract](MEMORY.md) — 1024-byte core ceiling plus the ESP-specific 24 KiB and 1024 KB profiles and evidence requirements.
- [Crash-log contract](LOGGING.md) — per-port `RES/LOGS/latest.log` paths and platform-specific logging behavior.
- [Architecture and compiler target inventory](ARCHITECTURES.md) — expanded ISA families and Rust/LLVM/GCC/specialist toolchains.
- [Firmware application roadmap](FIRMWARE.md) — BIOS, UEFI, coreboot, U-Boot, Open Firmware and LinuxBoot.

## Port families and current status

- **Rust (primary implementation)** — implemented desktop terminal frontend and allocation-free `no_std` core in the root `RES/WORK/` source tree; this is the reference behavior for ports.
- **C** — C99 desktop reference with independent Main/Mini text resources and RES/WORK/RUN layout: [C/](C/README.md).
- **C++** — C++17 desktop reference with independent resources; ESP32-S3 firmware uses LittleFS resources separately: [CPP/](CPP/README.md).
- **Assembly** — NASM Linux x86-64 resource-streaming smoke source present; other ISAs planned: [ASM/](ASM/README.md).
- **BASIC** — QB64-PE file-backed player present; historical dialects remain planned: [BASIC/](BASIC/README.md).
- **Espressif** — ESP32-S3 C++ prototype and browser JS edition, with other SoCs on the roadmap: [ESP/](ESP/README.md).
- **Firmware applications** — BIOS/UEFI/bootloader backends are tracked separately in [FIRMWARE.md](FIRMWARE.md); they remain planned until build and runtime tests prove otherwise.
- **Firmware applications** — BIOS/UEFI/bootloader backends are tracked separately in [FIRMWARE.md](FIRMWARE.md); they remain planned until build and runtime tests prove otherwise.

## Architecture coverage

The project tracks the union of targets exposed by Rust, LLVM, GCC, specialist embedded compilers, firmware projects and emulators. See [ARCHITECTURES.md](ARCHITECTURES.md). This inventory is a discovery list, not a claim that all targets are implemented.

## Architecture coverage

The project tracks the union of targets exposed by Rust, LLVM, GCC, specialist embedded compilers, firmware projects and emulators. See [ARCHITECTURES.md](ARCHITECTURES.md). This inventory is a discovery list, not a claim that all targets are implemented.

## Required metadata for every concrete port

Each implementation must document:
1. Language dialect, compiler/interpreter and official download page.
2. CPU model/family, ISA, bitness and endianness.
3. Operating system, RTOS, firmware or bare-metal environment.
4. Exact ABI/target triple or machine calling convention.
5. SDK, assembler, linker, sysroot, board package and install commands.
6. Build, flash, run and debug commands.
7. Input and output backend, including actual key/button mappings.
8. Cat-owned RAM ledger and separate OS/runtime/driver memory.
9. Verification status with the exact compiler/SDK version and test evidence.

A toolchain supporting an ISA does not mean Cat has been ported to it. Planned targets must remain labelled planned.

## Verification vocabulary

- `PLANNED` — design/roadmap only.
- `SOURCE-PRESENT` — source exists but has not been build-verified.
- `CONFIGURED` — target build configuration exists.
- `BUILD-VERIFIED` — target-specific build succeeded.
- `LINK-VERIFIED` — complete executable/firmware linked.
- `EMULATOR-TESTED` — runtime behavior checked in a named emulator.
- `HARDWARE-TESTED` — runtime behavior checked on a named physical device.
- `1KIB-VERIFIED` — Cat-owned peak RAM proven at or below 1024 bytes.

These are separate dimensions. A port can be build-verified but not hardware-tested or memory-verified.

## Shared memory contract

The hard ceiling is **1024 bytes of mutable Cat-owned runtime RAM**. ROM, Flash, disk, cartridge and downloadable package size are unrestricted. Host OS, language runtime, terminal emulator, RTOS and display-driver memory are reported separately; they must not be hidden or described as part of the 1 KiB core budget.

No current port is marked `1KIB-VERIFIED`. See [MEMORY.md](MEMORY.md).
