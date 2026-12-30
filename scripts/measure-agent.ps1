# Reports the memory and CPU time of the agent in the notification area.
# Without -Exe it only watches the one that is running. With -Exe it runs that
# file with temporary settings, at rest and while keys and a window are busy, with
# automatic centering off and on. That needs Wenter closed and takes a minute.
param([string]$Exe, [int]$Seconds = 8)
$ErrorActionPreference = 'Stop'

function Measure-Cpu($Process, [scriptblock]$Meanwhile = { Start-Sleep -Milliseconds 100 }) {
    $Process.Refresh()
    $before = $Process.TotalProcessorTime
    $clock = [Diagnostics.Stopwatch]::StartNew()
    while ($clock.Elapsed.TotalSeconds -lt $Seconds) { & $Meanwhile }
    $Process.Refresh()
    ($Process.TotalProcessorTime - $before).TotalMilliseconds / $clock.Elapsed.TotalSeconds
}
function Show-Result([string]$Name, $Process, [double]$Cpu) {
    '{0,-36} {1,5:N2} ms CPU per second, working set {2:N1} MB, commit {3:N1} MB' -f $Name, $Cpu,
        ($Process.WorkingSet64 / 1MB), ($Process.PrivateMemorySize64 / 1MB)
}

$running = Get-Process wenter -ErrorAction SilentlyContinue
if (-not $Exe) {
    if (-not $running) { throw 'Wenter is not running. Pass -Exe to start one.' }
    foreach ($process in $running) { Show-Result "process $($process.Id)" $process (Measure-Cpu $process) }
    return
}
if ($running) { throw 'Exit Wenter first.' }

Add-Type -AssemblyName System.Windows.Forms
Add-Type @'
using System;
using System.Runtime.InteropServices;
public static class Input {
    [DllImport("user32.dll")] public static extern void keybd_event(byte vk, byte scan, uint flags, UIntPtr extra);
    [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
}
'@
# A key that no app reacts to.
$F24 = 0x87
$folder = Join-Path $env:TEMP "wenter-measure-$PID"
[void](New-Item -ItemType Directory "$folder\wenter")
# Not the first start, so settings stay closed.
[void](New-Item "$folder\wenter\opened")
$form = New-Object Windows.Forms.Form -Property @{ Text = 'wenter measure'; Width = 400; Height = 300; TopMost = $true }
$realAppData = $env:APPDATA
try {
    $form.Show()
    $form.Activate()
    foreach ($automatic in 'false', 'true') {
        Set-Content "$folder\wenter\config.toml" "[new_windows]`nenabled = $automatic`n[restored_windows]`nenabled = $automatic" -Encoding ASCII
        $env:APPDATA = $folder
        try { $process = Start-Process $Exe --agent -PassThru } finally { $env:APPDATA = $realAppData }
        try {
            Start-Sleep -Seconds 1
            $name = if ($automatic -eq 'true') { 'automatic' } else { 'default' }
            Show-Result "$name, at rest" $process (Measure-Cpu $process)
            Show-Result "$name, 50 keys per second" $process (Measure-Cpu $process {
                foreach ($flags in 0, 2) { [Input]::keybd_event($F24, 0, $flags, [UIntPtr]::Zero) }
                [Windows.Forms.Application]::DoEvents()
                Start-Sleep -Milliseconds 20
            })
            if ([Input]::GetForegroundWindow() -ne $form.Handle) { "$name, a moving window: skipped, the test window is not in front"; continue }
            Show-Result "$name, a moving window" $process (Measure-Cpu $process {
                $form.Left = 200 + ($form.Left + 1) % 200
                [Windows.Forms.Application]::DoEvents()
                Start-Sleep -Milliseconds 10
            })
        } finally {
            if (-not $process.HasExited) { $process.Kill(); [void]$process.WaitForExit(5000) }
        }
    }
} finally {
    $form.Close()
    Remove-Item -Recurse -Force $folder
}
