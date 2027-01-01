# Cat 🐈

A tiny cross-platform rotating 3D-style ASCII cat. **Rust is the primary language and reference implementation**; platform-specific ports preserve the same animation format and behavior where Rust cannot target the machine directly.

## Documentation

- [Architecture and data flow](PORTS/ARCHITECTURE.md)
- [Platform port catalog](PORTS/README.md)
- [Architecture and compiler target inventory](PORTS/ARCHITECTURES.md)
- [Modern and historical OS port matrix](PORTS/OS_TARGETS.md)
- [BIOS, UEFI and firmware application roadmap](PORTS/FIRMWARE.md)
- [CAT1 packed animation format](PORTS/FORMAT.md)
- [Portable input model](PORTS/INPUT.md)
- [1 KiB Cat-owned RAM contract](PORTS/MEMORY.md)
- [Memory models and resource I/O compatibility map](PORTS/HARDWARE.md)
- [Per-port crash-log contract](PORTS/LOGGING.md)

## Repository layout

```text
Cat/
├── .github/              # GitHub Actions
├── RES/
│   ├── WORK/              # Rust source and Cargo manifest
│   └── TEXT/              # Animation frames and text resources
├── RUN/
│   ├── Windows/           # Windows launchers
│   ├── macOS/              # macOS launcher
│   ├── Linux/              # Linux launcher
│   └── BSD/                # BSD launcher
├── PORTS/
│   ├── C_Linux/            # standalone C99 Linux port
│   ├── C_Windows/          # standalone C99 Windows port
│   ├── CPP_Linux/           # standalone C++17 Linux port
│   ├── CPP_Windows/         # standalone C++17 Windows port
│   ├── ASM_Linux/            # standalone NASM Linux x86-64 port
│   ├── BASIC_Linux/          # standalone QB64-PE Linux port
│   ├── BASIC_Windows/        # standalone QB64-PE Windows port
│   ├── Rust_UEFI/           # Rust no_std UEFI PE/COFF application
│   ├── ASM_C64/             # ca65 Commodore 64 PRG port
│   ├── ASM/                # NASM x86-64 port: RES/TEXT, RES/WORK, RES/LOGS, RUN
│   ├── BASIC/              # QB64-PE port: RES/TEXT, RES/WORK, RES/LOGS, RUN
│   ├── C/                  # C99 port: RES/TEXT, RES/WORK, RES/LOGS, RUN
│   ├── CPP/                # C++17 port: RES/TEXT, RES/WORK, RES/LOGS, RUN
│   ├── ESP/                # ESP C++/JS ports with separate text resources
│   ├── ARCHITECTURES.md    # compiler/ISA discovery inventory
│   ├── FIRMWARE.md         # BIOS/UEFI/bootloader application backends
│   ├── ARCHITECTURE.md     # shared port structure and data flow
│   ├── LOGGING.md          # per-port latest.log convention
│   └── HARDWARE.md         # RAM generations and storage compatibility map
├── LICENSE
└── README.md
```

## Features

- Two animation sizes: main cat and compact 10×20 mini cat.
- 72 pre-rendered ASCII frames per mode for a seamless 360° rotation loop.
- 10 frames per second.
- Portable Rust implementation with no CPU-specific assembly.
- A `no_std` animation core that has no dependency on `std`, `crossterm`, heap allocation or an operating system.
- Optional terminal frontend: `crossterm` is enabled only by the default `terminal` feature.
- Bare-metal core checks for ARM Cortex-M, RISC-V and freestanding x86_64 targets in CI.
- Broad target coverage across Windows, macOS, Linux and BSD-family operating systems.
- Supports multiple CPU families where Rust provides a usable `std` target, including x86, x86_64, ARM/ARM64, RISC-V, PowerPC, LoongArch, s390x and SPARC.
- Choose the main cat with `0` or the mini/widget mode with `1` before the animation appears; `Q` quits. The `--main` and `--mini` arguments can select a mode directly.
- Press `Q` or `Esc` to quit.
- No network access, telemetry, encryption or background services.

## Platform and architecture coverage

Cat contains no architecture-specific code. Rust's target triple selects the CPU architecture, operating system and ABI. CI checks a selected set of Rust targets across Tier 1 and Tier 2 support levels, plus selected `no_std` targets. The matrix is intentionally explicit: a target is not claimed as supported merely because its architecture name appears in Rust.

### Windows

| Rust target | Notes |
|---|---|
| `i686-pc-windows-msvc` | 32-bit Windows (MSVC) |
| `i686-pc-windows-gnu` | 32-bit Windows (GNU) |
| `x86_64-pc-windows-msvc` | 64-bit Windows (MSVC) |
| `x86_64-pc-windows-gnu` | 64-bit Windows (GNU) |
| `aarch64-pc-windows-msvc` | ARM64 Windows, including Snapdragon X PCs |
| `aarch64-pc-windows-gnullvm` | ARM64 Windows, LLVM ABI |
| `x86_64-pc-windows-gnullvm` | x86-64 Windows, LLVM ABI |
| `i686-pc-windows-gnullvm` | 32-bit Windows, LLVM ABI |
| `arm64ec-pc-windows-msvc` | Windows 11 ARM64EC hybrid ABI; distinct from ordinary AArch64 |

### macOS

| Rust target | Notes |
|---|---|
| `aarch64-apple-darwin` | Apple Silicon Macs |
| `x86_64-apple-darwin` | Intel Macs |

### Linux

| Rust target | Notes |
|---|---|
| `i586-unknown-linux-gnu` | Original Pentium-class 32-bit x86 |
| `i586-unknown-linux-musl` | Original Pentium-class 32-bit x86 with musl |
| `i686-unknown-linux-gnu` | 32-bit x86 |
| `x86_64-unknown-linux-gnu` | 64-bit x86 |
| `x86_64-unknown-linux-gnux32` | Linux x32 ABI: x86-64 instructions with 32-bit pointers; not a separate CPU ISA |
| `aarch64-unknown-linux-gnu` | ARM64 |
| `armv7-unknown-linux-gnueabihf` | ARMv7-A hard-float |
| `arm-unknown-linux-gnueabihf` | ARMv6 hard-float |
| `armv5te-unknown-linux-musleabi` | ARMv5TE Linux with musl (soft-float ABI) |
| `armv7-unknown-linux-musleabi` | ARMv7-A Linux with musl (soft-float ABI) |
| `armv7-unknown-linux-musleabihf` | ARMv7-A Linux with musl (hard-float ABI) |
| `riscv64gc-unknown-linux-gnu` | RISC-V 64 |
| `riscv64gc-unknown-linux-musl` | RISC-V 64 with musl |
| `riscv64a23-unknown-linux-gnu` | RISC-V RVA23 profile (newer baseline than generic RV64GC) |
| `loongarch64-unknown-linux-gnu` | LoongArch 64 |
| `loongarch64-unknown-linux-musl` | LoongArch 64 with musl |
| `powerpc-unknown-linux-gnu` | 32-bit PowerPC |
| `powerpc64-unknown-linux-gnu` | PowerPC 64 |
| `powerpc64-unknown-linux-musl` | PowerPC 64 with musl |
| `powerpc64le-unknown-linux-gnu` | PowerPC 64 little-endian |
| `powerpc64le-unknown-linux-musl` | PowerPC 64 little-endian with musl |
| `s390x-unknown-linux-gnu` | IBM Z / s390x |
| `sparc64-unknown-linux-gnu` | SPARC 64 |
| `x86_64-unknown-linux-musl` | x86_64 with musl |
| `i686-unknown-linux-musl` | i686 with musl |
| `aarch64-unknown-linux-musl` | ARM64 with musl |
| `thumbv7neon-unknown-linux-gnueabihf` | ARMv7-A in Thumb-2 mode with NEON |
| `armv7-linux-androideabi` | Android ARMv7 |
| `aarch64-linux-android` | Android ARM64 |
| `i686-linux-android` | Android x86 |
| `x86_64-linux-android` | Android x86-64 |

### Other operating systems and portable runtimes

| Rust target | Notes |
|---|---|
| `x86_64-unknown-illumos` | illumos x86-64 |
| `x86_64-pc-solaris` | Solaris 11.4 x86-64 (Tier 2; no official rustup binary component) |
| `sparcv9-sun-solaris` | Solaris 11.4 SPARC V9 (Tier 2; no official rustup binary component) |
| `aarch64-unknown-linux-ohos` | OpenHarmony ARM64 |
| `armv7-unknown-linux-ohos` | OpenHarmony ARMv7-A |
| `x86_64-unknown-linux-ohos` | OpenHarmony x86-64 |
| `loongarch64-unknown-linux-ohos` | OpenHarmony LoongArch64 |

Solaris targets are Tier 2 but do not have official prebuilt rustup target components. OpenBSD targets are Tier 3 and likewise have no official prebuilt target components; they need a separately provisioned compiler/toolchain and sysroot.

### BSD family

| Rust target | Notes |
|---|---|
| `x86_64-unknown-freebsd` | FreeBSD amd64 |
| `aarch64-unknown-freebsd` | FreeBSD ARM64 |
| `i686-unknown-freebsd` | FreeBSD 32-bit x86 |
| `x86_64-unknown-netbsd` | NetBSD amd64 |
| `i686-unknown-netbsd` | NetBSD 32-bit x86 |
| `i586-unknown-netbsd` | NetBSD original Pentium-class x86 (Tier 2) |
| `x86_64-unknown-openbsd` | OpenBSD amd64 (Tier 3; no official prebuilt component) |

**Support levels:** CI compilation means the source and dependencies type-check for that target. It does not prove a linked executable runs on physical hardware. Some targets are Tier 3 or need a target-specific linker/sysroot; those may require community testing. Rust's target tiers and availability can change.

The main desktop application targets general-purpose Windows, macOS, Linux and BSD-family systems. Android, OpenHarmony, Solaris/illumos, Redox, Haiku, QNX, VxWorks, NuttX and other runtimes are tracked separately in [OS_TARGETS.md](PORTS/OS_TARGETS.md); they require their own packaging, SDK, ABI or console backend. Bare-metal `no_std` targets (microcontrollers, bootloaders, GPUs and similar) are not application targets for this terminal program: they do not provide the operating-system terminal and process environment it requires.

See the [official Rust platform support list](https://doc.rust-lang.org/rustc/platform-support.html).

## Memory models and RAM profiles

Cat does not identify compatibility by the physical generation of a RAM chip. DDR4, SDRAM or magnetic-core memory are relevant only insofar as the CPU, firmware and operating system expose usable memory to the program. The application consumes an address space and platform memory services; it is not a DRAM controller or memory diagnostic utility.

### 16-bit x86 and DOS memory models

Legacy 16-bit DOS/x86 ports must document the compiler memory model they use:

- **Tiny** — code and data share one segment; typically suitable for a `.COM`-style layout.
- **Small** — one code segment and one data segment.
- **Compact** — one code segment and multiple data segments.
- **Large** — multiple code and data segments.
- **Huge** — large-model semantics with huge-pointer support for objects crossing segment boundaries.

These are compiler/linker memory models, not types of physical RAM. The classic 16-bit segmented address space uses 64 KiB segment windows; far/huge pointer behavior and segment limits must be handled explicitly.

DOS memory availability must be discovered through the relevant DOS services and documented separately:

- **Conventional memory** — the base memory area, traditionally the first 640 KiB available to DOS applications.
- **UMB** — Upper Memory Blocks.
- **HMA** — High Memory Area.
- **XMS** — Extended Memory Specification.
- **EMS** — Expanded Memory Specification.

A port may use only the memory services available on its target. It must not assume XMS, EMS, UMB or HMA exists on every DOS machine.

### Static allocation and bounded RAM

The constrained animation path is designed for **no_std / zero-allocation** operation: no heap, `malloc`, dynamic container growth or garbage collector is required by the core. Animation data stays in immutable resources (ROM/Flash or a file); the renderer uses pre-reserved static or caller-provided buffers and processes only the current frame/row.

The project tracks compact **24-byte state** and **1024-byte Cat-owned RAM** profiles. These are implementation budgets, not claims that every current port has already passed measurement. The 1024-byte ceiling covers Cat-owned mutable state, buffers and stack reservation; OS, firmware, runtime, terminal, display-driver and external framebuffer memory must be reported separately. See [PORTS/MEMORY.md](PORTS/MEMORY.md) for the accounting rules and verification status.

Desktop Rust retains its normal `std` + `crossterm` frontend. The `no_std` core is the reusable constrained component; desktop process memory is not claimed to fit inside the bare-metal 1 KiB profile.

## Frame loading modes and media access

Cat does not require a particular disk bus or storage medium. IDE, SATA, NVMe, USB, floppy or tape are platform-level details. What matters to the animation runtime is how frame resources become available and how reads behave.

### In-Memory / Embedded mode

- Animation frames may be embedded directly in the executable, firmware image or ROM.
- After startup, playback can run entirely from the embedded resource without further filesystem or storage access.
- Removing or disconnecting the original installation medium after successful loading must not interrupt playback in this mode.
- Embedded resources are immutable; the decoder still uses bounded working buffers rather than expanding every frame into RAM.

### Streaming mode

- Frames may be read incrementally from a file or another platform resource provider.
- Slow media (for example floppy disks or tape) must use bounded buffering; the compatibility target includes sector-oriented reads of **512 bytes** where the underlying device/API exposes 512-byte sectors.
- The player must handle short reads, end-of-file, missing media and I/O errors without unbounded retries or full-animation allocation.
- The exact physical sector size is platform/device-dependent; 512 bytes is a buffering profile, not a universal hardware claim.

### Filesystems and raw boot resources

Planned filesystem/resource providers include:

- FAT12 — legacy floppy and small DOS media.
- FAT16 — DOS and legacy removable media.
- FAT32 — common removable media and UEFI system partitions.
- Direct boot-sector / raw-disk resource loading — a specialized bootloader path that does not require mounting a filesystem.

A raw boot path is not the same as an ordinary desktop application opening a file. It requires a dedicated bootloader or firmware backend, and must be implemented and verified separately. UEFI applications normally use firmware file/device protocols; DOS applications use DOS or BIOS services as appropriate. Cat does not claim to implement universal disk controllers or filesystem drivers.

The shared packed animation format is [CAT1](PORTS/FORMAT.md). Its no-allocation Rust decoder reads one row into caller-owned storage; the original text files remain editable sources. Regenerate resources with `python3 tools/generate_cat1.py` and verify them with `python3 tools/generate_cat1.py --check`.

The port catalog is maintained in [PORTS/README.md](PORTS/README.md). Resource-driven ports use a shared `RES/TEXT`, `RES/WORK`, `RES/LOGS`, `RUN` layout and carry standalone Main/Mini frame copies; CI checks those copies against the canonical resources. Native legacy-machine smoke ports may use a documented native representation instead (for example C64 screen codes) until the full animation decoder is implemented. See [port architecture](PORTS/ARCHITECTURE.md) and [crash-log contract](PORTS/LOGGING.md).

Keyboard and physical-button mappings are standardized in [PORTS/INPUT.md](PORTS/INPUT.md).

## Espressif ESP-family port roadmap

The repository tracks the Espressif microcontroller families targeted by a future embedded port. The inventory is maintained in [PORTS/ESP/README.md](PORTS/ESP/README.md).

**Important:** this does not mean the current Rust terminal executable runs on ESP chips. The terminal frontend depends on `std` and optional `crossterm`, but the shared animation core is `no_std` and uses only static frame data. Bare-metal ports supply their own display, timing and input backends. The embedded C++ implementation and browser JavaScript edition live inside `PORTS/ESP/`; they do not replace or silently change the Rust desktop application.

The target inventory covers ESP8266/ESP8285 and the ESP32 families, including classic ESP32, S2/S3, C-series, H-series, P4 and S31. Actual build support will be claimed only after the relevant ESP-IDF/Arduino toolchain, board peripherals and runtime behavior have been verified. SoC variants and modules are not interchangeable: a board's display, buttons, flash and PSRAM still need a board-specific configuration.

## Portable core and platform backends

The shared animation library lives in `RES/WORK/Core.rs` and is compiled as a `no_std` library. It exposes the original text animation iterator and a CAT1 packed-resource decoder. The terminal application is a separate optional frontend enabled by the default `terminal` feature. The current desktop frontend still reads the text resources; CAT1 decoding is available in the core but is not yet wired into that frontend. Embedded, kernel, firmware and legacy-system frontends can reuse the core without enabling the terminal feature.

The `no_std` CI matrix checks ARMv6-M, ARMv7-M, ARMv7E-M, ARMv8-M, AArch64 bare-metal, RISC-V 32/64, LoongArch 32/64, s390x, WebAssembly and freestanding x86_64 target families. The terminal CI separately checks Linux x32, legacy i586, Android ABIs, FreeBSD, NetBSD and multiple non-x86 operating-system targets. Solaris is Tier 2 but has no official rustup binary components; OpenBSD is Tier 3. Both require separate toolchains/sysroots and are not part of the stable downloadable CI matrix. These are compile checks; they do not prove physical-device runtime support.

See [PORTS/ARCHITECTURES.md](PORTS/ARCHITECTURES.md) for the expanded ISA/toolchain inventory and [PORTS/FIRMWARE.md](PORTS/FIRMWARE.md) for pre-OS application targets.

## Installing Rust

Rust and Cargo are required to build and run Cat. Install the stable toolchain with the official installer: [rustup.rs](https://rustup.rs/).

### Windows (x86, x86_64 and ARM64)

1. Download and run the installer from [rustup.rs](https://rustup.rs/).
2. Open a new PowerShell or Command Prompt.
3. Verify the installation with `rustc --version` and `cargo --version`.

For Snapdragon X PCs, use the native ARM64 toolchain when available (`aarch64-pc-windows-msvc`).

### macOS (Apple Silicon and Intel)

If prompted, install the Xcode Command Line Tools:

```sh
xcode-select --install
```

Install Rust from [rustup.rs](https://rustup.rs/). Apple Silicon uses `aarch64-apple-darwin`; Intel Macs use `x86_64-apple-darwin`.

### Linux

Install Rust using [rustup.rs](https://rustup.rs/), or run the official installer:

```sh
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

Some distributions also need a C compiler and linker (for example, `build-essential` on Debian/Ubuntu or `base-devel` on Arch Linux).

### BSD family

Install Rust and Cargo using the operating system's package manager, or follow the official instructions at [rust-lang.org/tools/install](https://rust-lang.org/tools/install/).

### Cross-compilation

Add the standard library for the destination target, then build from `RES/WORK`. For example:

```sh
rustup target add aarch64-unknown-linux-gnu
cargo build --release --target aarch64-unknown-linux-gnu
```

Cross-compilation may require a matching linker, SDK or C toolchain. A successful cross-build is not a runtime test. See the [official Rust platform support list](https://doc.rust-lang.org/rustc/platform-support.html).

## Run

Use the launcher for your operating system:

- Windows: `RUN/Windows/run.bat` or `RUN/Windows/run.ps1`
- macOS: `sh RUN/macOS/run.sh`
- Linux: `sh RUN/Linux/run.sh`
- BSD: `sh RUN/BSD/run.sh`

Launchers detect the native Rust target automatically. Use `--list-targets` to list triples known to the installed compiler, `--target TRIPLE` to select an installed target, and `--build-only` for cross-compilation. Compiler-known does not mean installable, linkable or runtime-tested; add missing target components with `rustup target add TRIPLE`. Windows, Linux and BSD launchers keep cross-built binaries from being executed on the wrong host.

Or build directly from the project directory:

```sh
cd RES/WORK
cargo run --release
```


## Project files

- `RES/WORK/` — Rust application and Cargo manifest.
- `RES/TEXT/3Df.txt` and `RES/TEXT/3Df2.txt` — 72 main and mini animation frames each.
- `RUN/Windows/`, `RUN/macOS/`, `RUN/Linux/`, `RUN/BSD/` — OS-specific launchers.
- `.github/` — GitHub Actions workflows.
- `LICENSE` — Apache License 2.0.

## Optional SHA-256 verification

SHA-256 is not required to build or run Cat. If you publish a release, you may optionally publish a checksum beside the release archive so users can verify downloads.

## License

Licensed under the Apache License, Version 2.0. See [LICENSE](LICENSE).

### Embedded editions

- [ESP C++ firmware (M5Stack StickS3 / ESP32-S3)](PORTS/ESP/CPP/README.md)
- [JavaScript browser edition](PORTS/ESP/JS/README.md)
- [ESP family and validation roadmap](PORTS/ESP/README.md)


## Diagnostics and constrained startup

Native port log locations are reserved as `PORTS/<PORT>/RES/LOGS/latest.log`; the directories are reserved with `.gitkeep`; you will add `latest.log`, and crash hooks are not wired yet. ESP32-S3 currently writes to LittleFS `/CRUSH.log`. The browser edition stores log text in browser storage and offers an export action because browsers cannot silently write arbitrary files. Small-terminal clipping is implemented only in the ports that document it. ESP32-S3 uses a two-stage Main/Mini then RAM-profile menu; see [INPUT.md](PORTS/INPUT.md). DDR6 and ECC DDR6 are reserved future compatibility targets, not currently supported memory hardware.


### Hardware diagnostics

- `cat --hardware-report` prints available RAM and storage telemetry plus the adaptive Cat budget.
- `cat --check-cat1 PATH` validates an external packed CAT1 file using bounded buffers without loading the complete resource into RAM. External-file playback is not implemented yet.
