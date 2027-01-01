$ErrorActionPreference = "Stop"
$root = (Resolve-Path (Join-Path $PSScriptRoot "..")).Path
& (Join-Path $PSScriptRoot "build.ps1")
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
$exe = Join-Path $root "build\Release\cat-c.exe"
if (-not (Test-Path $exe)) { $exe = Join-Path $root "build\cat-c.exe" }
if (-not (Test-Path $exe)) { throw "Built cat-c.exe was not found." }
& $exe
exit $LASTEXITCODE
