# Tests a release build in an isolated local server.
$ErrorActionPreference = 'Stop'
Set-Location (Split-Path -Parent $PSScriptRoot)
& "$PSScriptRoot/build-web.ps1" -NoServe

$env:TAPNOTES_URL = 'http://127.0.0.1:18080'
# Three browsers request assets concurrently; Windows Python can default to a five-connection backlog.
$serve = 'import http.server as h; h.ThreadingHTTPServer.request_queue_size = 64; h.ThreadingHTTPServer((''127.0.0.1'', 18080), h.SimpleHTTPRequestHandler).serve_forever()'
$server = Start-Process python -WorkingDirectory (Join-Path (Get-Location) 'web/dist') -ArgumentList "-c `"$serve`"" -PassThru -WindowStyle Hidden
try {
    $ready = $false
    for ($attempt = 0; $attempt -lt 30; $attempt++) {
        if ($server.HasExited) { throw 'Web test server exited' }
        try {
            $null = Invoke-WebRequest $env:TAPNOTES_URL -UseBasicParsing -TimeoutSec 2
            $ready = $true
            break
        } catch { Start-Sleep -Seconds 1 }
    }
    if (!$ready) { throw 'Web test server did not start' }
    node .claude/skills/run-tapnotes-web/page.mjs check
    if ($LASTEXITCODE -ne 0) { throw 'Browser checks failed' }
    if ($env:TAPNOTES_SCREENSHOTS) {
        node .claude/skills/run-tapnotes-web/page.mjs screens $env:TAPNOTES_SCREENSHOTS
        if ($LASTEXITCODE -ne 0) { throw 'Screenshots failed' }
    }
} finally {
    if (!$server.HasExited) { Stop-Process -InputObject $server }
}
