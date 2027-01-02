# Wenter

![Wenter. Center any window with a triple tap.](assets/social-preview.png)

Centers and resizes the active window on Windows 11.

- Tap **Right Shift** three times, or press **Ctrl+Alt+C**.
- The window goes to 90% of the screen. Trigger again for 75%, then 60%, then back to 90%.
- Choose your own sizes, as a share of the screen or in pixels, such as 1280 × 720. Wenter can show the new
  size on the window for a moment.
- **Ctrl+Alt+Z** puts it back where it was before Wenter moved it.
- **Ctrl+Alt+M** moves it to the next monitor, when there is one.
- Wenter can center new windows as they open, and windows that stop being maximized. Turn each on in settings,
  under **Automatic**, and choose whether they keep their size.
- Give an app its own sizes or let it keep the one it has. Choose whether its new and its restored
  windows are centered and whether it reacts to key taps and shortcuts.
- Settings open the first time you start Wenter. After that it starts in the notification area, unless you turn on **Always open settings at start**.
- Click its icon for settings, or right-click it to pause or exit. Opening Wenter again also shows settings.
- English and Vietnamese. It follows Windows unless you choose a language in settings.
- Light or dark, like Windows or as you choose, with the accent color of Windows.
- Works with the keyboard, Narrator, contrast themes and the text size set in Windows.

## Install

Needs Windows 11 on a 64-bit Intel or AMD processor.

```powershell
winget install Wenter.Wenter
```

Or download the installer from [Releases](https://github.com/powoftech/wenter/releases). It asks for
administrator rights once. Wenter then starts elevated when you sign in, without a prompt, which is
what lets it move administrator windows.

- **Warnings:** Wenter isn't signed yet, so Windows may warn about a downloaded installer, and Smart App
  Control may block it. Compare the file's SHA-256 with the one on the release page.
- **Accounts without administrator rights:** if someone else approves the installation, Wenter runs with
  your normal rights and can't move administrator windows. This hasn't been tested on a real PC yet.
- **Several people on one PC:** Wenter starts at sign-in only for the person who was signed in when it
  was installed. Others can open it from the Start menu.

Uninstall it in Windows Settings, under Installed apps. That keeps your settings.

## Good to know

- **New windows** show up first and then move, so you may see a short jump. Maximized, full-screen and
  snapped windows stay where they are, and so does a tab you pull out of a browser.
- **Restored windows** move a moment after Windows restores them. They stay where they are when you drag them
  off the top of the screen, snap them, or go to full screen. **Ctrl+Alt+Z** puts one back where Windows had it.
- **Next monitor** hasn't been tested on a PC with several monitors yet.
- **Pixel sizes** are real pixels of the monitor, whatever its scale, and include the title bar. Sizes that don't
  fit are cut to the screen. Some apps round or limit their size, so they can end up slightly different.
- **Apps** are told apart by file name only, so two programs called `launcher.exe` share their settings.
- **Shortcuts** belong to Wenter while they are on, also in apps set to ignore them. On some keyboards
  Ctrl+Alt and a letter types a character. You can change or turn off each shortcut.

Settings are in `%APPDATA%\wenter\config.toml`. Changes apply right away,
whether you make them there or in the settings window. **Restore defaults** on the
General page resets everything. Sizes are in percent unless they say `px`:

```toml
[size]
presets = [{ width = 90, height = 90 }, { width = 1280, height = 720, unit = "px" }]

[[apps]]
name = "notepad.exe"
size = "own" # or "shared" or "keep"
presets = [{ width = 60, height = 80 }]
```

Version 0.1.0 can't read sizes in pixels. If you go back to it, remove them first. Accent colors set in
0.1.0 are ignored now.

The settings window remembers its place in `%LOCALAPPDATA%\wenter\window.toml`. It opens there, or in the center
of that monitor when **Center new windows** is on.

## Privacy

Wenter collects nothing and makes no network requests. It listens to the keyboard for its triggers
only, and to mouse buttons while the tap key is held. It doesn't store or send any of it. To apply
your choices for apps, it looks up the file name of the app a window belongs to. The Apps page also
asks Windows for the names and icons of open apps and of those you listed.

## Code

| Crate | Role |
|---|---|
| `wenter-core` | Rules and texts: settings, placement maths, key taps, undo and size steps, both languages |
| `wenter` | `wenter.exe`. Runs the agent, or opens settings when it already runs |
| `wenter-agent` | The part in the notification area. Plain Win32 |
| `wenter-settings` | `wenter-settings.exe`, the settings window. GPUI Kit |
| `wenter-windows` | What both parts ask Windows: windows, monitors, apps with their names and icons, and changes to the settings file |
| `wenter-process` | How the two parts find, start and close each other |
| `wenter-resources` | Icons and version of both programs, for their build scripts |
| `wenter-icons` | Draws `assets/*.ico` from `assets/icon/*.svg`. Run it after changing a drawing |

To add a language, copy `crates/wenter-core/src/text/en.rs`. The compiler points
out every text and list that still needs it.

The two parts are programs of their own, in the same folder: the agent runs elevated, the settings window
doesn't. So the part that always runs loads nothing for drawing a user interface. They share only the
settings file, which the agent watches.

| Command | Runs |
|---|---|
| `wenter.exe` | Settings if the agent is running, otherwise the agent |
| `wenter.exe --agent` | The agent. The scheduled task uses this |
| `wenter.exe --exit` | Nothing. Closes both parts, for the installer |
| `wenter-settings.exe` | Settings, without needing the agent |

## Build

Needs Rust with the MSVC toolchain.

```powershell
cargo build --release
```

The installer also needs Inno Setup 6 (`winget install JRSoftware.InnoSetup`) and cargo-about
(`cargo install cargo-about --locked --features cli`). It ends up in `target\installer`.

```powershell
.\scripts\build-installer.ps1
```

## Check

```powershell
cargo clippy --workspace --all-targets -- -D warnings
```

```powershell
cargo test --workspace
```

`scripts\test-triggers.ps1` sends real key presses and clicks to a test window. It needs Wenter closed.
`scripts\test-start.ps1` starts, reopens and exits Wenter in every way. It needs Wenter uninstalled.
`scripts\check-accessibility.ps1` reads the settings window as Narrator would and fails on controls without a name and buttons it can't press.
`scripts\measure-settings.ps1` reports the settings window's open time and memory.
`scripts\test-installer.ps1` installs, updates and uninstalls Wenter for real. GitHub runs it for every release.

## Release

1. Raise `version` in `Cargo.toml`, build once so `Cargo.lock` follows, and commit.
2. Push a tag such as `v0.3.0`. GitHub builds and checks the installer, then drafts a release.
3. Publish the draft.
4. Send the update to winget:

```powershell
wingetcreate update Wenter.Wenter --version 0.3.0 --urls https://github.com/powoftech/wenter/releases/download/v0.3.0/wenter-0.3.0-x64-setup.exe --release-notes-url https://github.com/powoftech/wenter/releases/tag/v0.3.0 --release-date 2027-01-31 --submit
```

`installer\winget` holds the manifest of the first release.

## License

[Apache-2.0](LICENSE). The libraries' licenses are installed next to `wenter.exe`. The settings window's icons are
Microsoft's [Fluent UI System Icons](https://github.com/microsoft/fluentui-system-icons), under the MIT license.
