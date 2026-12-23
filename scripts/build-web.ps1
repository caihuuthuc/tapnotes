# Deprecated: the web app gets no new features. Builds it into web/dist, or serves it with live reload at http://localhost:8080.
# Needs: rustup target add wasm32-unknown-unknown; cargo install trunk --version 0.22.2 --locked
# Run from anywhere: powershell -ExecutionPolicy Bypass -File scripts/build-web.ps1 [-NoServe]
param([switch]$NoServe)

$ErrorActionPreference = 'Stop'
Set-Location (Split-Path -Parent $PSScriptRoot)

if ($NoServe) {
    trunk build --release --config web/Trunk.toml
} else {
    trunk serve --config web/Trunk.toml --port 8080
}
if ($LASTEXITCODE -ne 0) { throw 'trunk failed' }
