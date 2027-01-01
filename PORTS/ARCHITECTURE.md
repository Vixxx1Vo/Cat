# Port architecture and resource flow

## Shared repository contract

Every concrete port has the same three top-level responsibilities:

- `RES/TEXT/` — standalone, complete animation resources. `3Df.txt` is Main; `3Df2.txt` is Mini.
- `RES/WORK/` — source code, build configuration and target-specific implementation.
- `RUN/` — build, launch, flash or upload scripts.

The per-port text files are **full independent copies**, not snippets or generated strings inside source code. CI checks that each copy is byte-for-byte identical to the canonical root files in `RES/TEXT/`. This keeps ports self-contained while still detecting accidental drift.

## Data flow

```text
Canonical editable resources
  RES/TEXT/3Df.txt
  RES/TEXT/3Df2.txt
          |
          +--> Rust desktop: RES/WORK/Script.rs
          |
          +--> byte-identical standalone copies per port
                  |
                  +--> PORTS/C/RES/TEXT + RES/WORK + RUN
                  +--> PORTS/CPP/RES/TEXT + RES/WORK + RUN
                  +--> PORTS/ASM/RES/TEXT + RES/WORK + RUN
                  +--> PORTS/BASIC/RES/TEXT + RES/WORK + RUN
                  +--> PORTS/ESP/CPP/RES/TEXT + RES/WORK + RUN
                  +--> PORTS/ESP/JS/RES/TEXT + RES/WORK
```

The C and C++ terminal players select one resource and stream frames from the text file. The QB64-PE player reads lines from the selected file. The NASM Linux x86-64 smoke port selects and streams the chosen file to stdout; it is not yet a timed animation player. ESP32-S3 uploads the two files to LittleFS and reads frames from flash storage. The browser edition fetches the two local assets through its static server.

## Port directory layout

Example:

```text
PORTS/C/
├── RES/
│   ├── TEXT/
│   │   ├── 3Df.txt
│   │   └── 3Df2.txt
│   ├── WORK/
│   │   ├── CMakeLists.txt
│   │   └── src/main.c
│   └── LOGS/
│       └── latest.log
├── RUN/
│   ├── build.sh
│   └── run.sh
└── README.md
```

Other ports use the same structure with toolchain-specific files under `RES/WORK`. ESP32-S3 additionally has `RUN/uploadfs.sh` to copy `RES/TEXT` into LittleFS.

## Rust desktop application

- `RES/WORK/Cargo.toml` defines the package, library and terminal executable.
- `RES/WORK/Core.rs` contains the no_std animation core and CAT1 decoder.
- `RES/WORK/Script.rs` implements the terminal application.
- The Rust desktop frontend currently consumes the canonical text resources. CAT1 generation and decoding are available, but not every frontend has migrated to CAT1.

## CAT1 resource pipeline

1. Edit canonical text assets in root `RES/TEXT/`.
2. Run `python3 tools/generate_cat1.py`.
3. Commit generated `.cat1` resources.
4. Run `python3 tools/generate_cat1.py --check`.
5. Run `python3 tools/check_port_assets.py` to verify every standalone port copy.

CAT1 is byte-order independent and uses glyph palette plus row-level run-length encoding. See [FORMAT.md](FORMAT.md).

## Port boundaries

Each port adapts input, output, timing, file access and diagnostics to its host. A frontend must document its actual backend rather than imply that all ports share one implementation.

## Diagnostics

Native ports reserve `RES/LOGS/latest.log` inside each port folder. The directory is reserved with `.gitkeep`; the user will add `latest.log`. Crash hooks will be wired after the log format is supplied. ESP32-S3 currently stores its log in LittleFS `/CRUSH.log`; browser logging uses localStorage plus export. See [LOGGING.md](LOGGING.md).

## Hardware-aware runtime

The shared no_std core exposes `hardware` capability snapshots and an adaptive buffer policy. Platform code reports memory pressure, process limits, ECC state and storage transport only when the host exposes reliable telemetry. Resource backends implement bounded random-access reads; short reads are handled explicitly and premature EOF is reported rather than silently rendering corrupted frames. Storage controllers and DIMM initialization remain firmware/OS responsibilities.

## Memory model

The 1024-byte limit applies only to mutable memory owned or reserved by Cat, not the entire host process or firmware. OS, language runtime, RTOS, terminal, display driver and external framebuffer memory must be reported separately. See [MEMORY.md](MEMORY.md).

## CI and support claims

CI builds selected desktop/embedded reference ports and checks resource-copy consistency. A compile check does not prove a linked executable runs on all hardware or that a physical device is validated. Verification levels are defined in [README.md](README.md).
