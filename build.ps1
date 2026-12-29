$ErrorActionPreference = "Stop"
$root = $PSScriptRoot
Set-Location $root

Write-Host "[1/3] Building Android PWA web assets (served only to phone browser)..." -ForegroundColor Cyan
& (Join-Path $root "node_modules\.bin\tsc.cmd") --noEmit
& (Join-Path $root "node_modules\.bin\vite.cmd") build

Write-Host "[2/3] Building 100% Pure Rust Native Windows EXE..." -ForegroundColor Cyan
$env:Path = "$env:USERPROFILE\.cargo\bin;$env:Path"
$nativeDir = Join-Path $root "app-native"
Set-Location $nativeDir
cargo build --release

Write-Host "[3/3] Updating LitManager.exe..." -ForegroundColor Cyan
Stop-Process -Name "LitManager" -Force -ErrorAction SilentlyContinue
Start-Sleep -Milliseconds 400
$srcExe = Join-Path $nativeDir "target\release\lit-manager.exe"
$dstExe = Join-Path $root "LitManager.exe"
Copy-Item $srcExe $dstExe -Force
Write-Host "Done! Pure Rust native executable ready at $dstExe" -ForegroundColor Green
