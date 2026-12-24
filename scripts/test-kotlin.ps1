# Runs the Kotlin tests, or only those that match -Only: a class, or a class and a test.
# Ends with why each failed test failed and which ones were skipped.
# After a change in ffi, run scripts/build-android.ps1 first: it makes the Kotlin bindings.
# Run from anywhere: powershell -ExecutionPolicy Bypass -File scripts/test-kotlin.ps1 [-Only TheoryScreenTest]
param([string]$Only)

$ErrorActionPreference = 'Stop'
# Test output is UTF-8. Without a console this cannot be set, and only the letters suffer.
try { [Console]::OutputEncoding = [Text.Encoding]::UTF8 } catch {}
Set-Location (Split-Path -Parent $PSScriptRoot)
if (-not $env:ANDROID_HOME) { $env:ANDROID_HOME = Join-Path $env:LOCALAPPDATA 'Android\Sdk' }
if (-not $env:JAVA_HOME) { $env:JAVA_HOME = 'C:\Program Files\Android\Android Studio\jbr' }

# The tests run on this PC, so they need the Rust library built for it.
cargo build -q -p tapnotes-ffi
if ($LASTEXITCODE -ne 0) { throw 'Rust library for the Kotlin tests' }
$filter = if ($Only) { "--tests *$Only*" }
# The Gradle daemon outlives this script. Started like this it inherits no handle, so a pipe on this script still closes.
$started = Get-Date
$log = Join-Path $env:TEMP "tapnotes-kotlin-tests-$PID.log"
$gradle = Start-Process cmd "/d /c .\android\gradlew.bat -p android -q testDebugUnitTest $filter > ""$log"" 2>&1" -WindowStyle Hidden -PassThru
$null = $gradle.Handle # without this, ExitCode stays empty
$gradle.WaitForExit()
Get-Content $log -Encoding UTF8
Remove-Item $log

$count = 0
$skipped = @()
# After a build that failed, the results are still those of an earlier run.
$results = Get-ChildItem 'android\app\build\test-results\testDebugUnitTest\*.xml' -ErrorAction SilentlyContinue |
    Where-Object { $_.LastWriteTime -ge $started }
foreach ($file in $results) {
    $xml = New-Object Xml.XmlDocument
    $xml.Load($file.FullName)
    foreach ($test in $xml.SelectNodes('//testcase')) {
        $count++
        $name = "$($test.classname.Split('.')[-1]).$($test.name)"
        if ($test.SelectSingleNode('skipped')) { $skipped += $name }
        $failure = $test.SelectSingleNode('failure')
        if ($failure) {
            Write-Host "FAILED $name"
            Write-Host "  $($failure.GetAttribute('message'))"
            # The lines of the app and its tests, the innermost first.
            $failure.InnerText -split "`n" | Where-Object { $_ -match 'at io\.tapnotes\.' } | Select-Object -First 5 |
                ForEach-Object { Write-Host "  $($_.Trim())" }
        }
    }
}
Write-Host "Kotlin tests: $count run, $($skipped.Count) of them skipped$(if ($skipped) { ': ' + ($skipped -join ', ') })"
if ($gradle.ExitCode -ne 0) { throw 'Kotlin tests' }
