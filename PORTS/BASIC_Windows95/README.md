# Cat — BASIC / Windows 95 DOS environment

**Port ID:** `BASIC_Windows95`  
**Language:** Microsoft/QBASIC-compatible BASIC (QBASIC 1.1 or compatible 16-bit QBASIC syntax)  
**Execution environment:** Windows 95 DOS prompt / MS-DOS virtual machine  
**Initial CPU target:** 16-bit x86 DOS interpreter (exact minimum CPU baseline depends on the QBASIC build; Windows 95 itself requires a 386-class CPU)  
**Status:** source present; interpreter/runtime verification pending.

This is deliberately separate from `BASIC_Windows` (QB64-PE on modern Windows). The initial implementation is a tiny text-mode compatibility test intended to run under a 16-bit QBASIC interpreter inside Windows 95's DOS environment. It does not claim to be a native Win32 application and it is not the full 72-frame player.

## Requirements

- Windows 95 with its MS-DOS prompt / DOS virtual machine.
- A compatible 16-bit QBASIC interpreter, such as QBASIC 1.1. The interpreter is not bundled.
- A CPU/VM capable of running the interpreter's 16-bit x86 code.

## Run

Copy `RES/WORK/cat.bas` and the QBASIC interpreter to the same directory, then run:

```bat
qbasic /run cat.bas
```

From the port directory in the Windows 95 DOS prompt, run `RUN\run.bat` after placing `QBASIC.EXE` on PATH.

## Compatibility boundary

Windows 95 is a 32-bit 386-class operating system. The BASIC interpreter is a 16-bit DOS program running through the DOS virtual machine; this does not mean Windows 95 itself runs on an 8086/286. The initial port uses only text-mode output and keyboard input. No Win32 API, protected-mode driver, sound or graphics acceleration is required.

The source is self-contained and does not yet decode the shared CAT1/72-frame resource. Cat-owned memory use has not been measured; no 1 KiB claim is made.
