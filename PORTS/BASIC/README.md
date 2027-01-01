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
