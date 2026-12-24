# Tests how release-android.ps1 finds the key and its temporary checkout, in a throwaway repo. Builds and signs nothing.
# Run from anywhere: powershell -ExecutionPolicy Bypass -File scripts/test-release.ps1
$ErrorActionPreference = 'Stop'
# In a hook, git names the real repo and its index in these: the commands below must never reach them.
Get-ChildItem env:GIT_* | Remove-Item
$folder = Join-Path $env:TEMP "tapnotes-test-release-$PID"
$repo = Join-Path $folder 'repo'
$copy = Join-Path $folder 'tapnotes-release-build'
$failed = @()

# Runs the release script with uncommitted changes, up to the build. A new key would need a password: there is none to type.
function Test-Release([string]$Name, [string]$Keystore, [string]$Expected) {
    $said = cmd /d /c "powershell -NoProfile -ExecutionPolicy Bypass -File scripts\release-android.ps1 -Keystore $Keystore -EnvFile none.env < nul 2>&1" | Out-String
    # Long messages are wrapped.
    if (($said -replace '\s') -notlike "*$($Expected -replace '\s')*" -or $said -match 'new signing key') {
        $script:failed += $Name
        Write-Host "FAILED $Name`n$said"
    }
}

New-Item -ItemType Directory "$repo\scripts" | Out-Null
try {
    Copy-Item (Join-Path $PSScriptRoot 'release-android.ps1') "$repo\scripts"
    Set-Content "$repo\scripts\build-android.ps1" "throw 'reached the build'"
    Set-Content "$repo\.gitignore" '/target', '*.jks'
    Push-Location $repo
    git init -q
    git -c core.safecrlf=false add .
    git -c user.name=test -c user.email=test@localhost -c core.hooksPath=none commit -q -m test
    Set-Content my.jks, uncommitted.txt 'x'

    Test-Release 'a relative key is found from the temporary checkout' 'my.jks' 'reached the build'
    if (Test-Path $copy) { $failed += 'the temporary checkout is removed' }
    Test-Release 'a missing key is an error' 'typo.jks' 'No key at'

    git worktree add -q --detach $copy HEAD
    New-Item -ItemType Directory "$copy\target" | Out-Null
    Set-Content "$copy\target\x" 'x'
    Test-Release 'the checkout of a stopped build is replaced' 'my.jks' 'reached the build'

    git worktree add -q --detach $copy HEAD
    Set-Content "$copy\kept.jks" 'x'
    Test-Release 'a checkout that holds a key is left alone' 'my.jks' 'more than build output'
    if (-not (Test-Path "$copy\kept.jks")) { $failed += 'the key in the checkout is kept' }
} finally {
    Pop-Location
    Remove-Item -Recurse -Force $folder
}
if ($failed) { throw "release script: $($failed -join '; ')" }
Write-Host 'Release script: ok'
