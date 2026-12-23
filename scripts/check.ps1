# Runs the tests and clippy; -Android also compiles the Kotlin app. The web app is deprecated and left out.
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
    .\android\gradlew.bat -p android -q compileDebugKotlin
    if ($LASTEXITCODE -ne 0) { throw 'Kotlin compile failed' }
}
