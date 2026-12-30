@echo off
where cargo >nul 2>nul
if errorlevel 1 (
  echo Rust/Cargo is not installed.
  echo Install Rust: https://rustup.rs/
  exit /b 1
)
cargo run --release
