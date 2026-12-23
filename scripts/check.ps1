# Runs the tests and clippy; -Android also builds and tests the Kotlin app. The web app is deprecated and left out.
# Run from anywhere: powershell -ExecutionPolicy Bypass -File scripts/check.ps1 [-Android]
param([switch]$Android)

$ErrorActionPreference = 'Stop'
Set-Location (Split-Path -Parent $PSScriptRoot)

cargo test --workspace --exclude tapnotes-web -q
if ($LASTEXITCODE -ne 0) { throw 'cargo test failed' }

cargo clippy --workspace --exclude tapnotes-web --all-targets -q -- -D warnings
if ($LASTEXITCODE -ne 0) { throw 'cargo clippy failed' }

if ($Android) {
    & (Join-Path $PSScriptRoot 'build-android.ps1')
    if (-not $env:ANDROID_HOME) { $env:ANDROID_HOME = Join-Path $env:LOCALAPPDATA 'Android\Sdk' }
    if (-not $env:JAVA_HOME) { $env:JAVA_HOME = 'C:\Program Files\Android\Android Studio\jbr' }
    # The Kotlin tests run on this PC, so they need the Rust library built for it.
    cargo build -q -p tapnotes-ffi
    if ($LASTEXITCODE -ne 0) { throw 'Rust library for the Kotlin tests failed' }
    .\android\gradlew.bat -p android -q testDebugUnitTest
    if ($LASTEXITCODE -ne 0) { throw 'Kotlin tests failed' }
}
