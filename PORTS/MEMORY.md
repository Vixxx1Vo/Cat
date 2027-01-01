# Cat 1 KiB RAM contract

For the memory-generation and storage-interface inventory, see [HARDWARE.md](HARDWARE.md). This file defines RAM budgets; it does not claim that Cat controls the physical memory or storage controller.

## Hard limit

Maximum Cat-owned runtime RAM: **1024 bytes**. ROM, Flash, disk, cartridge and downloadable package size are unrestricted.

The limit includes all mutable memory owned or reserved by Cat: globals/statics, Cat stack frames and call depth, decode/render buffers, input state, timers, heap allocations, and DMA/display staging buffers allocated by Cat.

The preferred constrained profile has zero heap allocations. Use static storage, caller-provided buffers and bounded stack usage.

## Separate accounting

The host OS, language runtime, standard library, terminal emulator, crossterm, graphics driver, firmware scheduler and unrelated application memory are not controlled by the Cat core. Report these separately where measurable. Never claim the whole process uses 1024 bytes if only the animation core was measured.

For bare-metal ports, all Cat-owned stack, globals, buffers and heap count toward the same 1024-byte ceiling. A platform-owned framebuffer can be excluded only if it genuinely belongs to an external display subsystem; disclose it and avoid copying whole frames unnecessarily.

## Reference budget

Design ceiling, not a claim that existing ports already meet it:

| Region | Maximum |
|---|---:|
| Cat state, mode, frame index and input | 32 B |
| Decoder state and bounded metadata | 64 B |
| One frame/line scratch buffer | 512 B |
| Cat call stack budget | 256 B |
| Alignment and safety margin | 160 B |
| **Total** | **1024 B** |

Smaller displays should use smaller buffers. If a full frame does not fit, render incrementally by line or character. Do not allocate a second frame buffer.

## Allocation rules by language

- **Rust:** constrained core uses core, static resources and caller-owned slices; no alloc, Vec, String, Box or allocator dependency. Use no_std and no-allocation feature paths. Desktop std + crossterm remains supported; account its process/runtime memory separately.
- **C:** static const resources, fixed-width state, caller-provided buffers and explicit capacities; no malloc/calloc/realloc in the 1 KiB profile.
- **C++:** fixed arrays and immutable resources in ROM/Flash; avoid new, exceptions, RTTI, dynamic strings and growing STL containers in the constrained profile unless bounded cost is proven.
- **Assembly:** fixed linker sections, explicit stack reservation and fixed state layout; no hidden runtime allocation.
- **BASIC:** fixed strings/arrays, pre-tokenized or compressed ROM resources; avoid repeated string concatenation; report interpreter memory separately.
- **JavaScript:** browser edition is a convenience/reference port, not eligible for 1 KiB certification without a specific constrained runtime and measured heap/stack proof.

## Compression and rendering

Keep canonical animation resources readable in the repository. Ports may generate compressed resources and decode incrementally. Consider run-length encoding, delta frames, row dictionaries or compact glyph indices after measuring Flash/CPU/RAM trade-offs. Never decompress all 72 frames into RAM.

A constrained port should keep compressed resources in ROM/Flash, decode only the current frame/line/scan segment, reuse one bounded scratch buffer, render directly where possible, and advance without allocation.

## Adaptive hardware policy

`RES/WORK/hardware.rs` supplies a no_std policy with an absolute 1024-byte Cat-owned budget ceiling. It uses reported available memory and pressure only to select smaller or larger bounded buffers; it does not allocate those buffers or reserve physical RAM. Unknown telemetry selects the 256-byte conservative plan. Whole-frame caching and prefetch are disabled in this first implementation. Platform adapters must keep OS/runtime memory separate and must not treat total installed RAM as memory guaranteed to this process. The hardware model has a borrowed, allocation-free `MemoryInventory` for module capacity, technology, form factor, ECC and registered/buffered status. Linux now reads SMBIOS/DMI Type 17 records when `/sys/firmware/dmi/tables/DMI` is accessible, exposing firmware-reported module capacity, technology and form factor. This is not SPD access: timings, voltage, rank, registered status and live ECC state remain UNKNOWN. Windows, macOS and BSD module enumeration remain unimplemented.

## Required memory report

Every port README must state target/board and toolchain version; static Cat RAM; maximum stack reserved/observed; scratch/input buffer sizes; heap allocation count and peak bytes; external OS/runtime/driver memory separately; measurement method; and whether the ceiling is proven, measured, estimated or unverified.

Status values: UNMEASURED, ESTIMATED, MEASURED, STATICALLY_BOUNDED, 1KIB-VERIFIED. Never use 1KIB-VERIFIED without evidence.


## Current repository status

The 1024-byte figure is a design ceiling, not a measured result for every implementation. At the current revision:
- Rust core APIs are designed to avoid heap allocation, but no complete per-target static/stack ledger has been published.
- Rust desktop process, `std`, `crossterm` and terminal allocations are outside the Cat-core budget and are not claimed to fit in 1 KiB.
- ESP32-S3 source now uses Flash-streamed frame lookup and a 64-byte row scratch buffer; its 24 KiB profile is still unmeasured and it is not claimed to meet the strict 1 KiB profile.
- Browser JavaScript is explicitly outside the 1 KiB profile.
- Generic C, C++, assembly and BASIC implementations are planned and have no measured runtime footprint.

Therefore **no current port is `1KIB-VERIFIED`**. Do not infer compliance from `no_std`, static resources or a successful compile. A valid claim requires a documented target, compiler/toolchain version, linker map or equivalent static accounting, worst-case stack evidence, and a complete Cat-owned memory ledger.


## ESP constrained profile: 24 KiB

ESP32-S3 has a separate selectable **24 KiB Cat-owned RAM ceiling**. This does not replace the strict 1 KiB core profile and is not measured yet. A second selectable profile is **1024 KB (1 MiB) maximum**; it is a ceiling, not an allocation request. Default ESP profile: 24 KiB. Keep assets in Flash, stream-scan frame boundaries, render one bounded row at a time, and avoid full-frame copies and heap allocation. Measure Cat static data, stack high-water mark, driver allocations and free heap separately.

## Future DDR6 and ECC DDR6

DDR6 and ECC-capable DDR6 are planned compatibility targets, not supported hardware today. Reserve extensible capability identifiers for future generations, module types, ECC modes, SPD revisions and controller capabilities. Do not invent timing tables, pinouts, voltages, SPD fields or initialization sequences before authoritative specifications and real hardware exist. Cat can consume memory information exposed by OS/firmware APIs; it cannot initialize a DDR6 controller or make an unsupported DIMM compatible.


The ESP menu keeps the requested labels `24 KB` and `1024 KB`. In the implementation, define these as binary ceilings: **24 KiB = 24,576 bytes** and **1024 KiB = 1,048,576 bytes**. Do not treat the displayed `KB` shorthand as decimal SI kilobytes; record the exact byte ceiling in measurements.
