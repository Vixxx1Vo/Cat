# Cat — 6502 Assembly / Commodore 64

**Port ID:** `ASM_C64`  
**CPU:** MOS 6510 (6502-compatible), 8-bit  
**OS/runtime:** Commodore 64 KERNAL/BASIC environment  
**Assembler/toolchain:** ca65 / cc65  
**Status:** source present; build and VICE runtime verification pending.

This is a native C64 PRG program, not a DOS/Windows/Linux executable. It writes screen codes directly to the C64 text screen and uses the KERNAL keyboard routine to wait for a key. The initial port is a compatibility smoke test showing the cat on a 40×25 character display; it is not yet the full 72-frame 10 FPS animation.

## Build

Install cc65 (includes ca65 and cl65), then run:

```sh
sh RUN/build.sh

To run it in VICE (requires `x64sc` or `x64`):

```sh
sh RUN/run.sh
```
```

Output: `build/cat-c64.prg`. Load it in VICE or on a real C64 using a suitable storage device.

## Memory

This initial screen-only demo does not claim 1 KiB or 24 KiB conformance. C64 screen/color RAM and KERNAL/BASIC memory are platform-owned; Cat state is small but not yet measured. Full animation requires a compact frame representation and bounded decoding rather than copying all 72 text frames into the C64's 64 KiB address space.
