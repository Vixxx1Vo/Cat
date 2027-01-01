# Cat in C

**Status:** planned reference port.

## Intended targets

C is the baseline option for small systems and legacy hardware. Candidate families include AVR 8-bit, 6502, Z80, 8051, PIC, MSP430, ARM Cortex-M, embedded RISC-V, x86 real/protected mode and desktop targets. Each compiler/CPU/OS combination must be recorded and tested independently.

## Toolchains and support packages

- GCC: https://gcc.gnu.org/
- Clang/LLVM: https://clang.llvm.org/
- SDCC (8051, Z80 and other small targets): https://sdcc.sourceforge.net/
- AVR GCC: https://gcc.gnu.org/wiki/avr-gcc
- cc65 (6502 family): https://cc65.github.io/

Install the matching cross-compiler, assembler, linker and target libraries from the official toolchain distribution or OS package manager. Record exact package names and versions in target-specific instructions.

## Memory

Follow ../MEMORY.md: static const resources in ROM, fixed-width state, caller-owned fixed buffers, and no heap calls in the constrained profile. Use linker maps and stack-usage reports to prove the budget.

## Input/output

Provide a backend for terminal, text video, framebuffer, serial console, LCD or character display. Map available keys/buttons to ../INPUT.md.

No CPU or OS above is supported until a target-specific build and runtime test exists.
