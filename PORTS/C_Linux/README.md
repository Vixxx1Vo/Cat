# Cat C99 — Linux

**Port ID:** `C_Linux`  
**OS:** Linux (glibc/musl distributions; x86, x86-64, ARM, AArch64 and other C-compiler targets subject to toolchain/runtime validation).  
**Language:** ISO C99.  
**Status:** source copied into an OS-specific port; CI build verification pending.

This directory is a standalone Linux port. It does not belong to the official Rust launcher tree.

## Build and run

Requirements: CMake 3.16+, GCC or Clang with C99 support.

```sh
sh RUN/build.sh
sh RUN/run.sh
```

The program loads Main/Mini frames from `RES/TEXT`; it does not embed the animation in the executable. It uses POSIX terminal APIs and Linux-compatible userspace interfaces. The current implementation is a desktop terminal player, not a Linux kernel module or bootloader.

## Memory

The 24 KiB profile is not automatically applied to this desktop port. The strict 1 KiB Cat-owned RAM and ESP-specific 24 KiB/1 MiB ceilings are separate profiles; this Linux process has not been measured against either. OS, libc and terminal memory are reported separately.

## Structure

`RES/TEXT`, `RES/WORK`, `RES/LOGS` and `RUN` are self-contained in this directory. `RES/LOGS/latest.log` is reserved; runtime crash logging is not yet wired.
