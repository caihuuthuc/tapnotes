# Builds the signed release APK (arm64). Creates the signing key on the first run.
# Run from anywhere: powershell -ExecutionPolicy Bypass -File scripts/release-android.ps1 [-Keystore path]
# With uncommitted changes it builds the last commit, in a temporary checkout beside the repo.
# The password comes from TAPNOTES_KEY_PASSWORD in -EnvFile; without it keytool and apksigner ask.
param(
    [string]$Keystore = (Join-Path $HOME 'tapnotes-release.jks'),
    [string]$EnvFile = (Join-Path (Split-Path -Parent $PSScriptRoot) '.env')
)

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
# Full paths before the folder changes: in the temporary checkout a relative one would miss the key and make a new one.
$paths = $ExecutionContext.SessionState.Path
$Keystore = $paths.GetUnresolvedProviderPathFromPSPath($Keystore)
$EnvFile = $paths.GetUnresolvedProviderPathFromPSPath($EnvFile)
Set-Location $root

# Only the usual key is made when it is missing: a mistyped path must not sign with a new one.
if ($Keystore -ne (Join-Path $HOME 'tapnotes-release.jks') -and -not (Test-Path $Keystore)) { throw "No key at $Keystore" }

# versionCode is the number of commits: it must count them all, and stand for exactly this code.
if ((git rev-parse --is-shallow-repository) -ne 'false') { throw 'Shallow clone: run git fetch --unshallow first' }
if (git status --porcelain) {
    # Beside the repo, because desktop/Cargo.toml finds applog-crate by a relative path.
    $copy = Join-Path (Split-Path -Parent $root) 'tapnotes-release-build'
    # Held until this script ends, also when it is stopped: then the copy is left behind, but nobody builds in it.
    $building = New-Object Threading.Mutex $false, ($copy -replace '[\\:]', '-')
    $free = try { $building.WaitOne(0) } catch [Threading.AbandonedMutexException] { $true }
    if (-not $free) { throw 'Another release build is running' }
    if (Test-Path $copy) {
        $left = git -C $copy status --porcelain --ignored
        $own = $LASTEXITCODE -eq 0 -and (git -C $copy rev-parse --show-toplevel) -eq $copy.Replace('\', '/')
        # What a build makes; anything else, such as a key, is for a person to look at.
        $other = $left | Where-Object { $_ -notmatch '^!! (target|android/(\.gradle|build|app/build|app/src/main/jniLibs|app/src/main/java/uniffi))/$' }
        if (-not $own -or $other) { throw "$copy is left from an earlier build and holds more than build output: look at it, then run git worktree remove --force $copy" }
        Write-Host "Removing $copy, left from a build that was stopped"
        git worktree remove --force $copy
        if ($LASTEXITCODE -ne 0) { throw "cannot remove $copy" }
    }
    Write-Host "There are uncommitted changes: building the last commit, $(git log -1 --format='%h %s')"
    git worktree add --detach $copy HEAD
    if ($LASTEXITCODE -ne 0) { throw 'git worktree add failed' }
    $targetDir = $env:CARGO_TARGET_DIR
    try {
        # The libraries are compiled already: 2 minutes instead of 6.
        if (-not $targetDir) { $env:CARGO_TARGET_DIR = Join-Path $root 'target' }
        & (Join-Path $copy 'scripts\release-android.ps1') -Keystore $Keystore -EnvFile $EnvFile
        $out = Join-Path $root 'android\app\build\outputs\apk\release'
        New-Item -ItemType Directory -Force $out | Out-Null
        Copy-Item (Join-Path $copy 'android\app\build\outputs\apk\release\tapnotes.apk*') $out
        Write-Host "Copied to $out"
    } finally {
        $env:CARGO_TARGET_DIR = $targetDir
        Set-Location $root
        git worktree remove --force $copy
        $building.ReleaseMutex()
    }
    return
}

if (-not $env:JAVA_HOME) { $env:JAVA_HOME = 'C:\Program Files\Android\Android Studio\jbr' }
$sdk = if ($env:ANDROID_HOME) { $env:ANDROID_HOME } else { Join-Path $env:LOCALAPPDATA 'Android\Sdk' }
$env:ANDROID_HOME = $sdk
$tools = Get-ChildItem (Join-Path $sdk 'build-tools') -Directory |
    Sort-Object { [version]$_.Name } | Select-Object -Last 1
$apksigner = Join-Path $tools.FullName 'apksigner.bat'

# Passed by environment variable name, so the password is never on a command line. The variable
# exists only while keytool or apksigner runs, so the build and its plugins never see it.
$password = Get-Content $EnvFile -ErrorAction SilentlyContinue |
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
