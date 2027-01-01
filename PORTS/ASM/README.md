# Cat in Assembly

**Status:** experimental/planned; no universal assembly port is implied.

Assembly is considered for systems where a C compiler/runtime is unavailable or too large. Candidate ISAs include 6502, 65816, Z80, 8080/8085, 8086, 6800/6809, 68000, AVR, 8051, ARM, RISC-V and selected DSPs.

## Toolchains

- NASM: https://www.nasm.us/
- GNU Binutils: https://www.gnu.org/software/binutils/
- ca65/cc65: https://cc65.github.io/
- sjasmplus (Z80): https://github.com/z00m128/sjasmplus

Choose assembler, linker and emulator for the exact machine. A toolchain link is not proof every listed ISA is supported by it.

## Memory

Define every byte: code/data placement, stack reservation, state, input and one bounded decode/render buffer. Keep frames in ROM/Flash/cartridge storage and render incrementally. Cat-owned mutable footprint must remain within 1024 bytes for the constrained profile. See ../MEMORY.md.

Each port must specify CPU model, assembler syntax, memory map, video/input hardware and emulator or hardware test.


## Implementation status

A NASM Linux x86-64 smoke source is present at `x86_64-linux/cat.asm`; other ISA-specific implementations remain planned. Every ISA in the candidate list is exploratory; there is no universal assembler that accepts one source file for all of them.

A concrete port must identify the exact CPU model and instruction set (including extensions), assembler syntax, object format, ABI/calling convention, memory map, OS/firmware entry point, linker and emulator/hardware. Examples:
- 6502: ca65 syntax and a specific machine memory map.
- Z80: sjasmplus or another named assembler and a CP/M or bare-metal entry contract.
- x86: distinguish 8086 real mode, 32-bit protected mode and x86-64 long mode.
- ARM: distinguish application-profile A/R and microcontroller-profile M; specify ARM/Thumb state.
- RISC-V: specify XLEN and required extensions such as `I`, `M`, `A`, `C`, and ABI.

Until those artifacts and a reproducible test exist, status remains `PLANNED`. See [architecture overview](../ARCHITECTURE.md) and [memory contract](../MEMORY.md).


## Source status

No assembly source is currently present. Assembly remains per-ISA work; a real port must identify the exact CPU, assembler, object format, ABI, memory map and runtime entry point. Persistent `CRUSH.log` support is only possible where a writable filesystem or firmware storage API exists.
