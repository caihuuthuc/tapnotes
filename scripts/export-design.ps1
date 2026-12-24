# Exports every page of docs/design/*.figcraft to a picture beside it: page "Ear training" of mobile.figcraft
# becomes mobile-ear-training.png. Save the file in FigCraft first.
# Run from anywhere: powershell -ExecutionPolicy Bypass -File scripts/export-design.ps1

$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.Drawing
$design = Join-Path (Split-Path -Parent $PSScriptRoot) 'docs\design'
$cli = Get-ChildItem "$env:LOCALAPPDATA\Programs\figcraft" -Recurse -Filter figcraft-cli.exe | Sort-Object LastWriteTime | Select-Object -Last 1
if (-not $cli) { throw 'figcraft-cli.exe not found in %LOCALAPPDATA%\Programs\figcraft' }

$margin = 60
$page = Join-Path $env:TEMP 'tapnotes-design-page.png'
foreach ($file in Get-ChildItem $design -Filter *.figcraft) {
    $pages = & $cli.FullName info $file.FullName | Select-String '^page \d+ "(.+)":' | ForEach-Object { $_.Matches[0].Groups[1].Value }
    foreach ($name in $pages) {
        & $cli.FullName render $file.FullName --page $name --out $page | Out-Null
        if ($LASTEXITCODE -ne 0) { throw "$($file.Name), page $name" }
        $out = "$($file.BaseName)-$($name.ToLower().Replace(' ', '-')).png"
        $render = New-Object Drawing.Bitmap $page
        $picture = New-Object Drawing.Bitmap ($render.Width + 2 * $margin), ($render.Height + 2 * $margin), 'Format24bppRgb'
        $canvas = [Drawing.Graphics]::FromImage($picture)
        $canvas.Clear($render.GetPixel(0, 0))
        $canvas.DrawImage($render, $margin, $margin, $render.Width, $render.Height)
        $canvas.Dispose(); $render.Dispose()
        $picture.Save((Join-Path $design $out), 'Png')
        $picture.Dispose()
        Write-Host $out
    }
}
Remove-Item $page
