# Cat — Z80 Assembly / CP/M

**Port ID:** `ASM_CPM`  
**CPU:** Zilog Z80 (CP/M-compatible machine)  
**OS/runtime:** CP/M 2.2-compatible BDOS console interface  
**Assembler:** Pasmo Z80 assembler  
**Status:** source present; assembler and emulator verification pending.

This is a native CP/M `.COM` program loaded at address `0100h`. It calls the CP/M BDOS entry at address 5, function 9, to print a dollar-terminated string. The implementation uses Z80 instructions and is not an 8080 binary.

## Build

Install Pasmo and run:

```sh
sh RUN/build.sh
```

Output: `build/CAT.COM`.

## Run

Copy `CAT.COM` to a CP/M disk image and launch it from a CP/M 2.2-compatible emulator or physical Z80 CP/M machine:

```text
A>CAT
```

## Compatibility boundary

This initial smoke test is for Z80-based CP/M systems. CP/M also ran on 8080/8085 processors, but Z80-specific source is not automatically compatible with those CPUs; a separate 8080 instruction-subset backend is required. The program prints a static cat and does not yet decode CAT1 or animate the 72 shared frames. Memory measurements are pending.
