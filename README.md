# Cat 🐈

A tiny cross-platform rotating 3D-style ASCII cat for the terminal, written in Rust.

## Features

- 72 pre-rendered ASCII frames for a seamless 360° rotation loop.
- 10 frames per second.
- Runs on Windows, macOS, Linux and BSD systems with a supported Rust toolchain.
- Press `Q` or `Esc` to quit.
- No network access, telemetry, encryption or background services.

## Requirements

- Rust stable and Cargo.
- A terminal that supports ANSI cursor control.

Install Rust from [rustup.rs](https://rustup.rs/). See [RustInstall.txt](RustInstall.txt) for platform notes.

## Run

From the repository directory:

```sh
cargo run --release
```

On Windows, you can also run `run.bat`. On Unix-like systems, run `sh run.sh`.

## Project files

- `Script.rs` — application source.
- `3Dc.txt` — 72 animation frames.
- `Cargo.toml` — package metadata and dependency.
- `RustInstall.txt` — Rust installation notes.
- `run.sh`, `run.bat`, `run.ps1` — convenience launchers.
- `LICENSE` — Apache License 2.0.

## Optional SHA-256 verification

SHA-256 is not required to build or run Cat. If you publish a release, you may optionally publish a checksum beside the release archive so users can verify downloads.

## License

Licensed under the Apache License, Version 2.0. See [LICENSE](LICENSE).
