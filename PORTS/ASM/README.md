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
