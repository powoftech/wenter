# Wenter

Centers and resizes the active window on Windows 11.

- Tap **Right Shift** three times, or press **Ctrl+Alt+C**.
- The window goes to 90% of the screen. Trigger again for 75%, then 60%, then back to 90%.
- Settings open the first time you start Wenter. After that it starts in the notification area, unless you turn on **Always open settings at start**.
- Click its icon for settings, or right-click it to pause or exit. Opening Wenter again also shows settings.
- English and Vietnamese. It follows Windows unless you choose a language in settings.
- Light or dark, and any accent color. Both follow Windows unless you choose your own.
- Works with the keyboard, Narrator, contrast themes and the text size set in Windows.

## Install

Needs Rust with the MSVC toolchain.

```powershell
cargo build --release --workspace
```

```powershell
.\scripts\install.ps1
```

This asks for administrator rights once. Run it again to update. Wenter then starts elevated when you
sign in, without a prompt, which is what lets it move administrator windows.
`scripts\uninstall.ps1` removes it and keeps your settings.

Settings are in `%APPDATA%\wenter\config.toml`. Changes apply right away,
whether you make them there or in the settings window. **Restore defaults** on the
General page resets everything.

## Code

| Crate | Role |
|---|---|
| `wenter-core` | Rules and texts: settings, placement maths, key taps, size cycle, both languages |
| `wenter` | `wenter.exe`. Picks which part to run |
| `wenter-agent` | The part in the notification area. Plain Win32 |
| `wenter-settings` | The settings window. GPUI Kit |
| `wenter-process` | How the two parts find, start and close each other |
| `wenter-icons` | Draws `assets/*.ico` from `assets/icon/*.svg`. Run it after changing a drawing |

To add a language, copy `crates/wenter-core/src/text/en.rs`. The compiler points
out every text and list that still needs it.

Both parts run from `wenter.exe`, each in its own process: the agent elevated, the settings window not.
They share only the settings file, which the agent watches.

| Command | Runs |
|---|---|
| `wenter.exe` | Settings if the agent is running, otherwise the agent |
| `wenter.exe --agent` | The agent. The scheduled task uses this |
| `wenter.exe --settings` | Settings, without needing the agent |

## Check

```powershell
cargo clippy --workspace --all-targets -- -D warnings
```

```powershell
cargo test --workspace
```

`scripts\test-triggers.ps1` sends real key presses to a test window.
`scripts\test-start.ps1` starts, reopens and exits Wenter in every way. It needs Wenter uninstalled.
`scripts\check-accessibility.ps1` reads the settings window as Narrator would and fails on controls without a name and buttons it can't press.
`scripts\measure-settings.ps1` reports the settings window's open time and memory.
