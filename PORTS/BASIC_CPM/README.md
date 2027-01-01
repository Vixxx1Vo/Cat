# Cat — BASIC / CP/M

**Port ID:** `BASIC_CPM`  
**Language:** Microsoft BASIC-80 / MBASIC-compatible BASIC  
**Execution environment:** CP/M 2.2 command-line environment  
**CPU scope:** CP/M-supported 8080, 8085 or Z80 systems, subject to the installed BASIC interpreter  
**Status:** source present; interpreter/runtime verification pending.

This is a tiny text-mode BASIC compatibility test. It uses only portable `PRINT` statements and `END`, avoiding dialect-specific keyboard, graphics or file APIs. The interpreter is not bundled.

## Run

Copy `RES/WORK/CAT.BAS` to a CP/M disk image with a compatible BASIC-80/MBASIC interpreter. Start the interpreter (commonly `MBASIC`) and enter:

```text
LOAD "CAT.BAS"
RUN
```

## Compatibility boundary

BASIC-80 dialects and available memory vary across CP/M systems. This source is intended to stay within the common text-output subset, but must be checked against the exact interpreter version. It is not a native machine-code program and does not imply that one CP/M binary runs on every 8080/Z80 system.

The source prints a static cat only; CAT1 decoding and the 72-frame animation are not implemented. Memory usage is not measured.
