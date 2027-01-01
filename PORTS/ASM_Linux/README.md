# Cat Assembly — Linux x86-64

**Port ID:** `ASM_Linux` · **OS:** Linux · **ISA:** x86-64 · **ABI:** System V · **Object format:** ELF64  
**Assembler:** NASM · **Status:** source present; CI link verification pending.

This is a native Linux x86-64 syscall smoke port. It is not a Windows/macOS/BSD executable and does not claim portability to other x86 modes.

```sh
sh RUN/build.sh
sh RUN/run.sh
```

The program selects Main/Mini and streams the selected text resource to stdout. It is not yet a timed 72-frame animation player. No 1 KiB or 24 KiB RAM claim is made. Logs are reserved in `RES/LOGS`; crash logging is not wired.
