# Reads and presses the TapNotes desktop window by text, without the mouse. Its data is a test folder.
#   window.ps1 up                      app built and opened
#   window.ps1 show                    text in the window, one item per line
#   window.ps1 tap "text" "text"       press in order, then show
#   window.ps1 shot out.png            picture of the window alone
#   window.ps1 down                    app closed
#   window.ps1 readme                  the desktop picture of README.md taken again, from empty data
# With -Cheatsheet they are all about the Cheatsheet, which then runs beside the one the user has open. Only then:
#   window.ps1 look out.png a.json     picture with these settings: opened off the screen and closed again
#   window.ps1 drag                    window moved and resized with the real mouse; not while the PC is in use
param([Parameter(Mandatory)][ValidateSet('up', 'show', 'tap', 'shot', 'down', 'readme', 'look', 'drag')][string]$Command,
    [switch]$Cheatsheet,
    [switch]$IncludeTitleBar,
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
    [StructLayout(LayoutKind.Sequential)] public struct Spot { public int X, Y; }
    [StructLayout(LayoutKind.Sequential)] public struct LastInput { public uint Size, Time; }
    [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr window, out Box box);
    [DllImport("user32.dll")] public static extern IntPtr WindowFromPoint(Spot spot);
    [DllImport("user32.dll")] public static extern bool GetCursorPos(out Spot spot);
    [DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
    [DllImport("user32.dll")] public static extern void mouse_event(uint what, int x, int y, uint data, UIntPtr extra);
    [DllImport("user32.dll")] static extern bool GetLastInputInfo(ref LastInput input);
    public static uint IdleMs() {
        var input = new LastInput { Size = 8 };
        GetLastInputInfo(ref input);
        return (uint)Environment.TickCount - input.Time;
    }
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
    Show-State
    throw 'The window did not open'
}

# What can tell why a window or its picture is missing.
function Show-State {
    $app = Get-App
    Write-Host "running: $([bool]$app); last input $([Win]::IdleMs()) ms ago; locked: $([bool](Get-Process LogonUI -ErrorAction SilentlyContinue))"
    if ($app) {
        $ae = [Windows.Automation.AutomationElement]
        $its = New-Object Windows.Automation.PropertyCondition($ae::ProcessIdProperty, $app.Id)
        $ae::RootElement.FindAll('Children', $its) | ForEach-Object {
            $w = $_.Current
            Write-Host "window: class '$($w.ClassName)', $($w.BoundingRectangle), minimized $([Win]::IsIconic([IntPtr]$w.NativeWindowHandle))"
        }
    }
    Get-ChildItem $test -Recurse -Filter '*.log' -ErrorAction SilentlyContinue | Sort-Object LastWriteTime |
        Select-Object -Last 1 | ForEach-Object { Get-Content $_.FullName -Tail 5 | Write-Host }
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
    if ($Cheatsheet) { $env:TAPNOTES_CHEATSHEET_TRIAL = '1' }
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
    if ($IncludeTitleBar) {
        [void][Win]::GetWindowRect($handle, [ref]$box)
        $width = $box.Right - $box.Left
        $height = $box.Bottom - $box.Top
        $flags = 2
    } else {
        [void][Win]::GetClientRect($handle, [ref]$box)
        $width = $box.Right
        $height = $box.Bottom
        $flags = 3
    }
    $picture = New-Object Drawing.Bitmap $width, $height
    $canvas = [Drawing.Graphics]::FromImage($picture)
    # All of one colour until the app has drawn.
    for ($i = 0; $i -lt 20; $i++) {
        $target = $canvas.GetHdc()
        $ok = [Win]::PrintWindow($handle, $target, $flags)
        $canvas.ReleaseHdc($target)
        $colours = 0..199 | ForEach-Object { $picture.GetPixel([Math]::Floor($_ * $width / 200), [Math]::Floor($_ * $height / 200)).ToArgb() } | Sort-Object -Unique
        if ($ok -and @($colours).Count -gt 1) { $picture.Save($Path); return }
        Start-Sleep -Milliseconds 250
    }
    Show-State
    throw "no picture: PrintWindow $ok, $(@($colours).Count) colours"
}

# Opens the app with empty data, or with a file of settings, takes its picture off the screen and closes it.
function Save-Look([string]$Path, [string]$Settings, [string]$Press) {
    $data = Join-Path $test 'look'
    Remove-Item -Recurse -Force $data -ErrorAction SilentlyContinue
    if ($Settings) {
        $folder = New-Item -ItemType Directory (Join-Path $data 'TapNotes\cheatsheet')
        Copy-Item $Settings (Join-Path $folder 'cheatsheet.json')
    }
    Open-App $data
    try {
        # Off the screen, where the mouse cannot highlight anything.
        [void][Win]::SetWindowPos([IntPtr](Get-Window).Current.NativeWindowHandle, [IntPtr]1, -5000, 0, 0, 0, 0x11)
        if ($Press) { Invoke-Button $Press }
        Save-Picture $Path
    } finally { Close-App }
}

function Move-Mouse([int]$X, [int]$Y, [int]$Right, [int]$Down) {
    $handle = [IntPtr](Get-Window).Current.NativeWindowHandle
    if ([Win]::WindowFromPoint((New-Object Win+Spot -Property @{ X = $X; Y = $Y })) -ne $handle) { throw "Another window is at $X, $Y" }
    [void][Win]::SetCursorPos($X, $Y)
    Start-Sleep -Milliseconds 150
    [Win]::mouse_event(2, 0, 0, 0, [UIntPtr]::Zero)
    try {
        1..10 | ForEach-Object { Start-Sleep -Milliseconds 30; [void][Win]::SetCursorPos($X + $Right * $_ / 10, $Y + $Down * $_ / 10) }
    } finally { [Win]::mouse_event(4, 0, 0, 0, [UIntPtr]::Zero) }
    Start-Sleep -Milliseconds 400
}

function Get-Place {
    $box = New-Object Win+Box
    [void][Win]::GetWindowRect([IntPtr](Get-Window).Current.NativeWindowHandle, [ref]$box)
    $box
}

function Test-Drag {
    if ([Win]::IdleMs() -lt 120000) { throw 'The PC is in use: this takes the mouse, so try again when it was idle for 2 minutes' }
    $mouse = New-Object Win+Spot
    [void][Win]::GetCursorPos([ref]$mouse)
    $wrong = 0
    Open-App (Join-Path $test 'drag')
    try {
        [void](Get-Items)
        # Where it is taken, how far, and what that does to left, top, right and bottom.
        foreach ($try in @(
                @('an empty place moves it', { @(($b.Left + 12), ($b.Top + 300)) }, @(-120, 40), @(-120, 40, -120, 40)),
                @('the left edge resizes it', { @(($b.Left + 2), ($b.Top + 300)) }, @(-60, 0), @(-60, 0, 0, 0)),
                @('the corner resizes it', { @(($b.Right - 3), ($b.Bottom - 3)) }, @(40, -50), @(0, 0, 40, -50)))) {
            $b = Get-Place
            $at = & $try[1]
            Move-Mouse $at[0] $at[1] $try[2][0] $try[2][1]
            $a = Get-Place
            $moved = @(($a.Left - $b.Left), ($a.Top - $b.Top), ($a.Right - $b.Right), ($a.Bottom - $b.Bottom))
            # Windows starts to move it only some pixels after the press.
            $off = 0..3 | Where-Object { [Math]::Abs($moved[$_] - $try[3][$_]) -gt 15 }
            if ($off) { $wrong++ }
            "$(if ($off) { 'WRONG' } else { 'ok   ' }) $($try[0]): $($moved -join ', ')"
        }
    } finally {
        Close-App
        [void][Win]::SetCursorPos($mouse.X, $mouse.Y)
    }
    if ($wrong) { throw "$wrong wrong" }
}

function Show-Items { Get-Items | ForEach-Object { $_.Current.Name } }

switch ($Command) {
    'up' { Open-App $test; Show-Items }
    'show' { Show-Items }
    'tap' { $Rest | ForEach-Object { Invoke-Button $_ }; Show-Items }
    'shot' { Save-Picture $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($Rest[0]) }
    'down' { Close-App }
    'readme' {
        $picture = Join-Path $root "docs\images\$(if ($Cheatsheet) { 'cheatsheet' } else { 'desktop-app' }).png"
        if ($Cheatsheet) { Save-Look $picture (Join-Path $PSScriptRoot 'cheatsheet-readme.json') }
        # The button that makes a copy to edit. By its number: Windows PowerShell reads this file as ANSI.
        else { Save-Look $picture -Press "Sao ch$([char]0xE9)p" }
    }
    'look' {
        if (-not $Cheatsheet -or $Rest.Count -ne 2) { throw 'window.ps1 look out.png settings.json -Cheatsheet' }
        Save-Look $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($Rest[0]) (Resolve-Path $Rest[1])
    }
    'drag' {
        if (-not $Cheatsheet) { throw 'only with -Cheatsheet: the desktop app has a title bar' }
        Test-Drag
    }
}
