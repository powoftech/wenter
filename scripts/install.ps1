# Installs or updates Wenter in Program Files and starts it. Asks for
# administrator rights once. Build first: cargo build --release --workspace
param([string]$Source = "$PSScriptRoot\..\target\release")
$ErrorActionPreference = 'Stop'
. "$PSScriptRoot\common.ps1"

if (-not (Test-Elevated)) {
    $Source = (Resolve-Path $Source).Path
    if (-not (Test-Path "$Source\wenter.exe")) { throw "wenter.exe is missing from $Source. Build it first." }
    # Both apps would react to the same key taps.
    if (Get-Process WindowCenteringHelper -ErrorAction SilentlyContinue) {
        throw 'Window Centering Helper is running. Close it with "Terminate services and Close" and turn off its startup, then try again.'
    }
    $code = Invoke-Elevated $PSCommandPath "-Source `"$Source`""
    if ($code -ne 0) { throw "Installation failed with code $code." }
    'Wenter is installed and running. Its icon is in the notification area.'
    return
}

try {
    Stop-Wenter
    New-Item -ItemType Directory -Force $InstallFolder | Out-Null
    Remove-OldFiles
    Copy-Item "$Source\wenter.exe" $InstallFolder -Force
    Invoke-Agent '--register-task'
    # Overwriting would keep the capitals of an older name.
    if (Test-Path $Shortcut) { Remove-Item $Shortcut }
    $link = (New-Object -ComObject WScript.Shell).CreateShortcut($Shortcut)
    $link.TargetPath = $Agent
    $link.WorkingDirectory = $InstallFolder
    $link.Save()
    Start-ScheduledTask -TaskName $TaskName
} catch {
    Write-Host $_ -ForegroundColor Red
    Read-Host 'Press Enter to close' | Out-Null
    exit 1
}
