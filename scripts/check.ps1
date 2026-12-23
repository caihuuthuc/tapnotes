# Runs clippy and the tests; -Android also builds and tests the Kotlin app. The web app is deprecated and left out.
# Runs every step even after one failed, and names the failed ones at the end.
# Run from anywhere: powershell -ExecutionPolicy Bypass -File scripts/check.ps1 [-Android]
param([switch]$Android)

$ErrorActionPreference = 'Stop'
Set-Location (Split-Path -Parent $PSScriptRoot)
# Test output is UTF-8. Without a console this cannot be set, and only the letters suffer.
try { [Console]::OutputEncoding = [Text.Encoding]::UTF8 } catch {}
$failed = @()

cargo clippy --workspace --exclude tapnotes-web --all-targets -q -- -D warnings
if ($LASTEXITCODE -ne 0) { $failed += 'cargo clippy' }

# Leaves out the crates and targets without tests.
cargo test --workspace --exclude tapnotes-web --no-fail-fast -q |
    Where-Object { $_ -and $_ -notmatch '^running 0 tests|^test result: ok\. 0 passed' }
if ($LASTEXITCODE -ne 0) { $failed += 'cargo test' }

if ($Android) {
    try {
        & (Join-Path $PSScriptRoot 'build-android.ps1')
        if (-not $env:ANDROID_HOME) { $env:ANDROID_HOME = Join-Path $env:LOCALAPPDATA 'Android\Sdk' }
        if (-not $env:JAVA_HOME) { $env:JAVA_HOME = 'C:\Program Files\Android\Android Studio\jbr' }
        # The Kotlin tests run on this PC, so they need the Rust library built for it.
        cargo build -q -p tapnotes-ffi
        if ($LASTEXITCODE -ne 0) { throw 'Rust library for the Kotlin tests' }
        .\android\gradlew.bat -p android -q testDebugUnitTest
        if ($LASTEXITCODE -ne 0) { throw 'Kotlin tests' }
    } catch {
        $failed += "Android: $_"
    }
}

if ($failed) {
    Write-Host "FAILED: $($failed -join '; ')"
    exit 1
}
Write-Host 'All checks passed'
