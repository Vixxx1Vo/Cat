# Cat C99 — Windows

**Port ID:** `C_Windows`  
**OS:** Windows 10/11 and Windows Server (x86/x64; ARM64 requires a native ARM64 C toolchain and separate validation).  
**Language:** ISO C99.  
**Status:** source copied into an OS-specific port; CI build verification pending.

This directory is a standalone Windows port. It does not belong to the official Rust launcher tree.

## Build and run

Requirements: CMake 3.16+ and Visual Studio Build Tools/MSVC or a compatible C99 compiler.

```powershell
.\RUN\build.ps1
.\RUN\run.ps1
```

The program loads Main/Mini frames from `RES/TEXT`; it does not embed the animation in the executable. Windows console input and screen-size APIs are used on this target.

## Memory

The 24 KiB profile is not automatically applied to this desktop port. The strict 1 KiB Cat-owned RAM and ESP-specific 24 KiB/1 MiB ceilings are separate profiles; this Windows process has not been measured against either. OS, CRT and terminal memory are reported separately.

## Structure

`RES/TEXT`, `RES/WORK`, `RES/LOGS` and `RUN` are self-contained in this directory. `RES/LOGS/latest.log` is reserved; runtime crash logging is not yet wired.
