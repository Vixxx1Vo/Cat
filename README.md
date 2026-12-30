# Cat 🐈

A tiny cross-platform rotating 3D-style ASCII cat for the terminal, written in Rust.

## Features

- 72 pre-rendered ASCII frames for a seamless 360° rotation loop.
- 10 frames per second.
- Portable Rust implementation with no CPU-specific assembly.
- Broad target coverage across Windows, macOS, Linux and BSD-family operating systems.
- Supports multiple CPU families where Rust provides a usable `std` target, including x86, x86_64, ARM/ARM64, RISC-V, PowerPC, LoongArch, s390x and SPARC.
- Press `Q` or `Esc` to quit.
- No network access, telemetry, encryption or background services.

## Platform and architecture coverage

Cat contains no architecture-specific code. Rust's target triple selects the CPU architecture, operating system and ABI. The CI workflow runs `cargo check --release` for the target list below.

### Windows

| Rust target | Notes |
|---|---|
| `i686-pc-windows-msvc` | 32-bit Windows (MSVC) |
| `i686-pc-windows-gnu` | 32-bit Windows (GNU) |
| `x86_64-pc-windows-msvc` | 64-bit Windows (MSVC) |
| `x86_64-pc-windows-gnu` | 64-bit Windows (GNU) |
| `aarch64-pc-windows-msvc` | ARM64 Windows, including Snapdragon X PCs |
| `aarch64-pc-windows-gnullvm` | ARM64 Windows, LLVM ABI |
| `i686-win7-windows-gnu` | Legacy 32-bit Windows 7 target |
| `x86_64-win7-windows-gnu` | Legacy 64-bit Windows 7 target |

### macOS

| Rust target | Notes |
|---|---|
| `aarch64-apple-darwin` | Apple Silicon Macs |
| `x86_64-apple-darwin` | Intel Macs |
| `i686-apple-darwin` | Legacy 32-bit Intel macOS |
| `x86_64h-apple-darwin` | Intel Macs with Haswell-or-newer CPUs |

### Linux

| Rust target | Notes |
|---|---|
| `i686-unknown-linux-gnu` | 32-bit x86 |
| `x86_64-unknown-linux-gnu` | 64-bit x86 |
| `aarch64-unknown-linux-gnu` | ARM64 |
| `armv7-unknown-linux-gnueabihf` | ARMv7-A hard-float |
| `arm-unknown-linux-gnueabihf` | ARMv6 hard-float |
| `riscv64gc-unknown-linux-gnu` | RISC-V 64 |
| `riscv64gc-unknown-linux-musl` | RISC-V 64 with musl |
| `loongarch64-unknown-linux-gnu` | LoongArch 64 |
| `powerpc-unknown-linux-gnu` | 32-bit PowerPC |
| `powerpc64-unknown-linux-gnu` | PowerPC 64 |
| `powerpc64le-unknown-linux-gnu` | PowerPC 64 little-endian |
| `s390x-unknown-linux-gnu` | IBM Z / s390x |
| `sparc64-unknown-linux-gnu` | SPARC 64 |
| `x86_64-unknown-linux-musl` | x86_64 with musl |
| `i686-unknown-linux-musl` | i686 with musl |
| `aarch64-unknown-linux-musl` | ARM64 with musl |

### BSD family

| Rust target | Notes |
|---|---|
| `x86_64-unknown-freebsd` | FreeBSD amd64 |
| `aarch64-unknown-freebsd` | FreeBSD ARM64 |
| `i686-unknown-freebsd` | FreeBSD 32-bit x86 |
| `armv7-unknown-freebsd` | FreeBSD ARMv7 |
| `armv6-unknown-freebsd` | FreeBSD ARMv6 |
| `x86_64-unknown-netbsd` | NetBSD amd64 |
| `aarch64-unknown-netbsd` | NetBSD ARM64 |
| `i686-unknown-netbsd` | NetBSD 32-bit x86 |
| `armv7-unknown-netbsd-eabihf` | NetBSD ARMv7 hard-float |
| `x86_64-unknown-openbsd` | OpenBSD amd64 |
| `aarch64-unknown-openbsd` | OpenBSD ARM64 |
| `riscv64gc-unknown-netbsd` | NetBSD RISC-V 64 |
| `riscv64gc-unknown-openbsd` | OpenBSD RISC-V 64 |
| `x86_64-unknown-dragonfly` | DragonFly BSD |

**Support levels:** CI compilation means the source and dependencies type-check for that target. It does not prove a linked executable runs on physical hardware. Some targets are Tier 3 or need a target-specific linker/sysroot; those may require community testing. Rust's target tiers and availability can change.

This project intentionally targets general-purpose Windows, macOS, Linux and BSD-family systems. Bare-metal `no_std` targets (microcontrollers, bootloaders, GPUs and similar) are not application targets for this terminal program: they do not provide the operating-system terminal and process environment it requires.

See the [official Rust platform support list](https://doc.rust-lang.org/rustc/platform-support.html).

## Requirements

- Rust stable and Cargo.
- A terminal that supports cursor control.

Install Rust from [rustup.rs](https://rustup.rs/). See [RustInstall.txt](RustInstall.txt) for platform notes.

## Run

From the repository directory:

```sh
cargo run --release
```

On Windows, you can also run `run.bat`. On Unix-like systems, run `sh run.sh`.

## Cross-compiling

Install the target standard library, then build:

```sh
rustup target add aarch64-unknown-linux-gnu
cargo build --release --target aarch64-unknown-linux-gnu
```

Cross-compiling may also require a platform linker, SDK or C toolchain. A successful cross-build does not prove that the program has been run on the destination hardware.

## Project files

- `Script.rs` — application source.
- `3Dc.txt` — 72 animation frames.
- `Cargo.toml` — package metadata and dependency.
- `RustInstall.txt` — Rust installation notes.
- `run.sh`, `run.bat`, `run.ps1` — convenience launchers.
- `LICENSE` — Apache License 2.0.

## Optional SHA-256 verification

SHA-256 is not required to build or run Cat. If you publish a release, you may optionally publish a checksum beside the release archive so users can verify downloads.

## License

Licensed under the Apache License, Version 2.0. See [LICENSE](LICENSE).
