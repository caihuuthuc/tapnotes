# Lists the commits that carry no "reviewed" note, which the code-review skill writes. Those only in backlog/ are left out.
# Run from anywhere: powershell -ExecutionPolicy Bypass -File scripts/unreviewed.ps1 [-Base origin/develop] [-To HEAD]
param([string]$Base = 'origin/develop', [string]$To = 'HEAD')

$ErrorActionPreference = 'Stop'
try { [Console]::OutputEncoding = [Text.Encoding]::UTF8 } catch {}
Set-Location (Split-Path -Parent $PSScriptRoot)

$reviewed = @(git notes --ref=reviewed list | ForEach-Object { $_.Split(' ')[1] })
$commits = git log --no-merges --format='%H %h %s' "$Base..$To" -- . ':(exclude)backlog'
if ($LASTEXITCODE -ne 0) { throw "git log $Base..$To" }
$open = @($commits | Where-Object { $_ -and $reviewed -notcontains $_.Split(' ')[0] })
Write-Host "$($open.Count) commits not reviewed"
$open | ForEach-Object { Write-Host "  $($_.Split(' ', 2)[1])" }
