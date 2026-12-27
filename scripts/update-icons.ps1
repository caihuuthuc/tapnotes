# Regenerates packaged icons from the approved square mascot PNG.
param([string]$Source = 'docs/design/tapnotes-mascot.png', [switch]$Check)

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$sourcePath = if ([IO.Path]::IsPathRooted($Source)) { $Source } else { Join-Path $root $Source }
Add-Type -AssemblyName System.Drawing
$mascot = [Drawing.Bitmap]::new($sourcePath)
$different = @()

function New-IconPng([int]$Size, [int]$ArtworkSize) {
    $bitmap = [Drawing.Bitmap]::new($Size, $Size, [Drawing.Imaging.PixelFormat]::Format32bppArgb)
    $graphics = [Drawing.Graphics]::FromImage($bitmap)
    $stream = [IO.MemoryStream]::new()
    try {
        $graphics.InterpolationMode = [Drawing.Drawing2D.InterpolationMode]::HighQualityBicubic
        $graphics.PixelOffsetMode = [Drawing.Drawing2D.PixelOffsetMode]::HighQuality
        $inset = [int](($Size - $ArtworkSize) / 2)
        $graphics.DrawImage($mascot, $inset, $inset, $ArtworkSize, $ArtworkSize)
        $bitmap.Save($stream, [Drawing.Imaging.ImageFormat]::Png)
        return ,$stream.ToArray()
    } finally {
        $graphics.Dispose()
        $bitmap.Dispose()
        $stream.Dispose()
    }
}

try {
    if ($mascot.Width -ne $mascot.Height -or $mascot.GetPixel(0, 0).A -ne 0) {
        throw 'The mascot must be a square PNG with a transparent background.'
    }
    $sizes = 16, 24, 32, 48, 64, 128, 256
    $icons = @{}
    foreach ($size in $sizes) { $icons[$size] = New-IconPng $size $size }

    $stream = [IO.MemoryStream]::new()
    $writer = [IO.BinaryWriter]::new($stream)
    try {
        $writer.Write([uint16]0)
        $writer.Write([uint16]1)
        $writer.Write([uint16]$sizes.Count)
        $offset = 6 + 16 * $sizes.Count
        foreach ($size in $sizes) {
            $writer.Write([byte]($size % 256))
            $writer.Write([byte]($size % 256))
            $writer.Write([uint16]0)
            $writer.Write([uint16]1)
            $writer.Write([uint16]32)
            $writer.Write([int]$icons[$size].Length)
            $writer.Write([int]$offset)
            $offset += $icons[$size].Length
        }
        foreach ($size in $sizes) { $writer.Write([byte[]]$icons[$size]) }
        $outputs = @{
            'docs/images/tapnotes-octopus.ico' = $stream.ToArray()
            'desktop/assets/icon-256.png' = $icons[256]
            'android/app/src/main/res/drawable-nodpi/ic_launcher_foreground.png' = New-IconPng 432 260
            'web/icons/icon-192.png' = New-IconPng 192 192
            'web/icons/icon-512.png' = New-IconPng 512 512
        }
    } finally { $writer.Dispose() }

    foreach ($relative in $outputs.Keys) {
        $path = Join-Path $root $relative
        if (!$Check) {
            [IO.File]::WriteAllBytes($path, $outputs[$relative])
        } elseif (!(Test-Path -LiteralPath $path) -or
            ![Linq.Enumerable]::SequenceEqual([byte[]][IO.File]::ReadAllBytes($path), [byte[]]$outputs[$relative])) {
            $different += $relative
        }
    }
    if ($different) { throw "Run scripts/update-icons.ps1 to regenerate: $($different -join ', ')" }
} finally { $mascot.Dispose() }
