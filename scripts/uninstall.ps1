# Removes Wenter. Your settings in %APPDATA%\wenter are kept.
$ErrorActionPreference = 'Stop'
. "$PSScriptRoot\common.ps1"

if (-not (Test-Elevated)) {
    $code = Invoke-Elevated $PSCommandPath
    if ($code -ne 0) { throw "Uninstalling failed with code $code." }
    # So that settings open the first time after installing again.
    $marker = "$env:APPDATA\wenter\opened"
    if (Test-Path $marker) { Remove-Item $marker }
    "Wenter is removed. Your settings are still in $env:APPDATA\wenter."
    return
}

try {
    Stop-Wenter
    if (Test-Path $Agent) { Invoke-Agent '--unregister-task' }
    # Only what install.ps1 put there.
    Remove-OldFiles
    if (Test-Path $Agent) { Remove-Item $Agent -Force }
    if ((Test-Path $InstallFolder) -and -not (Get-ChildItem $InstallFolder)) { Remove-Item $InstallFolder }
    if (Test-Path $Shortcut) { Remove-Item $Shortcut }
} catch {
    Write-Host $_ -ForegroundColor Red
    Read-Host 'Press Enter to close' | Out-Null
    exit 1
}
