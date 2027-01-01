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


## Implementation status and target metadata

A C99 reference implementation is present at `src/main.c`; `CMakeLists.txt` provides the build target. Build/runtime verification remains pending. All targets below are candidates, not supported platforms.

| Candidate | ISA / width | Typical environment | Candidate toolchain |
|---|---|---|---|
| AVR | AVR 8-bit | bare metal | AVR-GCC |
| 6502 / 65816 | MOS 8/16-bit | bare metal / vintage OS | cc65 |
| Z80 | Z80 8-bit | bare metal / CP/M-like systems | SDCC |
| 8051 | MCS-51 8-bit | bare metal / RTOS | SDCC |
| ARM Cortex-M | ARM Thumb 32-bit | bare metal / RTOS | Arm GNU Toolchain |
| RISC-V MCU | RISC-V 32-bit | bare metal / RTOS | RISC-V GNU toolchain |
| x86 | x86 16/32-bit | DOS / protected-mode OS / desktop | GCC / Clang |

Endianness, ABI, linker script, startup code, SDK and exact compiler version must be specified per concrete target. Do not assign one ABI or byte order to the entire family.

A future implementation must include a real source file, reproducible build command, target-specific input/output backend and memory ledger before its status can advance beyond `PLANNED`. See [the architecture overview](../ARCHITECTURE.md) and [memory contract](../MEMORY.md).


## Source status

A C99 reference implementation is planned for `src/main.c`; this file is not present yet. Do not treat this documentation update as a completed port. A real implementation must stream the canonical text/CAT1 resource, provide bounded buffers, and implement best-effort `CRUSH.log` diagnostics. Build and runtime verification must be recorded separately.


## Build and run

From the repository root: `cmake -S PORTS/C -B build/cat-c`, then `cmake --build build/cat-c`, then `./build/cat-c/cat-c`.

The default resource is `RES/TEXT/3Df.txt` (Main). Pass `RES/TEXT/3Df2.txt` as the first argument to play Mini. Press Q or Esc to stop. The renderer clips output to detected terminal dimensions, including 10×20 terminals.
