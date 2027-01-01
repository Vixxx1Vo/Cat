# Cat — C / OS/2

**Port ID:** `C_OS2`  
**Language:** C99-compatible subset  
**Initial CPU/ABI:** 32-bit x86, OS/2 32-bit ABI  
**OS:** OS/2 Warp 4 / later compatible OS/2 systems (ArcaOS requires separate validation)  
**Toolchain:** Open Watcom C/C++ (OS/2 target)  
**Status:** source present; compiler/link/runtime verification pending.

This is a native OS/2 console application candidate, separate from all Windows and Linux C ports. It currently uses standard C console output only and is a static smoke test, not the full 72-frame player.

## Build

Install an Open Watcom release with its OS/2 target enabled, initialize its environment, then run:

```sh
sh RUN/build.sh
```

The script invokes `wcl` with the OS/2 target. Exact linker/runtime behavior must be confirmed against the installed Open Watcom release and target SDK.

## Run

Copy `build/CAT.EXE` to an OS/2 system and run it from an OS/2 command prompt. Native runtime verification is pending.

## Architecture boundary

The first target is 32-bit x86 OS/2. This does not claim 16-bit OS/2 support, 16-bit 286 compatibility, or PowerPC/ARM support. Those require separate compiler/ABI builds and, if justified, separate source configurations. No Rust runtime is required.

The port does not yet load the shared CAT1 resource; memory use is not measured and no 1 KiB claim is made.
