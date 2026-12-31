@echo off
set "PROJECT_DIR=%~dp0..\..\RES\WORK"
where cargo >nul 2>nul
if errorlevel 1 (
  echo Rust/Cargo is not installed.
  echo Install Rust: https://rustup.rs/
  exit /b 1
)
pushd "%PROJECT_DIR%"
cargo run --release
set "EXIT_CODE=%ERRORLEVEL%"
popd
exit /b %EXIT_CODE%
