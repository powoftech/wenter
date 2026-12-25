# End-to-end check: runs the agent with temporary settings, opens a test window
# and sends real key presses. Stops if the test window ever loses focus.
param([string]$Exe = "$PSScriptRoot\..\target\debug\wenter.exe")
$ErrorActionPreference = 'Stop'
if (Get-Process wenter -ErrorAction SilentlyContinue) { throw 'Exit wenter first.' }

Add-Type -AssemblyName System.Windows.Forms
Add-Type @'
using System;
using System.Runtime.InteropServices;
public static class Native {
    [StructLayout(LayoutKind.Sequential)] public struct RECT { public int L, T, R, B; }
    [DllImport("user32.dll")] public static extern void keybd_event(byte vk, byte scan, uint flags, UIntPtr extra);
    [DllImport("user32.dll")] public static extern void mouse_event(uint flags, int x, int y, uint data, UIntPtr extra);
    [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] public static extern IntPtr FindWindow(string kind, string title);
    [DllImport("user32.dll")] public static extern IntPtr SetThreadDpiAwarenessContext(IntPtr context);
    [DllImport("dwmapi.dll")] public static extern int DwmGetWindowAttribute(IntPtr window, int id, out RECT rect, int size);
}
'@
[void][Native]::SetThreadDpiAwarenessContext([IntPtr]-4)

$Ctrl, $Alt, $C, $X, $Z = @(0x11, 0x1D), @(0x12, 0x38), @(0x43, 0x2E), @(0x58, 0x2D), @(0x5A, 0x2C)
$folder = Join-Path $env:TEMP "wenter-e2e-$PID"
$configFile = "$folder\wenter\config.toml"
[void](New-Item -ItemType Directory "$folder\wenter")
# Not the first start, so settings stay closed.
[void](New-Item "$folder\wenter\opened")

function Set-Settings([int]$First, [string]$More = '', [string]$Label = 'false') {
    Set-Content $configFile "$More`n[tap]`nkey = `"LeftCtrl`"`n[size]`nshow_label = $Label`npresets = [{ width = $First, height = $First }, { width = 40, height = 40 }]" -Encoding ASCII
}
function Wait-Events([int]$Milliseconds) {
    $clock = [Diagnostics.Stopwatch]::StartNew()
    while ($clock.ElapsedMilliseconds -lt $Milliseconds) { [Windows.Forms.Application]::DoEvents(); Start-Sleep -Milliseconds 5 }
}
function Send-Key($Key, [switch]$Up) {
    if (-not $Up -and [Native]::GetForegroundWindow() -ne $form.Handle) { throw 'The test window lost focus. Nothing more was typed.' }
    [Native]::keybd_event($Key[0], $Key[1], $(if ($Up) { 2 } else { 0 }), [UIntPtr]::Zero)
}
function Send-Tap($Key) { Send-Key $Key; Wait-Events 30; Send-Key $Key -Up; Wait-Events 60 }
function Send-Shortcut($Key = $C) {
    try { Send-Key $Ctrl; Send-Key $Alt; Send-Key $Key; Wait-Events 30 }
    finally { $Key, $Alt, $Ctrl | ForEach-Object { Send-Key $_ -Up } }
    Wait-Events 250
}
function Get-Percent {
    $rect = New-Object Native+RECT
    [void][Native]::DwmGetWindowAttribute($form.Handle, 9, [ref]$rect, 16)
    $work = [Windows.Forms.Screen]::FromHandle($form.Handle).WorkingArea
    [int](100 * ($rect.R - $rect.L) / $work.Width)
}
function Send-CtrlClick {
    [Windows.Forms.Cursor]::Position = $form.PointToScreen((New-Object Drawing.Point ($form.ClientSize.Width / 2), ($form.ClientSize.Height / 2)))
    try { Send-Key $Ctrl; Wait-Events 30; [Native]::mouse_event(2, 0, 0, 0, [UIntPtr]::Zero); [Native]::mouse_event(4, 0, 0, 0, [UIntPtr]::Zero); Wait-Events 30 }
    finally { Send-Key $Ctrl -Up }
    Wait-Events 60
}
# Opens a window in the corner and says whether it moved to the center.
function Test-NewWindow {
    $new = New-Object Windows.Forms.Form -Property @{ Text = 'wenter new window'; Width = 400; Height = 300; StartPosition = 'Manual'; TopMost = $true; Location = '0, 0' }
    try {
        $new.Show(); $new.Activate(); Wait-Events 700
        $work = [Windows.Forms.Screen]::FromHandle($new.Handle).WorkingArea
        $middle = $new.Left + $new.Width / 2
        [Math]::Abs($middle - $work.Left - $work.Width / 2) -le 2 -and $new.Width -eq 400
    } finally { $new.Close(); $form.Activate(); Wait-Events 150 }
}
# Maximizes the test window over a place in the corner, restores it and says
# whether it moved to the center with the size it had.
function Test-RestoredWindow {
    $form.Location = '0, 0'; Wait-Events 100
    $size = $form.Size
    $form.WindowState = 'Maximized'; Wait-Events 500
    $form.WindowState = 'Normal'; Wait-Events 500
    $work = [Windows.Forms.Screen]::FromHandle($form.Handle).WorkingArea
    $middle = $form.Left + $form.Width / 2
    [Math]::Abs($middle - $work.Left - $work.Width / 2) -le 2 -and $form.Size -eq $size
}
$script:failed = 0
function Assert-That([string]$Name, [bool]$Passed) {
    if ($Passed) { "ok    $Name" } else { $script:failed++; "FAIL  $Name" }
}
function Assert-Percent([string]$Name, [int]$Expected) {
    $actual = Get-Percent
    if ($actual -eq $Expected) { "ok    $Name ($actual%)" } else { $script:failed++; "FAIL  $Name (expected $Expected%, got $actual%)" }
}

Set-Settings 70
$realAppData = $env:APPDATA
$env:APPDATA = $folder
$agent = Start-Process $Exe --agent -PassThru
$env:APPDATA = $realAppData
$form = New-Object Windows.Forms.Form -Property @{ Text = 'wenter test'; Width = 500; Height = 400; TopMost = $true }
try {
    $form.Controls.Add((New-Object Windows.Forms.Label -Property @{ Text = 'Click here to start, then leave the keyboard alone for 30 seconds.'; Dock = 'Fill'; TextAlign = 'MiddleCenter' }))
    $form.Show()
    $clock = [Diagnostics.Stopwatch]::StartNew()
    while ([Native]::GetForegroundWindow() -ne $form.Handle) {
        if ($clock.Elapsed.TotalSeconds -gt 90) { throw 'Nobody clicked the test window.' }
        Wait-Events 50
    }
    Wait-Events 1000
    if ($agent.HasExited) { throw "The agent exited with code $($agent.ExitCode)" }
    $start = Get-Percent
    $place = $form.Bounds
    Send-Tap $Ctrl; Send-Tap $Ctrl; Wait-Events 200
    Assert-Percent 'two taps do nothing' $start
    Wait-Events 1200
    Send-Tap $Ctrl; Send-Tap $X; Send-Tap $Ctrl; Send-Tap $Ctrl; Wait-Events 200
    Assert-Percent 'another key in between resets the count' $start
    Wait-Events 1200
    1..3 | ForEach-Object { Send-CtrlClick }; Wait-Events 200
    Assert-Percent 'clicks while the key is held are no taps' $start
    Wait-Events 1200
    1..3 | ForEach-Object { Send-Tap $Ctrl }; Wait-Events 200
    Assert-Percent 'three taps apply the first size' 70
    Send-Shortcut
    Assert-Percent 'the shortcut moves to the next size' 40
    Send-Shortcut $Z
    Assert-That 'undo returns to the exact old place' ($form.Bounds -eq $place)
    Set-Settings 55; Wait-Events 600
    Send-Shortcut
    Assert-Percent 'edited settings apply without a restart' 55
    Set-Content $configFile '[tap' -Encoding ASCII; Wait-Events 600
    Send-Shortcut
    Assert-Percent 'a broken file keeps the last good settings' 40
    Assert-That 'new windows stay put by default' (-not (Test-NewWindow))
    $on = "[new_windows]`nenabled = true"
    Set-Settings 55 $on; Wait-Events 600
    Assert-That 'new windows are centered and keep their size when turned on' (Test-NewWindow)
    Assert-That 'restored windows stay put by default' (-not (Test-RestoredWindow))
    $restored = "[restored_windows]`nenabled = true"
    Set-Settings 55 $restored; Wait-Events 600
    Assert-That 'restored windows are centered and keep their size when turned on' (Test-RestoredWindow)
    Send-Shortcut $Z
    Assert-That 'undo returns a restored window to its old place' ($form.Left -eq 0 -and $form.Top -eq 0)
    $app = [IO.Path]::GetFileName((Get-Process -Id $PID).Path)
    Set-Settings 55 "$on`n[[apps]]`nname = `"$app`"`ntriggers = false"; Wait-Events 600
    Assert-That 'an excluded app keeps its new windows' (-not (Test-NewWindow))
    Set-Settings 55 "$restored`n[[apps]]`nname = `"$app`"`ntriggers = false"; Wait-Events 600
    Assert-That 'an excluded app keeps its restored windows' (-not (Test-RestoredWindow))
    $before = Get-Percent
    Send-Shortcut
    Assert-Percent 'an excluded app ignores the shortcut' $before
    Set-Settings 55 "[[apps]]`nname = `"$app`"`nsize = `"own`"`npresets = [{ width = 48, height = 48 }]"; Wait-Events 600
    Send-Shortcut
    Assert-Percent 'an app can have its own size' 48
    Set-Settings 55 '' 'true'; Wait-Events 600
    # PowerShell would pass $null as an empty title.
    $none = [NullString]::Value
    Assert-That 'no size label before a change' ([Native]::FindWindow('wenter-size-label', $none) -eq [IntPtr]::Zero)
    Send-Shortcut
    Assert-Percent 'the size still changes with the label on' 55
    Assert-That 'the label shows without taking focus' ([Native]::FindWindow('wenter-size-label', $none) -ne [IntPtr]::Zero -and [Native]::GetForegroundWindow() -eq $form.Handle)
    Wait-Events 1200
    Assert-That 'the label goes away' ([Native]::FindWindow('wenter-size-label', $none) -eq [IntPtr]::Zero)
    $agent.Refresh()
    "agent: {0:N1} MB working set, {1:N1} MB commit, {2:N0} ms CPU" -f ($agent.WorkingSet64 / 1MB), ($agent.PrivateMemorySize64 / 1MB), $agent.TotalProcessorTime.TotalMilliseconds
} finally {
    $form.Close()
    if (-not $agent.HasExited) { $agent.Kill() }
    Remove-Item -Recurse -Force $folder
}
exit $script:failed
