$projectDir = Join-Path $PSScriptRoot "..\..\RES\WORK"
if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
    Write-Host "Rust/Cargo is not installed."
    Write-Host "Install Rust: https://rustup.rs/"
    exit 1
}
Push-Location $projectDir
try {
    cargo run --release
    exit $LASTEXITCODE
}
finally {
    Pop-Location
}
