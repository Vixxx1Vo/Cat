# Cat — 8086 Assembly / DOS

**Port ID:** `ASM_DOS`  
**CPU:** Intel 8086-compatible x86, 16-bit real mode  
**OS/runtime:** MS-DOS, PC DOS or FreeDOS (DOS 2.0+ INT 21h services)  
**Assembler:** NASM, flat binary output  
**Status:** source present; build and emulator runtime verification pending.

This is a native DOS `.COM` program. It uses only BIOS-independent DOS character output through INT 21h/AH=09h and exits through INT 21h/AH=4Ch. The source is intentionally restricted to 8086 instructions.

## Build

Install NASM, then run:

```sh
sh RUN/build.sh
```

Output: `build/CAT.COM`.

## Run

With DOSBox or a real DOS machine:

```sh
sh RUN/run.sh
```

The launcher expects DOSBox and mounts the generated build directory as drive C:.

## Compatibility boundary

This initial smoke program targets 8086 real mode and DOS 2.0+; it does not require a 386, protected mode, DPMI, Windows or Rust. It prints a small static cat and exits. It is not yet the full 72-frame animation player and does not decode CAT1 resources. Memory and hardware runtime measurements are pending.
