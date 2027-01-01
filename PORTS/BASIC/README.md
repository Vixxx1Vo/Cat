# Cat in BASIC

**Status:** exploratory historical-computer port.

BASIC dialects vary substantially. Commodore BASIC, GW-BASIC, BBC BASIC, MSX BASIC, Applesoft BASIC and modern interpreters are not automatically source-compatible.

## Candidate environments and downloads

- FreeBASIC: https://www.freebasic.net/
- QB64-PE: https://qb64phoenix.com/
- Microsoft GW-BASIC archive: https://github.com/microsoft/GW-BASIC
- VICE emulator for Commodore systems: https://vice-emu.sourceforge.io/
- BBC BASIC: https://www.bbcbasic.co.uk/

For vintage hardware, use the machine's native interpreter or a compatible emulator. Record dialect/version, memory map and graphics/text commands.

## Memory

Keep animation resources in ROM/disk/tape/cartridge where possible; use fixed arrays and short state variables. Avoid repeated string concatenation and retain only the current frame or line. Report interpreter workspace separately from Cat-owned variables. BASIC is 1 KiB compliant only when the actual Cat data and working state can be bounded and measured. See ../MEMORY.md.


## Implementation status and portability warning

A QB64-PE reference program is present at `qb64/cat.bas`; vintage dialect ports remain planned. The dialects above are candidates only; they are not interchangeable and no historical computer is currently claimed as tested.

A concrete port must name the exact interpreter/compiler and version, machine model, CPU/width/endianness, OS or firmware, memory map, character encoding, screen/keyboard APIs, source transfer method and reproducible launch instructions. For an emulator, name the emulator and machine profile. Interpreter workspace is external runtime memory and must be reported separately from Cat-owned variables and arrays.

Keep the canonical animation data in external storage where possible and stream one frame/line at a time. Do not claim the 1 KiB profile without a measured or statically bounded memory ledger. See [architecture overview](../ARCHITECTURE.md) and [memory contract](../MEMORY.md).


## Source status

No BASIC source is currently present. BASIC remains dialect-specific work; QB64-PE, GW-BASIC, Commodore BASIC and Applesoft BASIC are not source-compatible. Implement `CRUSH.log` only where the interpreter exposes writable file I/O, and document storage-less targets honestly.
