# Builds the Rust library for Android and generates its Kotlin bindings.
# Run from anywhere: powershell -ExecutionPolicy Bypass -File scripts/build-android.ps1 [-Emulator]
param([switch]$Emulator)

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root

if (-not $env:ANDROID_NDK_HOME) {
    $ndkRoot = Join-Path $env:LOCALAPPDATA 'Android\Sdk\ndk'
    $latest = Get-ChildItem $ndkRoot -Directory -ErrorAction SilentlyContinue |
        Sort-Object { [version]$_.Name } | Select-Object -Last 1
    if (-not $latest) {
        throw "NDK not found in $ndkRoot. Install 'NDK (Side by side)' in Android Studio's SDK Manager."
    }
    $env:ANDROID_NDK_HOME = $latest.FullName
}

$targets = @('-t', 'arm64-v8a')
if ($Emulator) { $targets += @('-t', 'x86_64') }

# AAudio exists from API 26, the app's minSdk.
cargo ndk -P 26 @targets -o android/app/src/main/jniLibs build -p tapnotes-ffi --release
if ($LASTEXITCODE -ne 0) { throw 'cargo ndk build failed' }

$target = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { 'target' }
cargo run -q -p tapnotes-ffi --bin uniffi-bindgen -- generate `
    --library $target/aarch64-linux-android/release/libtapnotes_ffi.so `
    --language kotlin --no-format --out-dir android/app/src/main/java
if ($LASTEXITCODE -ne 0) { throw 'uniffi-bindgen failed' }
