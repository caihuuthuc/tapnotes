# Builds the signed release APK (arm64). Creates the signing key on the first run.
# Run from anywhere: powershell -ExecutionPolicy Bypass -File scripts/release-android.ps1 [-Keystore path]
# keytool and apksigner ask for the password; it is never stored.
param([string]$Keystore = (Join-Path $HOME 'tapnotes-release.jks'))

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root

if (-not $env:JAVA_HOME) { $env:JAVA_HOME = 'C:\Program Files\Android\Android Studio\jbr' }
$sdk = if ($env:ANDROID_HOME) { $env:ANDROID_HOME } else { Join-Path $env:LOCALAPPDATA 'Android\Sdk' }
$env:ANDROID_HOME = $sdk
$tools = Get-ChildItem (Join-Path $sdk 'build-tools') -Directory |
    Sort-Object { [version]$_.Name } | Select-Object -Last 1
$apksigner = Join-Path $tools.FullName 'apksigner.bat'

if (-not (Test-Path $Keystore)) {
    Write-Host "Creating a new signing key at $Keystore. Choose a password and remember it."
    & "$env:JAVA_HOME\bin\keytool.exe" -genkeypair -keystore $Keystore -alias tapnotes `
        -keyalg RSA -keysize 4096 -validity 10000 -dname 'CN=TapNotes'
    if ($LASTEXITCODE -ne 0) { throw 'keytool failed' }
    Write-Host 'Back up this file and the password: without them an installed app cannot be updated.'
}

# Generated files; an earlier -Emulator build would leave x86_64 libraries behind.
Remove-Item -Recurse -Force android\app\src\main\jniLibs -ErrorAction SilentlyContinue
& (Join-Path $PSScriptRoot 'build-android.ps1')
Set-Location $root

& .\android\gradlew.bat -p android assembleRelease -q
if ($LASTEXITCODE -ne 0) { throw 'gradle assembleRelease failed' }

$out = Join-Path $root 'android\app\build\outputs\apk\release'
$signed = Join-Path $out 'tapnotes.apk'
& $apksigner sign --ks $Keystore --out $signed (Join-Path $out 'app-release-unsigned.apk')
if ($LASTEXITCODE -ne 0) { throw 'apksigner failed' }
& $apksigner verify $signed
if ($LASTEXITCODE -ne 0) { throw 'signature check failed' }
Write-Host "Signed APK: $signed"
