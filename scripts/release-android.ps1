# Builds the signed release APK (arm64). Creates the signing key on the first run.
# Run from anywhere: powershell -ExecutionPolicy Bypass -File scripts/release-android.ps1 [-Keystore path]
# The password comes from TAPNOTES_KEY_PASSWORD in .env; without it keytool and apksigner ask.
param([string]$Keystore = (Join-Path $HOME 'tapnotes-release.jks'))

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
Set-Location $root

# versionCode is the number of commits: it must count them all, and stand for exactly this code.
if ((git rev-parse --is-shallow-repository) -ne 'false') { throw 'Shallow clone: run git fetch --unshallow first' }
if (git status --porcelain) { throw 'Commit first: two different APKs would get the same versionCode' }

if (-not $env:JAVA_HOME) { $env:JAVA_HOME = 'C:\Program Files\Android\Android Studio\jbr' }
$sdk = if ($env:ANDROID_HOME) { $env:ANDROID_HOME } else { Join-Path $env:LOCALAPPDATA 'Android\Sdk' }
$env:ANDROID_HOME = $sdk
$tools = Get-ChildItem (Join-Path $sdk 'build-tools') -Directory |
    Sort-Object { [version]$_.Name } | Select-Object -Last 1
$apksigner = Join-Path $tools.FullName 'apksigner.bat'

# Passed by environment variable name, so the password is never on a command line. The variable
# exists only while keytool or apksigner runs, so the build and its plugins never see it.
$password = Get-Content .env -ErrorAction SilentlyContinue |
    Where-Object { $_ -match '^TAPNOTES_KEY_PASSWORD=(.+)$' } | ForEach-Object { $Matches[1] }
$keytoolPass = @()
$signerPass = @()
if ($password) {
    $keytoolPass = @('-storepass:env', 'TAPNOTES_KEY_PASSWORD', '-keypass:env', 'TAPNOTES_KEY_PASSWORD')
    $signerPass = @('--ks-pass', 'env:TAPNOTES_KEY_PASSWORD')
}

function Invoke-WithKeyPassword([scriptblock]$Command) {
    if ($password) { $env:TAPNOTES_KEY_PASSWORD = $password }
    try { & $Command }
    finally { Remove-Item Env:TAPNOTES_KEY_PASSWORD -ErrorAction SilentlyContinue }
}

if (-not (Test-Path $Keystore)) {
    Write-Host "Creating a new signing key at $Keystore. Choose a password and remember it."
    Invoke-WithKeyPassword {
        & "$env:JAVA_HOME\bin\keytool.exe" -genkeypair -keystore $Keystore -alias tapnotes `
            -keyalg RSA -keysize 4096 -validity 10000 -dname 'CN=TapNotes' @keytoolPass
    }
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
Invoke-WithKeyPassword {
    & $apksigner sign --ks $Keystore @signerPass --out $signed (Join-Path $out 'app-release-unsigned.apk')
}
if ($LASTEXITCODE -ne 0) { throw 'apksigner failed' }
& $apksigner verify $signed
if ($LASTEXITCODE -ne 0) { throw 'signature check failed' }
Write-Host "Signed APK: $signed"
