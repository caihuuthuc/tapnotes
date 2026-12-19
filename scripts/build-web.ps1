# Builds the Rust core to WASM into web/pkg, then serves web/ at http://localhost:8080.
# Needs: rustup target add wasm32-unknown-unknown; cargo install wasm-bindgen-cli --version 0.2.130
# Run from anywhere: powershell -ExecutionPolicy Bypass -File scripts/build-web.ps1 [-NoServe]
param([switch]$NoServe)

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root

cargo build -p tapnotes-web --target wasm32-unknown-unknown --release
if ($LASTEXITCODE -ne 0) { throw 'cargo build failed' }

wasm-bindgen --target web --out-dir web/pkg target/wasm32-unknown-unknown/release/tapnotes_web.wasm
if ($LASTEXITCODE -ne 0) { throw 'wasm-bindgen failed' }

if (-not $NoServe) {
    Write-Host 'http://localhost:8080'
    python -m http.server 8080 --directory web
}
