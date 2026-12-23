# Runs the tests and the web (wasm) build; -Android also compiles the Kotlin app.
# Run from anywhere: powershell -ExecutionPolicy Bypass -File scripts/check.ps1 [-Android]
param([switch]$Android)

$ErrorActionPreference = 'Stop'
Set-Location (Split-Path -Parent $PSScriptRoot)

cargo test --workspace -q
if ($LASTEXITCODE -ne 0) { throw 'cargo test failed' }

cargo build -q -p tapnotes-web --target wasm32-unknown-unknown
if ($LASTEXITCODE -ne 0) { throw 'web build failed' }

if ($Android) {
    & (Join-Path $PSScriptRoot 'build-android.ps1')
    if (-not $env:ANDROID_HOME) { $env:ANDROID_HOME = Join-Path $env:LOCALAPPDATA 'Android\Sdk' }
    if (-not $env:JAVA_HOME) { $env:JAVA_HOME = 'C:\Program Files\Android\Android Studio\jbr' }
    .\android\gradlew.bat -p android -q compileDebugKotlin
    if ($LASTEXITCODE -ne 0) { throw 'Kotlin compile failed' }
}
