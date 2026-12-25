# Runs clippy, the tests and a test of the release script; -Android also builds and tests the Kotlin app. The web app gets clippy only: its rules are tested in core.
# Needs once: rustup target add wasm32-unknown-unknown
# Runs every step even after one failed, and names the failed ones at the end.
# The Android half and the release script test run beside the Rust half; their output comes after it.
# Run from anywhere: powershell -ExecutionPolicy Bypass -File scripts/check.ps1 [-Android]
param([switch]$Android)

$ErrorActionPreference = 'Stop'
Set-Location (Split-Path -Parent $PSScriptRoot)
# Test output is UTF-8. Without a console this cannot be set, and only the letters suffer.
try { [Console]::OutputEncoding = [Text.Encoding]::UTF8 } catch {}
$failed = @()
. (Join-Path $PSScriptRoot 'logged.ps1')

$release = Start-Logged 'check-release' "powershell -NoProfile -ExecutionPolicy Bypass -File ""$PSScriptRoot\test-release.ps1"""
if ($Android) {
    $steps = "& '$PSScriptRoot\build-android.ps1'; & '$PSScriptRoot\test-kotlin.ps1'"
    $half = Start-Logged 'check-android' "powershell -NoProfile -ExecutionPolicy Bypass -Command ""$steps"""
}

cargo clippy --workspace --exclude tapnotes-web --all-targets -q -- -D warnings
if ($LASTEXITCODE -ne 0) { $failed += 'cargo clippy' }

cargo clippy -p tapnotes-web --target wasm32-unknown-unknown -q -- -D warnings
if ($LASTEXITCODE -ne 0) { $failed += 'cargo clippy, web' }

# Leaves out the crates and targets without tests.
cargo test --workspace --exclude tapnotes-web --no-fail-fast -q |
    Where-Object { $_ -and $_ -notmatch '^running 0 tests|^test result: ok\. 0 passed' }
if ($LASTEXITCODE -ne 0) { $failed += 'cargo test' }

Wait-Logged $release
if ($LASTEXITCODE -ne 0) { $failed += 'release script' }

if ($Android) {
    Wait-Logged $half
    if ($LASTEXITCODE -ne 0) { $failed += 'Android' }
}

if ($failed) {
    Write-Host "FAILED: $($failed -join '; ')"
    exit 1
}
Write-Host 'All checks passed'
