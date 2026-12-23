# Shared by install.ps1 and uninstall.ps1.
$InstallFolder = Join-Path $env:ProgramFiles 'wenter'
$Agent = Join-Path $InstallFolder 'wenter.exe'
$Shortcut = Join-Path ([Environment]::GetFolderPath('CommonPrograms')) 'Wenter.lnk'
# From when settings were a program of their own.
$OldFiles = (Join-Path $InstallFolder 'wenter-settings.exe'),
    (Join-Path ([Environment]::GetFolderPath('CommonPrograms')) 'Wenter settings.lnk')
$TaskName = 'wenter'

function Test-Elevated {
    $identity = [Security.Principal.WindowsIdentity]::GetCurrent()
    ([Security.Principal.WindowsPrincipal]$identity).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
}

# Runs the calling script again as administrator and returns its exit code.
function Invoke-Elevated([string]$Script, [string]$Arguments = '') {
    $shell = (Get-Process -Id $PID).Path
    $process = Start-Process $shell -Verb RunAs -Wait -PassThru -ArgumentList `
        "-NoProfile -ExecutionPolicy Bypass -File `"$Script`" $Arguments"
    $process.ExitCode
}

# Runs the installed agent with one option and fails if it does.
function Invoke-Agent([string]$Option) {
    $process = Start-Process $Agent $Option -Wait -PassThru
    if ($process.ExitCode -ne 0) { throw "wenter.exe $Option failed with code $($process.ExitCode)." }
}

function Remove-OldFiles {
    $OldFiles | Where-Object { Test-Path $_ } | Remove-Item -Force
}

# Stops only the installed copies, not development builds.
function Stop-Wenter {
    Get-Process wenter, wenter-settings -ErrorAction SilentlyContinue |
        Where-Object { $_.Path -and (Split-Path $_.Path) -eq $InstallFolder } |
        ForEach-Object { $_.Kill(); $_.WaitForExit(5000) | Out-Null }
}
