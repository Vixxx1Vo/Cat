$ErrorActionPreference = "Stop"
$projectDir = Join-Path $PSScriptRoot "..\..\RES\WORK"

if (-not (Get-Command cargo -ErrorAction SilentlyContinue) -or
    -not (Get-Command rustc -ErrorAction SilentlyContinue)) {
    Write-Error "Rust/Cargo is not installed. Install it from https://rustup.rs/"
    exit 1
}

$targetList = @(& rustc --print target-list)
if ($args.Count -gt 0 -and $args[0] -eq "--list-targets") {
    $targetList | Where-Object { $_ -match '(windows|uwp-windows)' } | Sort-Object -Unique
    Write-Host "Compiler-known triples only; a target may need a linker, SDK or matching ABI."
    exit 0
}

$hostLine = (& rustc -vV | Select-String '^host:').ToString()
$hostTarget = $hostLine.Substring(6).Trim()
$target = $hostTarget
$buildOnly = $false
$appArgs = New-Object System.Collections.Generic.List[string]

for ($i = 0; $i -lt $args.Count; $i++) {
    switch ($args[$i]) {
        "--target" {
            if ($i + 1 -ge $args.Count) { throw "Missing value after --target" }
            $i++
            $target = $args[$i]
        }
        "--build-only" { $buildOnly = $true }
        "--help" {
            Write-Host "Usage: run.ps1 [--list-targets] [--target TRIPLE] [--build-only] [-- APP_ARGS...]"
            exit 0
        }
        "-h" {
            Write-Host "Usage: run.ps1 [--list-targets] [--target TRIPLE] [--build-only] [-- APP_ARGS...]"
            exit 0
        }
        "--" {
            for ($j = $i + 1; $j -lt $args.Count; $j++) { $appArgs.Add($args[$j]) }
            $i = $args.Count
        }
        default { $appArgs.Add($args[$i]) }
    }
}

$installed = @(& rustup target list --installed)
if ($LASTEXITCODE -ne 0) { throw "Unable to query installed Rust targets." }
if ($installed -notcontains $target) {
    Write-Error "Rust target '$target' is not installed. Run: rustup target add $target"
    exit 2
}

Push-Location $projectDir
try {
    if (($target -eq $hostTarget) -and (-not $buildOnly)) {
        & cargo run --release --target $target -- @appArgs
    } else {
        & cargo build --release --target $target
        if ($target -ne $hostTarget) {
            Write-Host "Cross-build complete. The launcher will not execute a foreign-architecture binary."
        }
    }
    exit $LASTEXITCODE
}
finally {
    Pop-Location
}
