# Cat platform ports

Every port is independently selectable. Users download only the language, architecture and platform package they need.

## Required port metadata

Each port must document language/compiler and official download page; CPU/ISA, bitness and endianness; OS or bare-metal environment; ABI/target; SDK, linker, sysroot and package installation; input/output backend; RAM budget and measurement; build/run steps; and support status.

A language being available for a CPU does not mean this Cat port is implemented or tested there.

## Port families

- Rust — desktop terminal and portable no_std core: RUST/
- C — legacy CPUs, RTOS and bare metal: C/
- C++ — embedded and desktop: CPP/; ESP implementation: ESP/CPP/
- Assembly — constrained and legacy targets: ASM/
- BASIC — historical microcomputers: BASIC/
- Espressif chips and firmware: ESP/
- JavaScript browser edition: ESP/JS/

## Shared memory contract

See MEMORY.md. The hard limit is 1024 bytes of Cat-owned runtime RAM. ROM, Flash, disk and package size are not capped. OS/runtime/terminal/driver allocations are reported separately.

Every port must provide a memory ledger. No port is 1 KiB certified until peak Cat-owned RAM is measured or statically bounded at or below 1024 bytes.
