# Cat operating-system port matrix

This document separates operating-system compatibility from CPU/ISA compatibility. A Rust compiler target, a C compiler, or an emulator existing for an OS does not mean Cat already runs there.

## Port directory contract

A concrete port directory has exactly one language and one execution OS/runtime:

- `C_Linux`, `C_Windows`, `C_FreeBSD`, `C_OpenBSD`
- `CPP_Linux`, `CPP_Windows`, `CPP_Haiku`
- `ASM_DOS`, `ASM_C64`, `ASM_Linux`
- `BASIC_Windows`, `BASIC_Linux`, `BASIC_Windows95`
- `C_OS2`, `ASM_CPM`, `BASIC_CPM`, `Rust_UEFI`, `Forth_OpenFirmware`

Never put two operating systems in one port directory. A CPU family is not an OS. Firmware and bare-metal targets use their execution environment as the suffix (for example `Rust_UEFI`, `ASM_C64`).

The official `RUN/Windows`, `RUN/Linux`, `RUN/BSD` and `RUN/macOS` launchers are for the primary Rust application only. C, C++, Assembly, BASIC, JavaScript and Forth ports are launched only from their own `PORTS/<Language>_<OS>/RUN` directory.

## Current OS port status

| OS / runtime | Modern or historical | Candidate port IDs | Status |
|---|---|---|---|
| Windows 10/11, Server | Modern | `Rust_Windows`, `C_Windows`, `CPP_Windows`, `BASIC_Windows` | Rust launcher plus C/C++/BASIC source ports |
| Windows 95 | Historical | `BASIC_Windows95`, `ASM_Windows95`, `C_Windows9x` | QBASIC DOS-VM source smoke test; interpreter/runtime pending |
| Windows 98 / ME | Historical | `BASIC_Windows98`, `C_Windows9x`, `ASM_Windows9x` | Planned; Win9x API and DOS VM differences require testing |
| Windows NT 4.0 / 2000 / XP | Historical | `C_WindowsNT`, `CPP_WindowsNT`, `ASM_WindowsNT` | Frozen compiler/runtime matrix required |
| Linux (glibc/musl) | Modern | `Rust_Linux`, `C_Linux`, `CPP_Linux`, `ASM_Linux`, `BASIC_Linux` | Rust launcher plus native source ports |
| Linux kernel 2.4 / 2.6 / 3.x / 4.x / 5.x / 6.x | Historical-to-current kernel generations | Existing Linux port with compatibility build profiles | Planned ABI/API test matrix; kernel generations are not separate OS families or CPU architectures |
| macOS (Intel/Apple Silicon) | Modern | `Rust_macOS`, `C_macOS`, `CPP_macOS` | Rust launcher; other ports planned |
| Classic Mac OS 7–9 | Historical | `C_ClassicMacOS`, `ASM_ClassicMacOS` | 68k/PPC ABI and old SDKs required |
| FreeBSD | Modern | `Rust_FreeBSD`, `C_FreeBSD`, `CPP_FreeBSD` | Rust target families; native C/C++ ports planned |
| NetBSD | Modern | `Rust_NetBSD`, `C_NetBSD` | Rust targets vary by architecture; ports planned |
| OpenBSD | Modern | `Rust_OpenBSD`, `C_OpenBSD` | Rust targets are Tier 3; no official prebuilt target components |
| DragonFly BSD | Modern | `C_DragonFlyBSD`, `CPP_DragonFlyBSD` | Toolchain/runtime verification required |
| Solaris 11.4 | Modern/enterprise legacy | `Rust_Solaris`, `C_Solaris`, `CPP_Solaris` | Rust Tier 2 targets exist; no official rustup prebuilt components |
| illumos | Modern/enterprise | `Rust_illumos`, `C_illumos` | x86_64 Rust target available; port planned |
| Android | Modern | `Rust_Android`, `C_Android`, `CPP_Android` | Rust targets exist; app packaging and terminal UX differ |
| iOS | Modern | `Rust_iOS`, `C_iOS`, `CPP_iOS` | SDK/app bundle required; no normal terminal launcher |
| OpenHarmony | Modern | `Rust_OpenHarmony`, `C_OpenHarmony` | Rust target variants exist; runtime/package integration pending |
| Fuchsia | Modern | `Rust_Fuchsia`, `C_Fuchsia` | Target/toolchain and component packaging need validation |
| Redox OS | Modern/experimental | `Rust_Redox`, `C_Redox` | Rust targets exist for selected architectures; runtime validation pending |
| QNX Neutrino | Modern/embedded | `Rust_QNX`, `C_QNX` | SDK, target triple and licensed toolchain requirements |
| VxWorks | Embedded/industrial | `Rust_VxWorks`, `C_VxWorks` | BSP/SDK and ABI-specific validation |
| NuttX | Embedded/RTOS | `Rust_NuttX`, `C_NuttX` | MCU/board-specific port; no desktop terminal assumptions |
| WASI | Modern portable runtime | `Rust_WASI`, `C_WASI` | WASI Preview 1/2/3 are distinct runtimes, not browser JavaScript |
| MS-DOS / PC DOS / FreeDOS | Historical/current hobbyist | `ASM_DOS`, `C_DOS`, `BASIC_DOS` | 8086 real-mode ASM source present; NASM CI build configured; DOS runtime pending |
| OS/2 Warp 4 / eComStation / ArcaOS | Historical/maintained niche | `C_OS2`, `CPP_OS2`, `ASM_OS2` | 32-bit x86 C console source present; Open Watcom build/runtime pending |
| CP/M 2.2 | Historical / retro-computing | `ASM_CPM`, `BASIC_CPM` | Z80 assembly and MBASIC-compatible source present; build/interpreter tests pending |\n| BeOS / Haiku | Historical/modern niche | `C_Haiku`, `CPP_Haiku` | Haiku has current toolchains; BeOS compatibility is separate |
| RISC OS | Historical/maintained niche | `C_RISCOS`, `ASM_RISCOS` | ARM ABI and desktop/CLI backend required |
| AmigaOS 3.x / 4.x | Historical/maintained niche | `C_AmigaOS3`, `C_AmigaOS4`, `ASM_AmigaOS` | 68k and PowerPC are separate targets |
| AIX | Enterprise legacy | `C_AIX`, `CPP_AIX` | POWER ABI and toolchain required |
| HP-UX | Enterprise legacy | `C_HPUX` | PA-RISC and Itanium are separate architectures |
| IRIX | Historical UNIX | `C_IRIX`, `CPP_IRIX` | MIPS ABI and archived SDK required |
| MINIX 3 | Educational/legacy | `C_MINIX` | POSIX subset and target availability need checking |
| Plan 9 | Research/legacy | `C_Plan9` | Different process, terminal and filesystem conventions |
| OpenVMS | Enterprise legacy | `C_OpenVMS` | Compiler and runtime availability require separate research |
| Open Firmware / IEEE 1275 | Firmware runtime | `Forth_OpenFirmware` | Forth client interface; not a normal OS process |

## Legacy CPU assignment (first implementation wave)

| CPU / ISA | Historical execution target | Planned or present port | Notes |
|---|---|---|---|
| 8086 / 8088 | MS-DOS / PC DOS / FreeDOS | `ASM_DOS` | 16-bit real mode; source present, NASM CI build configured |
| 80286 | DOS real mode / OS/2 1.x | `ASM_DOS`, future `C_OS2` profile | 286 is not required by the 8086 code; OS/2 32-bit port is not a 286 target |
| 80386+ | Windows 95 DOS VM | `BASIC_Windows95` | 16-bit QBASIC interpreter hosted by Win95 DOS VM; Win95 itself needs 386-class hardware |
| 6502 / 6510 | Commodore 64 | `ASM_C64` | Native PRG; smoke display only |
| Z80 | CP/M, ZX Spectrum-class systems | `ASM_CPM`, `BASIC_CPM` | CP/M Z80 assembly and BASIC source present; runtime pending. Spectrum is a separate machine backend.
| 68000 | AmigaOS 3.x / Classic Mac OS | future `C_AmigaOS3`, `C_ClassicMacOS` | 68k ABI and SDK needed |
| 6809 | OS-9 / FLEX / CoCo | future `ASM_OS9` | Specialist assembler and target console required |
| 8080 / 8085 | CP/M | future `ASM_CPM_8080` | Separate 8080/8085 source required; current `ASM_CPM` is Z80-only |

## Legacy OS freeze policy

Historical ports are intentionally allowed to be frozen after their toolchain and test environment are captured. A frozen port must pin compiler versions, assembler/linker, emulator version and required SDKs. It must not silently inherit current dependencies or claim security updates. The modern Rust launchers must not be made dependent on these legacy toolchains.

## Architecture and launcher rules

- Windows, Linux and BSD launchers use the host Rust target reported by `rustc -vV`; they do not hardcode x86_64.
- `--list-targets` lists triples known to the installed compiler, not necessarily targets with a prebuilt `std` component.
- `--target TRIPLE` selects an installed Rust target. A foreign target is build-only unless the user runs the resulting binary in a matching machine/emulator.
- `--build-only` suppresses execution even for a native target.
- BSD target availability differs between FreeBSD, NetBSD, OpenBSD and DragonFly BSD. Never label the entire family supported because one FreeBSD target builds.
- Solaris and some Tier 3 targets may need a custom Rust toolchain, linker, sysroot or vendor SDK instead of `rustup target add`.

## Memory profiles

The desktop and OS ports do not inherit the embedded 24 KiB profile automatically. Every port declares one of the explicit budgets in [MEMORY.md](MEMORY.md): 1 KiB core, 24 KiB embedded, or 1 MiB embedded. A port must publish a measured Cat-owned memory ledger; OS, firmware, libc, terminal, RTOS and device-driver memory stays separate.

## Source of target facts

Rust target tiers and target-component availability change over time. Check the [official Rust platform support table](https://doc.rust-lang.org/rustc/platform-support.html) before adding a target to the stable CI matrix. For historical systems, the compiler's existence is only the first step: the exact ABI, C runtime, terminal, storage and emulator must also be verified.
