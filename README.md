# Wenter

![Wenter. Center any window with a triple tap.](assets/social-preview.png)

Centers and resizes the active window on Windows 11.

- Tap **Right Shift** three times, or press **Ctrl+Alt+C**.
- The window goes to 90% of the screen. Trigger again for 75%, then 60%, then back to 90%.
- Settings open the first time you start Wenter. After that it starts in the notification area, unless you turn on **Always open settings at start**.
- Click its icon for settings, or right-click it to pause or exit. Opening Wenter again also shows settings.
- English and Vietnamese. It follows Windows unless you choose a language in settings.
- Light or dark, and any accent color. Both follow Windows unless you choose your own.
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

Settings are in `%APPDATA%\wenter\config.toml`. Changes apply right away,
whether you make them there or in the settings window. **Restore defaults** on the
General page resets everything.

## Privacy

Wenter collects nothing and makes no network requests. It listens to the keyboard for its two triggers
only, and doesn't store or send what you type.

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
| `wenter.exe --exit` | Nothing. Closes both parts, for the installer |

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

`scripts\test-triggers.ps1` sends real key presses to a test window.
`scripts\test-start.ps1` starts, reopens and exits Wenter in every way. It needs Wenter uninstalled.
`scripts\check-accessibility.ps1` reads the settings window as Narrator would and fails on controls without a name and buttons it can't press.
`scripts\measure-settings.ps1` reports the settings window's open time and memory.
`scripts\test-installer.ps1` installs, updates and uninstalls Wenter for real. GitHub runs it for every release.

## Release

1. Raise `version` in `Cargo.toml`, build once so `Cargo.lock` follows, and commit.
2. Push a tag such as `v0.2.0`. GitHub builds and checks the installer, then drafts a release.
3. Publish the draft.
4. Send the update to winget:

```powershell
wingetcreate update Wenter.Wenter --version 0.2.0 --urls https://github.com/powoftech/wenter/releases/download/v0.2.0/wenter-0.2.0-x64-setup.exe --submit
```

`installer\winget` holds the manifest of the first release.

## License

[Apache-2.0](LICENSE). The libraries' licenses are installed next to `wenter.exe`.
