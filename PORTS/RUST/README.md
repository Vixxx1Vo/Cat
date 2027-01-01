# Rust architecture and target support

Cat's Rust core is architecture-neutral: it uses `core`, static animation data and no CPU-specific assembly. A Rust target is a complete target triple (architecture + vendor + OS + ABI), not merely a bitness label.

## x86-family targets: keep these distinct

- **i686** — 32-bit x86 ISA. This is the conventional 32-bit x86 target family.
- **x86_64** — 64-bit x86 ISA.
- **x86_64-unknown-linux-gnux32** — Linux x32 ABI. This executes the x86-64 instruction set while using the x32 data model (32-bit pointers/long). It is not a 32-bit x86 processor target and does not run on a CPU that lacks x86-64 instructions.

The x32 ABI is a Linux-specific ABI target, not a generic “x32 CPU architecture”. It is tracked separately in CI because it is a distinct Rust target.

## 64-bit non-x86 architectures

These are independent instruction-set architectures. They do not require x86 instructions:

- **AArch64 / ARM64** — `aarch64-*`
- **RISC-V 64** — `riscv64*`
- **LoongArch 64** — `loongarch64-*`
- **PowerPC 64** — `powerpc64*`
- **IBM Z** — `s390x-*`
- **SPARC V9** — `sparc64*`

The exact supported OS/ABI combinations and Rust tier can change. Do not infer support for every CPU in a family from one target triple.

## 32-bit non-x86 architectures

Examples include ARM 32-bit (`arm*`), RISC-V 32-bit (`riscv32*`), and 32-bit PowerPC (`powerpc-*`). These are also distinct ISAs, not x86 compatibility modes.

## Bare-metal and no_std

The shared core is intended to compile without an operating system. CI currently checks the following target families where the Rust stable distribution provides the corresponding components: ARMv6-M/ARMv7-M/ARMv7E-M/ARMv8-M, AArch64 bare-metal, RISC-V 32/64, LoongArch 32/64, s390x, WebAssembly and freestanding x86_64. This is broader than the terminal application matrix. This validates the core only; it does not mean the terminal program can run without an OS, terminal backend, allocator, or platform-specific startup/linker support.

## ISA-generation notes

- **ARMv7-A** Linux is checked with `armv7-unknown-linux-gnueabihf`; Thumb-2 + NEON is separately checked with `thumbv7neon-unknown-linux-gnueabihf`.
- **ARMv7-M** and **ARMv7E-M** microcontroller profiles are checked with `thumbv7m-none-eabi` and `thumbv7em-*`.
- **ARMv8-M** Baseline/Mainline profiles are checked with `thumbv8m.base-none-eabi` and `thumbv8m.main-*`. These are microcontroller profiles, not ARMv8-A.
- **ARMv8-A** is represented by AArch64 targets such as `aarch64-unknown-linux-gnu` and `aarch64-unknown-none`. AArch64 is the 64-bit execution state; this does not imply a dedicated 32-bit ARMv8-A target or universal support for every optional ARM extension.
- **ARMv6** Linux hard-float is separately represented by `arm-unknown-linux-gnueabihf`.

## Support-level policy

Every target must be classified on separate axes:

1. **Rust availability:** Tier 1, Tier 2, or Tier 3 in the official Rust platform list.
2. **Core check:** `cargo check --lib --no-default-features` succeeds.
3. **Application check:** the terminal frontend and its dependencies compile for the target.
4. **Link:** a complete executable links with the required linker/sysroot.
5. **Runtime:** the executable is tested on a matching OS/CPU or a documented emulator.

A successful `cargo check` is not proof of linking or runtime compatibility. Tier 3 targets may need custom target specifications or nightly Rust.

## Discover the targets supported by the installed Rust compiler

Run:

```sh
rustc --print target-list
```

To list targets by architecture prefix:

```sh
rustc --print target-list | sort
```

The compiler's built-in list is the discovery source; the official platform-support page supplies tier and standard-library guarantees. The stable CI matrix is a maintained selection, not the complete compiler target list. A separate scheduled/manual [experimental target sweep](../../.github/workflows/experimental-targets.yml) probes additional Tier 3 and legacy targets using nightly `build-std=core`, including older ARM generations, big-endian ARM/AArch64, SPARC, additional RISC-V, UEFI, WebAssembly, GPU and ESP Xtensa targets. It is explicitly experimental: targets can fail because the upstream compiler lacks a backend, target specification, or required toolchain. A successful core probe still does not prove a frontend, linker, or runtime works.

## Official references

- [Rust platform support and target tiers](https://doc.rust-lang.org/rustc/platform-support.html)
- [Rust target tier policy](https://doc.rust-lang.org/rustc/target-tier-policy.html)
- [Rust target list](https://doc.rust-lang.org/rustc/targets/index.html)


## 1 KiB memory profile

The constrained Rust path must remain no_std and no_alloc: static resources, fixed-size state and caller-provided slices only. Do not use Vec, String, Box or a global allocator in that path. The desktop executable intentionally retains std and crossterm; their process, runtime and terminal allocations are measured separately from the Cat core's 1024-byte budget. Follow the common [memory contract](../MEMORY.md) and publish measured stack/static/scratch usage before claiming 1KIB-VERIFIED.

## Toolchain installation

Install Rust/Cargo with https://rustup.rs/. For a target with a prebuilt standard-library component, add it with rustup target add TARGET. The target triple and target tier must be checked against the official platform list; Tier 3 targets or targets without prebuilt components may require nightly, build-std, a custom linker/sysroot or a vendor toolchain. Never treat the compiler's target-list entry as proof that the full Cat application builds or runs.


## Current Cat implementation

The repository contains a working Rust source tree at `RES/WORK/`:
- `Core.rs` — `no_std` library with borrowed text-frame iteration and a CAT1 packed-resource decoder.
- `Script.rs` — desktop terminal frontend using `std` and `crossterm`.
- `Cargo.toml` — default `terminal` feature enables the executable frontend; `--no-default-features` checks the library without the terminal dependency.

From the repository root, build and run the desktop application:

```sh
cd RES/WORK
cargo run --release
```

Check only the portable library:

```sh
cargo check --lib --no-default-features
cargo test --lib --no-default-features
```

The desktop frontend currently renders the original text resources. CAT1 assets and the no-allocation decoder are present and tested by core unit tests, but the terminal frontend has not yet switched to CAT1.

The stable GitHub Actions matrix in `.github/workflows/ci.yml` separately checks the terminal package target matrix and a `no_std` library target matrix. The scheduled/manual experimental sweep is best-effort and uses `continue-on-error`; it is not evidence that every experimental target succeeds. Always use the workflow matrix and current run logs as the authoritative target list.
