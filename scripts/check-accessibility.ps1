# Reads the settings window the way Narrator does, through UI Automation, and
# fails if a control has no name or a button can't be pressed. Uses a temporary settings folder.
param(
    [string]$Exe = "$PSScriptRoot\..\target\debug\wenter-settings.exe",
    [ValidateSet('en', 'vi')][string]$Language = 'en',
    [switch]$KeepOpen
)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes

$walker = [Windows.Automation.TreeWalker]::ControlViewWalker
$failures = 0

function Show-Tree($element, [int]$depth) {
    $info = $element.Current
    $kind = $info.ControlType.ProgrammaticName -replace '^ControlType\.', ''
    # GPUI Kit gives the frame of a popover no name.
    $named = $info.Name -or -not $info.IsKeyboardFocusable -or $kind -eq 'Window'
    if ($kind -eq 'Button' -and $info.IsEnabled) {
        $pattern = $null
        $named = $named -and (
            $element.TryGetCurrentPattern([Windows.Automation.InvokePattern]::Pattern, [ref]$pattern) -or
            $element.TryGetCurrentPattern([Windows.Automation.ExpandCollapsePattern]::Pattern, [ref]$pattern) -or
            $element.TryGetCurrentPattern([Windows.Automation.TogglePattern]::Pattern, [ref]$pattern))
    }
    if (-not $named) { $script:failures++ }
    '{0}{1}{2} "{3}"{4}{5}{6}' -f $(if ($named) { '' } else { 'FAIL ' }), ('  ' * $depth), $kind, $info.Name,
        $(if ($info.IsKeyboardFocusable) { ' [tab]' }), $(if (-not $info.IsEnabled) { ' [disabled]' }),
        $(if ($info.HelpText) { " ($($info.HelpText))" })
    for ($child = $walker.GetFirstChild($element); $child; $child = $walker.GetNextSibling($child)) {
        Show-Tree $child ($depth + 1)
    }
}

$folder = Join-Path $env:TEMP "wenter-a11y-$PID"
[void](New-Item -ItemType Directory "$folder\wenter")
# Two actions share their keys, which shows a message.
"[general]`nlanguage = `"$Language`"`n[undo]`nkeys = `"Ctrl+Alt+C`"`n[[apps]]`nname = `"game.exe`"`nsize = `"own`"`npresets = [{ width = 1280, height = 720, unit = `"px`" }]" | Set-Content "$folder\wenter\config.toml" -Encoding ascii
$realAppData = $env:APPDATA
$env:APPDATA = $folder
try { $process = Start-Process $Exe -PassThru } finally { $env:APPDATA = $realAppData }
try {
    foreach ($attempt in 1..100) {
        Start-Sleep -Milliseconds 100
        $process.Refresh()
        if ($process.HasExited) { throw 'It closed at once. Is another copy open?' }
        if ($process.MainWindowHandle -ne 0) { break }
    }
    $window = [Windows.Automation.AutomationElement]::FromHandle($process.MainWindowHandle)
    # The first request turns accessibility on, and the tree follows a frame later.
    [void]$walker.GetFirstChild($window)
    Start-Sleep -Seconds 1
    $type = [Windows.Automation.AutomationElement]::ControlTypeProperty
    $isPage = New-Object Windows.Automation.PropertyCondition $type, ([Windows.Automation.ControlType]::TabItem)
    $isButton = New-Object Windows.Automation.PropertyCondition $type, ([Windows.Automation.ControlType]::Button)
    # Windows deals with the mouse on these, so a screen reader needs something else.
    foreach ($attempt in 1..2) {
        $old = $window.FindAll('Descendants', $isButton)[2].Current.Name
        $window.FindAll('Descendants', $isButton)[2].GetCurrentPattern([Windows.Automation.InvokePattern]::Pattern).Invoke()
        foreach ($wait in 1..30) {
            Start-Sleep -Milliseconds 100
            $new = $window.FindAll('Descendants', $isButton)[2].Current.Name
            if ($new -ne $old) { break }
        }
        if ($new -eq $old) { throw "$old can't be pressed." }
    }
    foreach ($page in 0..4) {
        $item = $window.FindAll('Descendants', $isPage)[$page]
        $item.GetCurrentPattern([Windows.Automation.SelectionItemPattern]::Pattern).Select()
        Start-Sleep -Milliseconds 700
        "--- page $($page + 1)"
        Show-Tree $window 0
        if ($page -eq 0) {
            $isStatus = New-Object Windows.Automation.PropertyCondition $type, ([Windows.Automation.ControlType]::StatusBar)
            # The banner is outside of any setting. It shows when Wenter isn't running.
            $inSettings = $window.FindAll('Descendants', $isStatus) | Where-Object {
                $walker.GetParent($_).Current.ControlType -eq [Windows.Automation.ControlType]::Group
            }
            if (@($inSettings).Count -ne 2) { throw 'Shared keys are not reported for both actions.' }
        }
        if ($page -eq 1) {
            $isText = New-Object Windows.Automation.PropertyCondition $type, ([Windows.Automation.ControlType]::Text)
            if ($window.FindAll('Descendants', $isText) | Where-Object { $_.Current.Name -match '^\d$' }) { throw 'The picture of the sizes is read out.' }
        }
        if ($page -eq 3) {
            '--- settings of an app'
            $buttons = $window.FindAll('Descendants', $isButton)
            $buttons[$buttons.Count - 1].GetCurrentPattern([Windows.Automation.ExpandCollapsePattern]::Pattern).Expand()
            Start-Sleep -Milliseconds 700
            Show-Tree $window 0
            $isEdit = New-Object Windows.Automation.PropertyCondition $type, ([Windows.Automation.ControlType]::Edit)
            if ($window.FindAll('Descendants', $isEdit).Count -ne 2) { throw 'The size of the app did not open.' }
        }
        if ($page -eq 4) {
            '--- restore defaults'
            $buttons = $window.FindAll('Descendants', $isButton)
            $buttons[$buttons.Count - 1].GetCurrentPattern([Windows.Automation.InvokePattern]::Pattern).Invoke()
            Start-Sleep -Milliseconds 700
            Show-Tree $window 0
            $isDialog = New-Object Windows.Automation.PropertyCondition $type, ([Windows.Automation.ControlType]::Window)
            $dialog = $window.FindFirst('Descendants', $isDialog)
            if (-not $dialog) { throw 'The question did not open.' }
            $isText = New-Object Windows.Automation.PropertyCondition $type, ([Windows.Automation.ControlType]::Text)
            if (-not $dialog.FindFirst('Descendants', $isText)) { throw 'The question has no readable warning.' }
        }
    }
} finally {
    if ($KeepOpen) { "Left open: process $($process.Id), settings in $folder" }
    else {
        if (-not $process.HasExited) { $process.Kill(); [void]$process.WaitForExit(5000) }
        Remove-Item $folder -Recurse -Force
    }
}
if ($failures) { throw "$failures controls have no name or can't be pressed." }
'Every control has a name, and every button can be pressed.'
