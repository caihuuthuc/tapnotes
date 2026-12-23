# Reads and presses the TapNotes desktop window by text, without the mouse. Its data is a test folder.
#   window.ps1 up                      app built and opened
#   window.ps1 show                    text in the window, one item per line
#   window.ps1 tap "text" "text"       press in order, then show
#   window.ps1 shot out.png            picture of the window alone
#   window.ps1 down                    app closed
param([Parameter(Mandatory)][ValidateSet('up', 'show', 'tap', 'shot', 'down')][string]$Command,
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
$test = Join-Path $env:TEMP 'tapnotes-desktop-test'
$pidFile = Join-Path $test 'pid'
$exe = Join-Path $root 'target\debug\tapnotes.exe'

# Only the app this script started: the user may have their own open.
function Get-App {
    if (-not (Test-Path $pidFile)) { return }
    Get-Process -Id (Get-Content $pidFile) -ErrorAction SilentlyContinue | Where-Object { $_.Path -eq $exe }
}

# The debug build has a console too, so the window is found by its name.
function Get-Window {
    $app = Get-App
    if (-not $app) { throw 'The app is not open: run window.ps1 up' }
    $ae = [Windows.Automation.AutomationElement]
    $mine = New-Object Windows.Automation.AndCondition(
        (New-Object Windows.Automation.PropertyCondition($ae::ProcessIdProperty, $app.Id)),
        (New-Object Windows.Automation.PropertyCondition($ae::NameProperty, 'TapNotes')))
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

function Show-Items { Get-Items | ForEach-Object { $_.Current.Name } }

switch ($Command) {
    'up' {
        if (Get-App) { throw 'Already open: run window.ps1 down first' }
        Push-Location $root
        try { cargo build -q -p tapnotes-desktop } finally { Pop-Location }
        if ($LASTEXITCODE -ne 0) { throw 'build failed' }
        New-Item -ItemType Directory -Force $test | Out-Null
        $env:APPDATA = $test
        (Start-Process $exe -PassThru).Id | Set-Content $pidFile
        Show-Items
    }
    'show' { Show-Items }
    'tap' {
        foreach ($text in $Rest) {
            $items = Get-Items
            $hit = @($items | Where-Object { $_.Current.Name -eq $text }) + @($items | Where-Object { $_.Current.Name.Contains($text) }) |
                Where-Object { $_.GetSupportedPatterns() -contains [Windows.Automation.InvokePattern]::Pattern } | Select-Object -First 1
            if (-not $hit) { Write-Host "No button '$text' in:"; Show-Items; exit 1 }
            $hit.GetCurrentPattern([Windows.Automation.InvokePattern]::Pattern).Invoke()
            Start-Sleep -Milliseconds 500
        }
        Show-Items
    }
    'shot' {
        $handle = [IntPtr](Get-Window).Current.NativeWindowHandle
        $box = New-Object Win+Box
        [void][Win]::GetClientRect($handle, [ref]$box)
        $picture = New-Object Drawing.Bitmap $box.Right, $box.Bottom
        $canvas = [Drawing.Graphics]::FromImage($picture)
        $target = $canvas.GetHdc()
        $ok = [Win]::PrintWindow($handle, $target, 3) # the client area, drawn by the GPU
        $canvas.ReleaseHdc($target)
        if (-not $ok) { throw 'no picture' }
        $picture.Save($ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($Rest[0]))
    }
    'down' { $app = Get-App; if ($app) { Stop-Process $app; $app.WaitForExit() }; Remove-Item $pidFile -ErrorAction SilentlyContinue }
}
