# CP/M BASIC launcher notes

There is no single portable host command for launching every CP/M emulator. Copy `RES/WORK/CAT.BAS` into the guest disk image, start the guest's MBASIC-compatible interpreter, then use `LOAD "CAT.BAS"` and `RUN`. Record the emulator and interpreter versions when runtime verification is performed.
