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
$filter = if ($Only) { "--tests *$Only*" }
# The Gradle daemon outlives this script. Started like this it inherits no handle, so a pipe on this script still closes.
$log = Join-Path $env:TEMP "tapnotes-kotlin-tests-$PID.log"
$gradle = Start-Process cmd "/d /c .\android\gradlew.bat -p android -q testDebugUnitTest $filter > ""$log"" 2>&1" -WindowStyle Hidden -PassThru
$null = $gradle.Handle # without this, ExitCode stays empty
$gradle.WaitForExit()
Get-Content $log -Encoding UTF8
Remove-Item $log
if ($gradle.ExitCode -ne 0) { throw 'Kotlin tests' }
