# Cat — Assembly ports

Assembly is maintained per ISA and ABI; there is no universal assembly source.

## Current implementation: NASM Linux x86-64

- `RES/TEXT/3Df.txt` — full Main animation resource.
- `RES/TEXT/3Df2.txt` — full Mini animation resource.
- `RES/WORK/x86_64-linux/cat.asm` — NASM Linux x86-64 resource-streaming smoke program.
- `RUN/build.sh`, `RUN/run.sh` — assemble/link and run.
- `RES/LOGS/latest.log` — reserved per-port diagnostic log location; crash-log wiring will follow when the log files are supplied.

From this directory:

```sh
sh RUN/build.sh
sh RUN/run.sh
```

Requires NASM and GNU binutils. The current smoke program asks for Main or Mini and streams the selected file to stdout. **It is not yet a timed 72-frame animation player.** Its target is specifically Linux x86-64 using the System V ABI and ELF64 syscalls.

## Future ISA ports

Candidate families include 6502/65816, Z80, 8080/8085, 8086, 6800/6809, 68000, AVR, 8051, ARM and RISC-V. Each needs its own source, assembler syntax, object format, ABI, memory map, I/O backend and verification evidence. See [the common architecture](../ARCHITECTURE.md) and [memory rules](../MEMORY.md).
