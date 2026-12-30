# End-to-end check of installing, updating and uninstalling. It really installs
# Wenter, so run it as administrator on a PC without Wenter, such as GitHub's.
param([Parameter(Mandatory)][string]$Installer)
$ErrorActionPreference = 'Stop'
$Installer = (Resolve-Path $Installer).Path
$program = "$env:ProgramFiles\wenter\wenter.exe"
$settingsProgram = "$env:ProgramFiles\wenter\wenter-settings.exe"
$shortcut = Join-Path ([Environment]::GetFolderPath('CommonPrograms')) 'Wenter.lnk'
$entry = 'HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\Wenter_is1'
$settings = "$env:APPDATA\wenter"
if ((Test-Path $program) -or (Get-ScheduledTask wenter -ErrorAction SilentlyContinue)) { throw 'Uninstall Wenter first.' }
if (Test-Path $settings) { throw "$settings exists. This check would change your settings." }

$script:failed = 0
function Assert-Soon([string]$Name, [scriptblock]$Condition) {
    foreach ($attempt in 1..100) {
        if (& $Condition) { return "ok    $Name" }
        Start-Sleep -Milliseconds 100
    }
    $script:failed++
    "FAIL  $Name"
}
function Get-Running { @(Get-Process wenter, wenter-settings -ErrorAction SilentlyContinue | Where-Object Path -in $program, $settingsProgram) }
function Get-Task { Get-ScheduledTask wenter -ErrorAction SilentlyContinue }
function Invoke-Setup([string]$File, [string]$Log) {
    $process = Start-Process $File "/VERYSILENT /SUPPRESSMSGBOXES /NORESTART /LOG=`"$env:TEMP\wenter-$Log.log`"" -Wait -PassThru
    if ($process.ExitCode) {
        Get-Content "$env:TEMP\wenter-$Log.log" | Select-Object -Last 40 | Out-Host
        throw "$Log failed with code $($process.ExitCode)."
    }
}

Invoke-Setup $Installer 'install'
Assert-Soon 'both programs and their licenses are installed' { (Test-Path $program) -and (Test-Path $settingsProgram) -and (Test-Path "$env:ProgramFiles\wenter\THIRD-PARTY-LICENSES.txt") }
Assert-Soon 'the shortcut is in the Start menu' { Test-Path $shortcut }
Assert-Soon 'Installed apps shows the right version' { (Get-ItemProperty $entry).DisplayVersion -eq (Get-Item $program).VersionInfo.ProductVersion }
Assert-Soon 'the task runs it as administrator' { (Get-Task).Principal.RunLevel -eq 'Highest' -and (Get-Task).Actions[0].Execute -eq $program }
Assert-Soon 'a silent install does not open Wenter' { (Get-Running).Count -eq 0 }

Start-Process $program
Assert-Soon 'the first start opens the tray icon and settings' { (Get-Running).Count -eq 2 }
Set-Content "$settings\config.toml" "[general]`nstart_at_login = false" -Encoding ASCII
Assert-Soon 'the task follows the setting' { -not (Get-Task).Triggers[0].Enabled }
$before = (Get-Running).Id

Invoke-Setup $Installer 'update'
Assert-Soon 'an update restarts Wenter' { $now = (Get-Running).Id; $now -and -not ($now | Where-Object { $_ -in $before }) }
Assert-Soon 'and keeps the task as it was' { (Get-Task) -and -not (Get-Task).Triggers[0].Enabled }

Invoke-Setup "$env:ProgramFiles\wenter\unins000.exe" 'uninstall'
Assert-Soon 'uninstalling closes Wenter' { (Get-Running).Count -eq 0 }
Assert-Soon 'and removes everything' { -not ((Test-Path "$env:ProgramFiles\wenter") -or (Test-Path $shortcut) -or (Test-Path $entry) -or (Get-Task)) }
Assert-Soon 'except the settings' { (Test-Path "$settings\config.toml") -and -not (Test-Path "$settings\opened") }
Remove-Item -Recurse -Force $settings
if ($script:failed) { throw "$script:failed checks failed." }
