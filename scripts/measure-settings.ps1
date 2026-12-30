# Opens the release settings window a few times and reports open time, memory and
# the CPU time it takes while nothing happens.
# Uses a temporary settings folder.
param([int]$Runs = 3, [string]$Exe = "$PSScriptRoot\..\target\release\wenter.exe")
$ErrorActionPreference = 'Stop'
"{0:N1} MB exe" -f ((Get-Item $Exe).Length / 1MB)
$folder = Join-Path $env:TEMP "wenter-measure-$PID"
[void](New-Item -ItemType Directory $folder)
$realAppData = $env:APPDATA
$env:APPDATA = $folder
try {
    foreach ($run in 1..$Runs) {
        $clock = [Diagnostics.Stopwatch]::StartNew()
        $process = Start-Process $Exe --settings -PassThru
        try {
            while (-not $process.HasExited -and $process.MainWindowHandle -eq 0) {
                if ($clock.Elapsed.TotalSeconds -gt 15) { throw 'No window after 15 s' }
                Start-Sleep -Milliseconds 5
                $process.Refresh()
            }
            if ($process.HasExited) { throw "Exited early with code $($process.ExitCode)" }
            $shown = $clock.ElapsedMilliseconds
            Start-Sleep -Seconds 4
            $process.Refresh()
            $before = $process.TotalProcessorTime
            Start-Sleep -Seconds 6
            $process.Refresh()
            $idle = ($process.TotalProcessorTime - $before).TotalMilliseconds / 6
            $privateWs = (Get-CimInstance Win32_PerfFormattedData_PerfProc_Process -Filter "IDProcess=$($process.Id)").WorkingSetPrivate
            "run {0}: window {1} ms, private working set {2:N1} MB, working set {3:N1} MB, commit {4:N1} MB, at rest {5:N2} ms CPU per second" -f `
                $run, $shown, ($privateWs / 1MB), ($process.WorkingSet64 / 1MB), ($process.PrivateMemorySize64 / 1MB), $idle
        } finally {
            if (-not $process.HasExited) { $process.Kill(); [void]$process.WaitForExit(5000) }
        }
    }
} finally {
    $env:APPDATA = $realAppData
    Remove-Item -Recurse -Force $folder
}
