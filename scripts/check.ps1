# Runs clippy and the tests; -Android also builds and tests the Kotlin app. The web app is deprecated and left out.
# Runs every step even after one failed, and names the failed ones at the end.
# The Android half runs beside the Rust half; its output comes after it.
# Run from anywhere: powershell -ExecutionPolicy Bypass -File scripts/check.ps1 [-Android]
param([switch]$Android)

$ErrorActionPreference = 'Stop'
Set-Location (Split-Path -Parent $PSScriptRoot)
# Test output is UTF-8. Without a console this cannot be set, and only the letters suffer.
try { [Console]::OutputEncoding = [Text.Encoding]::UTF8 } catch {}
$failed = @()

if ($Android) {
    # As in test-kotlin.ps1: a process that inherits no handle, so a pipe on this script still closes.
    $log = Join-Path $env:TEMP "tapnotes-check-android-$PID.log"
    $steps = "& '$PSScriptRoot\build-android.ps1'; & '$PSScriptRoot\test-kotlin.ps1'"
    $half = Start-Process cmd "/d /c powershell -NoProfile -ExecutionPolicy Bypass -Command ""$steps"" > ""$log"" 2>&1" -WindowStyle Hidden -PassThru
    $null = $half.Handle # without this, ExitCode stays empty
}

cargo clippy --workspace --exclude tapnotes-web --all-targets -q -- -D warnings
if ($LASTEXITCODE -ne 0) { $failed += 'cargo clippy' }

# Leaves out the crates and targets without tests.
cargo test --workspace --exclude tapnotes-web --no-fail-fast -q |
    Where-Object { $_ -and $_ -notmatch '^running 0 tests|^test result: ok\. 0 passed' }
if ($LASTEXITCODE -ne 0) { $failed += 'cargo test' }

if ($Android) {
    $half.WaitForExit()
    Get-Content $log -Encoding UTF8
    Remove-Item $log
    if ($half.ExitCode -ne 0) { $failed += 'Android' }
}

if ($failed) {
    Write-Host "FAILED: $($failed -join '; ')"
    exit 1
}
Write-Host 'All checks passed'
