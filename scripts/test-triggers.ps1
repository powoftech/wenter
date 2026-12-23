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
    [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
    [DllImport("user32.dll")] public static extern IntPtr SetThreadDpiAwarenessContext(IntPtr context);
    [DllImport("dwmapi.dll")] public static extern int DwmGetWindowAttribute(IntPtr window, int id, out RECT rect, int size);
}
'@
[void][Native]::SetThreadDpiAwarenessContext([IntPtr]-4)

$Ctrl, $Alt, $C, $X = @(0x11, 0x1D), @(0x12, 0x38), @(0x43, 0x2E), @(0x58, 0x2D)
$folder = Join-Path $env:TEMP "wenter-e2e-$PID"
$configFile = "$folder\wenter\config.toml"
[void](New-Item -ItemType Directory "$folder\wenter")
# Not the first start, so settings stay closed.
[void](New-Item "$folder\wenter\opened")

function Set-Settings([int]$First) {
    Set-Content $configFile "[tap]`nkey = `"LeftCtrl`"`n[size]`npresets = [{ width = $First, height = $First }, { width = 40, height = 40 }]" -Encoding ASCII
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
function Send-Shortcut {
    try { Send-Key $Ctrl; Send-Key $Alt; Send-Key $C; Wait-Events 30 }
    finally { $C, $Alt, $Ctrl | ForEach-Object { Send-Key $_ -Up } }
    Wait-Events 250
}
function Get-Percent {
    $rect = New-Object Native+RECT
    [void][Native]::DwmGetWindowAttribute($form.Handle, 9, [ref]$rect, 16)
    $work = [Windows.Forms.Screen]::FromHandle($form.Handle).WorkingArea
    [int](100 * ($rect.R - $rect.L) / $work.Width)
}
$script:failed = 0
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
    $form.Controls.Add((New-Object Windows.Forms.Label -Property @{ Text = 'Click here to start, then leave the keyboard alone for 15 seconds.'; Dock = 'Fill'; TextAlign = 'MiddleCenter' }))
    $form.Show()
    $clock = [Diagnostics.Stopwatch]::StartNew()
    while ([Native]::GetForegroundWindow() -ne $form.Handle) {
        if ($clock.Elapsed.TotalSeconds -gt 90) { throw 'Nobody clicked the test window.' }
        Wait-Events 50
    }
    Wait-Events 1000
    if ($agent.HasExited) { throw "The agent exited with code $($agent.ExitCode)" }
    $start = Get-Percent
    Send-Tap $Ctrl; Send-Tap $Ctrl; Wait-Events 200
    Assert-Percent 'two taps do nothing' $start
    Wait-Events 1200
    Send-Tap $Ctrl; Send-Tap $X; Send-Tap $Ctrl; Send-Tap $Ctrl; Wait-Events 200
    Assert-Percent 'another key in between resets the count' $start
    Wait-Events 1200
    1..3 | ForEach-Object { Send-Tap $Ctrl }; Wait-Events 200
    Assert-Percent 'three taps apply the first size' 70
    Send-Shortcut
    Assert-Percent 'the shortcut moves to the next size' 40
    Set-Settings 55; Wait-Events 600
    Send-Shortcut
    Assert-Percent 'edited settings apply without a restart' 55
    Set-Content $configFile '[tap' -Encoding ASCII; Wait-Events 600
    Send-Shortcut
    Assert-Percent 'a broken file keeps the last good settings' 40
    $agent.Refresh()
    "agent: {0:N1} MB working set, {1:N1} MB commit, {2:N0} ms CPU" -f ($agent.WorkingSet64 / 1MB), ($agent.PrivateMemorySize64 / 1MB), $agent.TotalProcessorTime.TotalMilliseconds
} finally {
    $form.Close()
    if (-not $agent.HasExited) { $agent.Kill() }
    Remove-Item -Recurse -Force $folder
}
exit $script:failed
