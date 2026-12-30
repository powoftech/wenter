# Builds Wenter and its installer into target\installer. Needs Inno Setup 6 and
# cargo-about.
$ErrorActionPreference = 'Stop'
Set-Location "$PSScriptRoot\.."

function Invoke-Checked([string]$Program, [string[]]$Arguments) {
    & $Program @Arguments
    if ($LASTEXITCODE) { throw "$Program failed with code $LASTEXITCODE." }
}

$compiler = "$env:LOCALAPPDATA\Programs\Inno Setup 6\ISCC.exe", "${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe" |
    Where-Object { Test-Path $_ } | Select-Object -First 1
if (-not $compiler) { throw 'Inno Setup 6 is missing. Install it: winget install JRSoftware.InnoSetup' }

Invoke-Checked cargo @('build', '--release', '--locked')

$metadata = cargo metadata --format-version 1 --locked | ConvertFrom-Json
if ($LASTEXITCODE) { throw 'cargo metadata failed.' }
$version = ($metadata.packages | Where-Object name -eq 'wenter').version

$files = (Resolve-Path 'target\release').Path
$output = Join-Path (Resolve-Path 'target').Path 'installer'
$licenses = "$files\THIRD-PARTY-LICENSES.txt"
# Settings use every library that the agent uses, and more.
Invoke-Checked cargo @('about', 'generate', '--frozen', '--fail', '--manifest-path', 'crates\wenter-settings\Cargo.toml',
    '--output-file', $licenses, 'installer\third-party-licenses.hbs')
# Icons have licenses of their own. Lucide's come with a library.
Add-Content $licenses "`n$('=' * 80)`nFluent UI System Icons`n" -Encoding UTF8
Get-Content 'crates\wenter-settings\assets\icons\LICENSE' -Encoding UTF8 | Add-Content $licenses -Encoding UTF8
$icons = Split-Path ($metadata.packages | Where-Object name -eq 'gpui-kit-assets').manifest_path
Add-Content $licenses "`n$('=' * 80)`nLucide icons`n" -Encoding UTF8
Get-Content "$icons\LICENSE-LUCIDE" -Encoding UTF8 | Add-Content $licenses -Encoding UTF8

Invoke-Checked $compiler @('/Qp', "/DVersion=$version", "/DFiles=$files", "/DOutput=$output", 'installer\wenter.iss')
$installer = "$output\wenter-$version-x64-setup.exe"
$hash = (Get-FileHash $installer -Algorithm SHA256).Hash
Set-Content "$installer.sha256" "$hash  $(Split-Path $installer -Leaf)" -Encoding ASCII
$installer
"SHA-256 $hash"
