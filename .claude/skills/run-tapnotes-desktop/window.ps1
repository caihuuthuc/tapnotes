# Reads and presses the TapNotes desktop window by text, without the mouse. Its data is a test folder.
#   window.ps1 up                      app built and opened
#   window.ps1 show                    text in the window, one item per line
#   window.ps1 tap "text" "text"       press in order, then show
#   window.ps1 shot out.png            picture of the window alone
#   window.ps1 down                    app closed
#   window.ps1 readme                  the desktop picture of README.md taken again, from empty data
# With -Cheatsheet they are all about the Cheatsheet.
param([Parameter(Mandatory)][ValidateSet('up', 'show', 'tap', 'shot', 'down', 'readme')][string]$Command,
    [switch]$Cheatsheet,
    [Parameter(ValueFromRemainingArguments)][string[]]$Rest)

$ErrorActionPreference = 'Stop'
[Console]::OutputEncoding = [Text.Encoding]::UTF8
Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes, System.Drawing
Add-Type @'
using System; using System.Runtime.InteropServices;
public static class Win {
    [StructLayout(LayoutKind.Sequential)] public struct Box { public int Left, Top, Right, Bottom; }
    [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
    [DllImport("user32.dll")] public static extern bool GetClientRect(IntPtr window, out Box box);
    [DllImport("user32.dll")] public static extern bool IsIconic(IntPtr window);
    [DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr window, int how);
    [DllImport("user32.dll")] public static extern bool SetWindowPos(IntPtr window, IntPtr after, int x, int y, int w, int h, uint flags);
    [DllImport("user32.dll")] public static extern bool PrintWindow(IntPtr window, IntPtr target, uint flags);
}
'@
[void][Win]::SetProcessDPIAware()
$root = Resolve-Path (Join-Path $PSScriptRoot '..\..\..')
$name = if ($Cheatsheet) { 'cheatsheet' } else { 'desktop' }
$test = Join-Path $env:TEMP "tapnotes-$name-test"
$pidFile = Join-Path $test 'pid'
$exe = Join-Path $root "target\debug\$(if ($Cheatsheet) { 'tapnotes-cheatsheet' } else { 'tapnotes' }).exe"

# Only the app this script started: the user may have their own open.
function Get-App {
    if (-not (Test-Path $pidFile)) { return }
    Get-Process -Id (Get-Content $pidFile) -ErrorAction SilentlyContinue | Where-Object { $_.Path -eq $exe }
}

# The debug build has a console too, so the window is found by its name, or the class of an egui window:
# Windows PowerShell reads this file as ANSI, and the Cheatsheet has a Vietnamese name.
function Get-Window {
    $app = Get-App
    if (-not $app) { throw 'The app is not open: run window.ps1 up' }
    $ae = [Windows.Automation.AutomationElement]
    $mine = New-Object Windows.Automation.AndCondition(
        (New-Object Windows.Automation.PropertyCondition($ae::ProcessIdProperty, $app.Id)),
        $(if ($Cheatsheet) { New-Object Windows.Automation.PropertyCondition($ae::ClassNameProperty, 'Window Class') }
            else { New-Object Windows.Automation.PropertyCondition($ae::NameProperty, 'TapNotes') }))
    for ($i = 0; $i -lt 60; $i++) {
        $window = $ae::RootElement.FindFirst('Children', $mine)
        if ($window) {
            $handle = [IntPtr]$window.Current.NativeWindowHandle
            if ([Win]::IsIconic($handle)) {
                # A minimized app does not draw or react. Back without the focus, behind the user's windows.
                [void][Win]::ShowWindow($handle, 4)
                [void][Win]::SetWindowPos($handle, [IntPtr]1, 0, 0, 0, 0, 0x13)
                Start-Sleep -Milliseconds 500
            }
            return $window
        }
        Start-Sleep -Milliseconds 250
    }
    throw 'The window did not open'
}

function Get-Items {
    # The tree is empty until the app has drawn once with accessibility on.
    for ($i = 0; $i -lt 20; $i++) {
        $all = (Get-Window).FindAll('Descendants', [Windows.Automation.Condition]::TrueCondition)
        $named = @($all | Where-Object { $_.Current.Name })
        if ($named.Count -gt 5) { return $named }
        Start-Sleep -Milliseconds 250
    }
    throw 'cannot read the window'
}

function Open-App([string]$Data) {
    if (Get-App) { throw 'Already open: run window.ps1 down first' }
    Push-Location $root
    try { cargo build -q -p "tapnotes-$name" } finally { Pop-Location }
    if ($LASTEXITCODE -ne 0) { throw 'build failed' }
    New-Item -ItemType Directory -Force $test, $Data | Out-Null
    $env:APPDATA = $Data
    (Start-Process $exe -PassThru).Id | Set-Content $pidFile
}

function Close-App {
    $app = Get-App
    if ($app) { Stop-Process $app; $app.WaitForExit() }
    Remove-Item $pidFile -ErrorAction SilentlyContinue
}

function Invoke-Button([string]$Text) {
    $invoke = [Windows.Automation.InvokePattern]::Pattern
    $toggle = [Windows.Automation.TogglePattern]::Pattern
    $select = [Windows.Automation.SelectionItemPattern]::Pattern
    $items = Get-Items
    $hit = @($items | Where-Object { $_.Current.Name -eq $Text }) + @($items | Where-Object { $_.Current.Name.Contains($Text) }) |
        Where-Object { $_.GetSupportedPatterns() | Where-Object { $_ -in $invoke, $toggle, $select } } | Select-Object -First 1
    if (-not $hit) { Write-Host "No button '$Text' in:"; Show-Items | Write-Host; throw "No button '$Text'" }
    # A button that stays chosen can only be toggled, one of several only selected.
    if ($hit.GetSupportedPatterns() -contains $invoke) { $hit.GetCurrentPattern($invoke).Invoke() }
    elseif ($hit.GetSupportedPatterns() -contains $toggle) { $hit.GetCurrentPattern($toggle).Toggle() }
    else { $hit.GetCurrentPattern($select).Select() }
    Start-Sleep -Milliseconds 500
}

function Save-Picture([string]$Path) {
    $handle = [IntPtr](Get-Window).Current.NativeWindowHandle
    $box = New-Object Win+Box
    [void][Win]::GetClientRect($handle, [ref]$box)
    $picture = New-Object Drawing.Bitmap $box.Right, $box.Bottom
    $canvas = [Drawing.Graphics]::FromImage($picture)
    $target = $canvas.GetHdc()
    $ok = [Win]::PrintWindow($handle, $target, 3) # the client area, drawn by the GPU
    $canvas.ReleaseHdc($target)
    if (-not $ok) { throw 'no picture' }
    $picture.Save($Path)
}

function Show-Items { Get-Items | ForEach-Object { $_.Current.Name } }

switch ($Command) {
    'up' { Open-App $test; Show-Items }
    'show' { Show-Items }
    'tap' { $Rest | ForEach-Object { Invoke-Button $_ }; Show-Items }
    'shot' { Save-Picture $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($Rest[0]) }
    'down' { Close-App }
    'readme' {
        $data = Join-Path $test 'readme'
        Remove-Item -Recurse -Force $data -ErrorAction SilentlyContinue
        if ($Cheatsheet) {
            # Am in its first Inversion.
            $settings = New-Item -ItemType Directory (Join-Path $data 'TapNotes\cheatsheet')
            '{"tab":"Chords","chords":{"name":5,"kind":1,"inversion":1}}' | Set-Content (Join-Path $settings 'cheatsheet.json')
        }
        Open-App $data
        try {
            # Off the screen, where the mouse cannot highlight anything.
            [void][Win]::SetWindowPos([IntPtr](Get-Window).Current.NativeWindowHandle, [IntPtr]1, -5000, 0, 0, 0, 0x11)
            if (-not $Cheatsheet) {
                # The button that makes a copy to edit. By its number: Windows PowerShell reads this file as ANSI.
                Invoke-Button "Sao ch$([char]0xE9)p"
            }
            Save-Picture (Join-Path $root "docs\images\$(if ($Cheatsheet) { 'cheatsheet' } else { 'desktop-app' }).png")
        } finally { Close-App }
    }
}
