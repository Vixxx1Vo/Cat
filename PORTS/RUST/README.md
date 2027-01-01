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

The shared core is intended to compile without an operating system. Representative CI targets include Cortex-M, RISC-V bare-metal and freestanding x86_64. This validates the core only; it does not mean the terminal program can run without an OS, terminal backend, allocator, or platform-specific startup/linker support.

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

The compiler's built-in list is the discovery source; the official platform-support page supplies tier and standard-library guarantees. We deliberately avoid maintaining a hand-written claim that every Rust target is supported by Cat.

## Official references

- [Rust platform support and target tiers](https://doc.rust-lang.org/rustc/platform-support.html)
- [Rust target tier policy](https://doc.rust-lang.org/rustc/target-tier-policy.html)
- [Rust target list](https://doc.rust-lang.org/rustc/targets/index.html)
