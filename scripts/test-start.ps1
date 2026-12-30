# End-to-end check of starting, opening again and exiting, with temporary
# settings. Needs no input. The installed scheduled task would start the
# installed copy instead, so uninstall Wenter first.
param([string]$Exe = "$PSScriptRoot\..\target\debug\wenter.exe")
$ErrorActionPreference = 'Stop'
$Exe = (Resolve-Path $Exe).Path
if (Get-Process wenter, wenter-settings -ErrorAction SilentlyContinue) { throw 'Exit Wenter first.' }
if (Get-ScheduledTask wenter -ErrorAction SilentlyContinue) { throw 'Uninstall Wenter first.' }

Add-Type @'
using System;
using System.Runtime.InteropServices;
public static class Native {
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] public static extern IntPtr FindWindowW(string className, string title);
    [DllImport("user32.dll")] public static extern bool PostMessageW(IntPtr window, uint message, IntPtr wparam, IntPtr lparam);
    [DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr window, int command);
    [DllImport("user32.dll")] public static extern bool IsIconic(IntPtr window);
}
'@
$WM_CLOSE, $WM_KEYDOWN, $WM_CONTEXTMENU, $WM_TRAY = 0x10, 0x100, 0x7B, 0x8001
$VK_UP, $VK_RETURN, $SW_MINIMIZE = 0x26, 0x0D, 6

function Get-Settings { [Native]::FindWindowW('GpuiFast::Window', 'Wenter') }
function Get-Tray { [Native]::FindWindowW('wenter-agent', 'Wenter') }
function Get-Count { @(Get-Process wenter, wenter-settings -ErrorAction SilentlyContinue).Count }
function Send-Message([IntPtr]$Window, [int]$Message, [int]$First = 0, [int]$Second = 0) {
    [void][Native]::PostMessageW($Window, $Message, $First, $Second)
}
function Start-Wenter { Start-Process $Exe }
# Exit is the last item of the tray menu.
function Select-Exit {
    Start-Sleep -Milliseconds 500
    Send-Message (Get-Tray) $WM_TRAY 0x00640064 (0x10000 + $WM_CONTEXTMENU)
    Start-Sleep -Milliseconds 500
    foreach ($key in $VK_UP, $VK_RETURN) { Send-Message (Get-Tray) $WM_KEYDOWN $key 1; Start-Sleep -Milliseconds 100 }
}
$script:failed = 0
function Assert-Soon([string]$Name, [scriptblock]$Condition) {
    foreach ($attempt in 1..60) {
        if (& $Condition) { return "ok    $Name" }
        Start-Sleep -Milliseconds 100
    }
    $script:failed++
    "FAIL  $Name"
}

$folder = Join-Path $env:TEMP "wenter-start-$PID"
[void](New-Item -ItemType Directory "$folder\wenter")
$realAppData = $env:APPDATA
$env:APPDATA = $folder
$none = [IntPtr]::Zero
try {
    Start-Wenter
    Assert-Soon 'the first start opens the tray icon and settings' { (Get-Tray) -ne $none -and (Get-Settings) -ne $none }
    $first = Get-Settings
    [void][Native]::ShowWindow($first, $SW_MINIMIZE)
    Start-Wenter
    Assert-Soon 'opening Wenter again restores the same window' { -not [Native]::IsIconic($first) -and (Get-Settings) -eq $first -and (Get-Count) -eq 2 }
    Send-Message $first $WM_CLOSE
    Assert-Soon 'closing settings leaves the tray icon' { (Get-Settings) -eq $none -and (Get-Tray) -ne $none -and (Get-Count) -eq 1 }
    Start-Wenter
    Assert-Soon 'opening Wenter again shows settings' { (Get-Settings) -ne $none }
    Select-Exit
    Assert-Soon 'Exit closes settings too' { (Get-Count) -eq 0 }

    Start-Wenter
    Assert-Soon 'the second start opens the tray icon' { (Get-Tray) -ne $none }
    Start-Sleep -Seconds 2
    Assert-Soon 'and nothing else' { (Get-Settings) -eq $none -and (Get-Count) -eq 1 }
    Select-Exit
    Assert-Soon 'Exit works without settings' { (Get-Count) -eq 0 }

    Set-Content "$folder\wenter\config.toml" "[general]`nopen_settings_on_start = true" -Encoding ASCII
    Start-Wenter
    Assert-Soon 'with the option on, every start opens both' { (Get-Tray) -ne $none -and (Get-Settings) -ne $none }
    Select-Exit
    Assert-Soon 'Exit closes both' { (Get-Count) -eq 0 }

    Start-Wenter
    Assert-Soon 'both are open again' { (Get-Tray) -ne $none -and (Get-Settings) -ne $none }
    $exit = Start-Process $Exe '--exit' -Wait -PassThru
    $left = Get-Count
    Assert-Soon '--exit returns once both are closed' { $exit.ExitCode -eq 0 -and $left -eq 0 }
    $exit = Start-Process $Exe '--exit' -Wait -PassThru
    Assert-Soon '--exit is fine when nothing runs' { $exit.ExitCode -eq 0 }
} finally {
    $env:APPDATA = $realAppData
    Get-Process wenter, wenter-settings -ErrorAction SilentlyContinue | Where-Object { (Split-Path $_.Path) -eq (Split-Path $Exe) } | Stop-Process -Force -PassThru | Wait-Process
    Remove-Item -Recurse -Force $folder
}
if ($script:failed) { throw "$script:failed checks failed." }
