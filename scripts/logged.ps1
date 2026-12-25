# For check.ps1 and test-kotlin.ps1: dot-source it, then start a command in the background and wait for it.

# Starts a cmd command line hidden, with its output in a log. The process inherits no handle, so a pipe on the
# calling script closes even when something it started, such as the Gradle daemon, lives on.
function Start-Logged([string]$Name, [string]$Command) {
    $log = Join-Path $env:TEMP "tapnotes-$Name-$PID.log"
    $process = Start-Process cmd "/d /c $Command > ""$log"" 2>&1" -WindowStyle Hidden -PassThru
    $null = $process.Handle # without this, ExitCode stays empty
    @{ Process = $process; Log = $log }
}

# Waits, prints the log and sets $LASTEXITCODE, as if the command had just run here.
function Wait-Logged($Started) {
    $Started.Process.WaitForExit()
    Get-Content $Started.Log -Encoding UTF8
    Remove-Item $Started.Log
    $global:LASTEXITCODE = $Started.Process.ExitCode
}
