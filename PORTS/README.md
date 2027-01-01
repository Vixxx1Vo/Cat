# Cat-PORTS platform catalog

Every port is independently selectable. A user should be able to identify the language, compiler, CPU/ISA, bitness, endianness, operating environment, ABI, SDK/linker requirements, input/output backend, memory cost and verification status before downloading a toolchain.

## Documentation map

- [Architecture and data flow](ARCHITECTURE.md) — how source frames, packed resources, core and frontends fit together.
- [CAT1 resource format](FORMAT.md) — binary layout, decoder contract and generator.
- [Input model](INPUT.md) — logical controls and platform mappings.
- [Hardware compatibility: RAM generations and storage](HARDWARE.md) — legacy to future memory classes, storage buses and host-driver boundaries.
- [Memory contract](MEMORY.md) — 1024-byte core ceiling plus the ESP-specific 24 KiB and 1024 KB profiles and evidence requirements.
- [Crash-log contract](LOGGING.md) — per-port `RES/LOGS/latest.log` paths and platform-specific logging behavior.
- [Architecture and compiler target inventory](ARCHITECTURES.md) — expanded ISA families and Rust/LLVM/GCC/specialist toolchains.
- [Modern and historical OS port matrix](OS_TARGETS.md) — current OS targets, legacy OS candidates and per-OS port naming.
- [Firmware application roadmap](FIRMWARE.md) — BIOS, UEFI, coreboot, U-Boot, Open Firmware and LinuxBoot.

## Port families and current status

- **Rust reference / firmware** — the root `RES/WORK/` tree is retained as legacy/reference material for the historical port family; the maintained everyday desktop application is [Vanilla-Cat](https://github.com/Vixxx1Vo/Vanilla-Cat). A separate [Rust_UEFI/](Rust_UEFI/README.md) pre-OS application has an x86_64 source/build target; firmware runtime validation is pending.
- **C** — legacy cross-platform C99 reference: [C/](C/README.md). Dedicated OS ports include [C_Linux/](C_Linux/README.md), [C_Windows/](C_Windows/README.md) and [C_OS2/](C_OS2/README.md), a 32-bit x86 OS/2 console smoke port with toolchain verification pending.
- **C++** — legacy C++17 source family: [CPP/](CPP/README.md). Dedicated desktop ports: [CPP_Linux/](CPP_Linux/README.md) and [CPP_Windows/](CPP_Windows/README.md); the ESP32-S3 firmware remains a separate embedded target.
- **Assembly** — [ASM_Linux/](ASM_Linux/README.md) is the NASM Linux x86-64 smoke port; [ASM_DOS/](ASM_DOS/README.md) targets 8086 real-mode DOS `.COM`; [ASM_CPM/](ASM_CPM/README.md) targets Z80 CP/M `.COM`; [ASM_C64/](ASM_C64/README.md) is the native 6502/6510 Commodore 64 PRG smoke port. These are small compatibility tests, not yet full 72-frame players.
- **BASIC** — QB64-PE file-backed player is split into [BASIC_Linux/](BASIC_Linux/README.md) and [BASIC_Windows/](BASIC_Windows/README.md). [BASIC_Windows95/](BASIC_Windows95/README.md) is a separate 16-bit QBASIC DOS-VM smoke port; [BASIC_CPM/](BASIC_CPM/README.md) targets the MBASIC-compatible CP/M text subset. The older [BASIC/](BASIC/README.md) source family is retained during migration.
- **Espressif** — ESP32-S3 C++ prototype and browser JS edition, with other SoCs on the roadmap: [ESP/](ESP/README.md).
- **Firmware applications** — BIOS/UEFI/bootloader backends are tracked separately in [FIRMWARE.md](FIRMWARE.md); they remain planned until build and runtime tests prove otherwise.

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

## OS-specific port naming

New concrete non-Rust ports use one language and one execution OS per directory: `C_Linux`, `C_Windows`, `C_FreeBSD`, `ASM_DOS`, etc. A directory must never combine multiple operating systems. Firmware targets are named for their execution environment (for example `Rust_UEFI` or `Forth_OpenFirmware`), not for the vendor BIOS brand. Vendor UEFI implementations share the UEFI ABI backend and receive separate validation records.

The older `C/`, `CPP/`, `ASM/` and `BASIC/` trees are retained as source/reference families during migration. Cat-PORTS has no shared root-level desktop launchers; only individual ports may carry their own build/run scripts. Dedicated desktop ports have their own source, assets, logs and OS-specific build/run scripts. The remaining language/OS combinations are migrated one at a time and remain planned until their code is copied and tested. Resource-driven per-OS directories must contain their own `RES/TEXT`, `RES/WORK`, `RES/LOGS` and `RUN` trees before being promoted beyond `PLANNED`. A native legacy-machine port may replace `RES/TEXT` with a documented native representation (for example C64 screen codes), but must state that it is not yet frame-compatible. Shared source may be imported/generated, but the resulting port must be independently buildable for exactly one OS/runtime.

The 24 KiB ESP profile is a separate Cat-owned memory ceiling (24,576 bytes), not a universal desktop/firmware default. Each embedded port must declare whether it implements the 1 KiB, 24 KiB or 1 MiB profile and publish a measured memory ledger. See [MEMORY.md](MEMORY.md).
