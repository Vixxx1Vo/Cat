# Cat — BASIC ports

BASIC dialects are not source-compatible. Every dialect/machine combination must be treated as a separate port.

## Current implementation: QB64-PE

- `RES/TEXT/3Df.txt` — full Main animation resource.
- `RES/TEXT/3Df2.txt` — full Mini animation resource.
- `RES/WORK/qb64/cat.bas` — QB64-PE player; frames are loaded from external files.
- `RUN/run.sh` — launch using `qb64pe` or `qb64`.
- `RES/LOGS/latest.log` — reserved per-port diagnostic log location; crash-log wiring will follow when the log files are supplied.

From this directory:

```sh
sh RUN/run.sh
```

Requires QB64-PE: https://qb64phoenix.com/. The menu selects Main or Mini; Q exits playback.

## Historical dialects

Commodore BASIC, GW-BASIC, BBC BASIC, MSX BASIC and Applesoft BASIC remain planned. Each needs a dedicated dialect implementation, target memory map, screen/keyboard APIs, storage method and emulator/hardware test. A QB64-PE build does not prove support for a vintage BASIC interpreter. See [the common architecture](../ARCHITECTURE.md) and [memory rules](../MEMORY.md).
