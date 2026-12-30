# Cat 🐈

A tiny cross-platform rotating 3D-style ASCII cat for the terminal, written in Rust.

## Features

- 72 pre-rendered ASCII frames for a seamless 360° rotation loop.
- 10 frames per second.
- Portable Rust implementation with no CPU-specific assembly.
- Supported target families include x86, x86_64, ARM64/AArch64 (including Snapdragon X and Apple Silicon) and RISC-V 64-bit (subject to the operating system target and terminal availability).
- Runs on Windows, macOS, Linux and supported BSD systems with a compatible Rust toolchain.
- Press `Q` or `Esc` to quit.
- No network access, telemetry, encryption or background services.

## Architecture and target support

Cat has no architecture-specific code. Rust's target triple selects the CPU architecture, operating system and ABI.

| Platform / device | Rust target |
|---|---|
| 32-bit x86 Linux | `i686-unknown-linux-gnu` |
| x86_64 Linux | `x86_64-unknown-linux-gnu` |
| ARM64 Linux (including Linux devices using Snapdragon) | `aarch64-unknown-linux-gnu` |
| ARM64 Android | `aarch64-linux-android` |
| ARM64 Windows (including Snapdragon X PCs) | `aarch64-pc-windows-msvc` |
| Apple Silicon Macs (M-series) | `aarch64-apple-darwin` |
| Intel Macs | `x86_64-apple-darwin` |
| RISC-V 64-bit Linux | `riscv64gc-unknown-linux-gnu` |
| RISC-V 64-bit Linux, musl | `riscv64gc-unknown-linux-musl` |
| Apple Silicon iPhone/iPad (compile target only) | `aarch64-apple-ios` |
| Apple Silicon iPhone/iPad simulator (Apple Silicon Mac host) | `aarch64-apple-ios-sim` |

The RISC-V targets are real Rust targets. “RISC-A” is a joke name, not a recognized CPU architecture or Rust target.

**Important:** CPU support is not the same as operating-system support. Snapdragon X Windows PCs use the Windows ARM64 target; Snapdragon-based Linux devices use the Linux ARM64 target; Android uses its Android target. Apple Silicon Macs are supported as macOS terminal systems. iPhone/iPad chips are also ARM64. The iOS targets are listed for compilation experiments only: this project is a terminal program, not a signed iOS app, and cannot be launched as a normal standalone terminal process on stock iOS/iPadOS.

Rust target support and tier status can change. See the [official Rust platform support list](https://doc.rust-lang.org/rustc/platform-support.html).

## Requirements

- Rust stable and Cargo.
- A terminal that supports ANSI cursor control.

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

Replace the target with the triple for your destination platform. For example, use `aarch64-pc-windows-msvc` for Snapdragon X Windows PCs, `aarch64-apple-darwin` for M-series Macs, or `riscv64gc-unknown-linux-gnu` for RISC-V Linux. Cross-compiling may also require a platform linker, SDK or C toolchain. A successful cross-build does not prove that the program has been run on the destination hardware.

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
