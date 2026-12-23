# Runs the Kotlin tests, or only those that match -Only: a class, or a class and a test.
# After a change in ffi, run scripts/build-android.ps1 first: it makes the Kotlin bindings.
# Run from anywhere: powershell -ExecutionPolicy Bypass -File scripts/test-kotlin.ps1 [-Only TheoryScreenTest]
param([string]$Only)

$ErrorActionPreference = 'Stop'
Set-Location (Split-Path -Parent $PSScriptRoot)
if (-not $env:ANDROID_HOME) { $env:ANDROID_HOME = Join-Path $env:LOCALAPPDATA 'Android\Sdk' }
if (-not $env:JAVA_HOME) { $env:JAVA_HOME = 'C:\Program Files\Android\Android Studio\jbr' }

# The tests run on this PC, so they need the Rust library built for it.
cargo build -q -p tapnotes-ffi
if ($LASTEXITCODE -ne 0) { throw 'Rust library for the Kotlin tests' }
$filter = if ($Only) { '--tests', "*$Only*" } else { @() }
.\android\gradlew.bat -p android -q testDebugUnitTest @filter
if ($LASTEXITCODE -ne 0) { throw 'Kotlin tests' }
