$ErrorActionPreference = "Stop"
$root = (Resolve-Path (Join-Path $PSScriptRoot "..")).Path
$compiler = Get-Command qb64pe.exe -ErrorAction SilentlyContinue
if (-not $compiler) { $compiler = Get-Command qb64.exe -ErrorAction SilentlyContinue }
if (-not $compiler) {
    Write-Error "QB64-PE was not found. Install it from https://qb64phoenix.com/ and add it to PATH."
    exit 127
}
Push-Location $root
try {
    & $compiler.Source -x "RES/WORK/qb64/cat.bas"
    exit $LASTEXITCODE
} finally { Pop-Location }
