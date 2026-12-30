if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
    Write-Host "Rust/Cargo is not installed."
    Write-Host "Install Rust: https://rustup.rs/"
    exit 1
}
cargo run --release
