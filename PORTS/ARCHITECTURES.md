# Cat architecture and compiler target inventory

This is a discovery and implementation roadmap, not a claim that every listed target already runs Cat. It combines targets exposed by Rust, LLVM/Clang, GCC/binutils, specialist embedded toolchains, firmware projects and emulators. Upstream lists change over time.

## Project rule

**Rust is the primary language and reference implementation.** Keep shared animation rules, frame selection and CAT1 resource decoding in the Rust core wherever the target supports the required execution model. Where Rust has no usable backend or runtime, create a native C, C++, assembly, BASIC or Forth port that consumes the same canonical resources and passes common behavior tests.

## Discovery references

- Rust target triples and tier guarantees: https://doc.rust-lang.org/rustc/platform-support.html
- LLVM targets and object formats: https://llvm.org/docs/CodeGenerator.html
- GCC target-specific notes: https://gcc.gnu.org/install/specific.html
- QEMU system/user emulation: https://www.qemu.org/docs/master/about/emulation.html
- U-Boot architecture support: https://docs.u-boot.org/en/latest/
- ca65 6502/65C02/65816 assembler: https://cc65.github.io/doc/ca65.html

## Candidate CPU/ISA families

### General-purpose CPUs
- x86: 8086/8088, 80186, 80286, 80386, 80486, Pentium/i586, i686. Separate 16-bit real mode, 32-bit protected mode and x86-64 long mode.
- x86-64 / AMD64 / Intel 64; track LP64 and Linux x32 ILP32 as ABIs, not separate ISAs.
- ARM: ARMv4T, ARMv5TE, ARMv6, ARMv7-A/R/M, ARMv8-A/R/M, ARMv9-A. Distinguish A/R/M profiles, AArch32, Thumb/Thumb-2 and AArch64.
- RISC-V: RV32I/RV32E/RV32IMAC/RV32IMAF[C]/RV32GC; RV64I/RV64IMAC/RV64GC and extension profiles. Record M/A/F/D/C/V and Z* extensions separately.
- MIPS I–V, MIPS32, MIPS64, microMIPS and endian variants.
- PowerPC/PPC32, PPC64, PPC64LE and feature profiles such as AltiVec/VSX.
- IBM System/370 and System z / s390x.
- SPARC V8 and SPARC V9 / SPARC64.
- DEC Alpha; PA-RISC/HPPA; Motorola 68k/m68k and ColdFire.
- SuperH / SH-2 / SH-3 / SH-4; LoongArch32/64.
- ARC / ARCv2 / ARC HS; C-SKY; MicroBlaze; Nios II; OpenRISC.
- Xtensa (including ESP32 variants; configured cores are not interchangeable).
- Renesas RX; Infineon TriCore; Qualcomm Hexagon DSP; NEC VE / SX-Aurora; XCore and other specialist soft cores when a maintained toolchain exists.

### Microcontrollers and legacy CPUs
- AVR 8-bit; 8051/MCS-51; Z80/eZ80.
- 8086/8088 real-mode x86, 80186 and 80286; distinguish DOS `.COM`/`.EXE` real-mode programs from 386+ protected-mode DOS extenders and Win9x DOS VMs.
- Intel 8080/8085 and Z80 are separate instruction sets; CP/M BDOS compatibility does not make their binaries interchangeable.
- 8086/8088 real-mode x86, 80186 and 80286; distinguish DOS .COM/.EXE real-mode programs from 386+ protected-mode DOS extenders and Win9x DOS VMs.
- Intel 8080/8085 and Z80 are separate instruction sets; CP/M BDOS compatibility does not make their binaries interchangeable.
- MOS 6502, 65C02 and WDC 65816 (e.g. C64, Apple II, Atari, Commander X16 and SNES-class targets, each with a separate machine backend).
- Motorola 6800/6809; Intel 8080/8085.
- PIC 8/16/32-bit families; MSP430; STM8; RL78; V850; H8/300.
- CRIS; M32R; Blackfin; TI C6000/C6x DSP.
- Add other MCU families only when a maintained compiler/assembler and a real target environment are identified.

### First legacy port implementations
- `ASM_DOS`: NASM flat-binary `.COM` smoke test for 8086 real mode and DOS INT 21h. Source is present; build/emulator validation pending.
- `BASIC_Windows95`: QBASIC text-mode smoke test running as a 16-bit DOS application inside the Windows 95 DOS VM. This does not imply Windows 95 supports 8086/286 CPUs.
- `ASM_C64`: ca65 6502/6510 Commodore 64 smoke test; full animation remains pending.
- `C_OS2`: 32-bit x86 OS/2 console smoke test using Open Watcom; compiler/link/runtime validation pending.

### First legacy port implementations
- `ASM_DOS`: NASM flat-binary `.COM` smoke test for 8086 real mode and DOS INT 21h. Source is present; CI build configured, DOS runtime validation pending.
- `BASIC_Windows95`: QBASIC text-mode smoke test running as a 16-bit DOS application inside the Windows 95 DOS VM. This does not imply Windows 95 supports 8086/286 CPUs.
- `ASM_CPM`: Z80 CP/M BDOS function 9 smoke test. Source is present; Pasmo build and emulator validation pending.
- `BASIC_CPM`: MBASIC-compatible text-output source for CP/M. Interpreter/runtime verification pending.
- `ASM_C64`: ca65 6502/6510 Commodore 64 smoke test; full animation remains pending.
- `C_OS2`: 32-bit x86 OS/2 console smoke test using Open Watcom; compiler/link/runtime validation pending.

### GPU, accelerator and virtual instruction targets
- NVIDIA PTX/NVPTX; AMDGPU; SPIR-V; BPF/eBPF; WebAssembly; DirectX shader targets.
- These are not ordinary terminal CPUs. A GPU or virtual ISA only qualifies if we define a meaningful host/display/input interface. BPF is not a standalone userspace terminal platform.

## Toolchain coverage

| Toolchain | Useful target families | Important limitation |
|---|---|---|
| Rust/rustc/LLVM | Rust's official and experimental targets; no_std bare metal | Tier 1/2/3 are different guarantees; many 8-bit legacy CPUs have no Rust target |
| C/GCC | Broad general-purpose, embedded and legacy coverage | Startup, libc/newlib/picolibc, linker scripts and board support vary |
| C/Clang-LLVM | ARM/AArch64, x86, RISC-V, MIPS, PowerPC, SystemZ, AVR, MSP430, Hexagon, LoongArch and other LLVM backends | Backend presence does not guarantee ABI, linker, libc or board support |
| C++ | Most targets with a viable C++ ABI/runtime | Exceptions, RTTI, standard library and memory costs may be unavailable or excessive |
| Assembly | Any ISA with a maintained assembler and documented ABI | Each ISA and execution mode needs its own backend |
| BASIC | QB64-PE desktop and specialist retro interpreters/compilers | No universal BASIC cross-compiler |
| Forth | Open Firmware and Forth-capable embedded/retro environments | Words, dictionary and I/O are environment-specific |
| WebAssembly | Browser, WASI and embedded WASM runtimes | Requires a host runtime; not bare metal by itself |

## Additional candidates surfaced by emulator and firmware ecosystems

QEMU documents emulation for Alpha, Arm/AArch64, AVR, Hexagon user-mode, HPPA, x86, LoongArch, m68k, MicroBlaze, MIPS, OpenRISC, PowerPC, RISC-V, RX, s390x, SH4, SPARC, TriCore and Xtensa. U-Boot documents ARC, ARM, m68k, MicroBlaze, MIPS, Nios II, PowerPC, RISC-V, Sandbox, SuperH, x86 and Xtensa. LLVM adds specialist backends such as BPF, C-SKY, Lanai, MSP430, NVPTX, VE and XCore. These lists are complementary, not identical.

## Priority groups

- **A — expand current CI:** x86/i686/x86_64, ARM/AArch64, RISC-V 32/64, LoongArch64, PowerPC 32/64, s390x, SPARC64, MIPS32/64, m68k, Xtensa, AVR, WebAssembly and UEFI.
- **B — specialist toolchains/emulators:** ARC, MicroBlaze, Nios II, OpenRISC, SuperH, RX, TriCore, MSP430, Hexagon, PA-RISC, Alpha, 8051, Z80, 6502/65C02/65816, 6800/6809, 8080/8085, PIC and STM8.
- **C — accelerator/virtual targets:** NVPTX, AMDGPU, SPIR-V, BPF, VE and less common LLVM backends. These need a defined host-side interface.

This is a planning order, not a claim that all compiler backends are available in stable packaged toolchains.

## Required record for each concrete target

Record ISA/CPU variant/bitness/endianness/extensions; compiler and exact version; target triple and ABI; object format and linker; OS/RTOS/firmware/bare-metal environment; board/machine and memory map; reproducible build command; emulator or hardware runtime test; input/display backend; memory measurements.

## Verification policy

- DISCOVERED — upstream documentation lists the target.
- TOOLCHAIN-AVAILABLE — exact compiler can be installed and invoked.
- SOURCE-PRESENT — Cat source exists.
- BUILD-VERIFIED — target compile succeeds.
- LINK-VERIFIED — final binary/image links.
- EMULATOR-TESTED — Cat actually runs in a named emulator.
- HARDWARE-TESTED — Cat actually runs on named physical hardware.
- 1KIB-VERIFIED — measured Cat-owned mutable RAM is <= 1024 bytes.

A cargo check is not a link test. A linked binary is not a runtime test. A QEMU CPU model does not prove a real board's firmware, graphics or input support.

## Implementation boundary

The Rust no_std core is portable logic, not a universal bootable binary. Every bare-metal, BIOS, UEFI, RTOS and MCU environment needs its own startup/entry layer, memory map, output backend, timer and input implementation. For targets without Rust support, native ports must preserve the CAT1 resource format and common behavior contract.


## Rust target additions verified against the current upstream platform table

The upstream Rust platform table is a moving target list, not a promise that Cat itself works on every entry. The following candidates were missing from earlier project inventories and should be tracked explicitly:

### Additional desktop/server OS and ABI targets
- Windows: `aarch64-pc-windows-gnullvm`, `x86_64-pc-windows-gnullvm`, `i686-pc-windows-gnullvm`, and `arm64ec-pc-windows-msvc` (Arm64EC is a distinct Windows ABI, not a synonym for ordinary AArch64).
- Linux: `i586-unknown-linux-gnu`, `i586-unknown-linux-musl`, `loongarch64-unknown-linux-musl`, `powerpc64-unknown-linux-musl`, `powerpc64le-unknown-linux-musl`, and `riscv64a23-unknown-linux-gnu` (the latter requires newer kernel/glibc baselines than generic RV64GC).
- BSD: `i686-unknown-freebsd` and `aarch64-unknown-freebsd` are Tier 2; NetBSD also has `i686-unknown-netbsd`, `i586-unknown-netbsd` and `x86_64-unknown-netbsd`; OpenBSD's `aarch64`, `i686`, `powerpc64`, `riscv64gc`, `sparc64` and `x86_64` targets are Tier 3 and require custom toolchains/sysroots.
- Solaris/illumos: `x86_64-pc-solaris`, `sparcv9-sun-solaris`, `x86_64-unknown-illumos`, and the Tier 3 `aarch64-unknown-illumos`.
- Other OS families: OpenHarmony (`aarch64-unknown-linux-ohos`, `armv7-unknown-linux-ohos`, `x86_64-unknown-linux-ohos`, `loongarch64-unknown-linux-ohos`), Redox (`x86_64-unknown-redox`, `aarch64-unknown-redox`), Fuchsia (`x86_64-unknown-fuchsia`, `aarch64-unknown-fuchsia`), QNX (`aarch64-unknown-qnx`, `aarch64-unknown-nto-qnx710`), VxWorks (`aarch64-wrs-vxworks`), and NuttX (`aarch64-unknown-nuttx`, `armv7a-nuttx-eabihf`).

### Additional firmware and freestanding targets
- Rust UEFI targets: `i686-unknown-uefi`, `x86_64-unknown-uefi`, `aarch64-unknown-uefi`. These produce UEFI-oriented PE/COFF output. A first `Rust_UEFI` x86_64 source port is now present; IA32/AArch64 app builds and firmware runtime tests remain pending.
- `arm64ec-pc-windows-msvc` is a Windows hybrid ABI target; do not treat it as generic ARM64.
- Apple platform targets now include additional iOS/tvOS/watchOS/visionOS and simulator variants. They are separate application SDK targets, not additions to the desktop macOS launcher.
- WASI Preview 3 (`wasm32-wasip3`) and threaded WASI Preview 1 (`wasm32-wasip1-threads`) are separate runtime profiles. The browser JavaScript port is not a WASI binary.

The official Rust table distinguishes Tier 1, Tier 2 and Tier 3. Tier 1 is continuously built and tested by Rust; Tier 2 is built but not necessarily tested; Tier 3 may lack official prebuilt components. Cat CI should only add a target to the stable matrix when the required component is installable and the project has a compatible linker/sysroot. Tier 3 targets belong in an experimental workflow until that is proven.

Reference: https://doc.rust-lang.org/rustc/platform-support.html (checked 2027-01-01).
