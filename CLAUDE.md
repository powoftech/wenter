# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

Wenter centers and resizes the active window on Windows 11. It is a Windows-only Rust workspace (MSVC toolchain). `README.md` describes the user-facing behavior, command-line options, crates and release steps.

## Commands

`default-members` is only the two programs, so pass `--workspace` or `-p`, or most crates are skipped.

```powershell
# What CI runs
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked

# One crate, one integration test file, one test
cargo test -p wenter-settings
cargo test -p wenter-core --test placement
cargo test -p wenter-settings recording_a_shortcut_saves_it

# Run the settings window alone, or the agent
cargo run -p wenter-settings
cargo run -p wenter -- --agent

cargo build --profile fast        # optimized local build, much quicker than --release (fat LTO)
cargo run -p wenter-icons         # redraw assets/*.ico after changing assets/icon/*.svg
.\scripts\build-installer.ps1     # needs Inno Setup 6 and cargo-about
```

The first three scripts below use the programs in `target\debug` unless given `-Exe`, so build first. All but `test-installer.ps1` point `APPDATA` at a temporary folder; do the same to run Wenter without touching the real settings.

- `scripts\test-triggers.ps1` sends real key presses. Wenter must not be running.
- `scripts\test-start.ps1` tests starting, reopening and exiting. Wenter must be uninstalled.
- `scripts\check-accessibility.ps1 [-Language vi]` fails on unnamed controls and buttons that can't be pressed. Run it after changing the settings UI.
- `scripts\measure-settings.ps1` reports open time and memory of the release build.
- `scripts\test-installer.ps1` really installs and uninstalls Wenter on this PC, so don't run it unasked. The release workflow runs it.

## Architecture

**Two programs.** `crates/wenter` builds `wenter.exe` and picks a `Role` from the first argument. The *agent* (`wenter-agent`, plain Win32, tray icon) normally runs elevated through a scheduled task so it can move administrator windows. The *settings window* (`wenter-settings.exe`, GPUI Kit) runs unelevated. Keep them apart: the agent always runs, so it must not load a UI toolkit. They are installed in the same folder and find each other there (`wenter-process/src/program.rs`). An elevated agent opens settings through `explorer.exe` to drop its rights. `wenter.exe` with no option opens settings when an agent is already running. `wenter.exe` has a manifest of its own (`crates/wenter/app.manifest`); GPUI embeds the one of the settings window.

**The settings file is the only shared state.** Settings writes `%APPDATA%\wenter\config.toml` atomically; both processes watch the folder (`FolderWatch`) and reload. There is no other IPC beyond finding windows and mutexes by name and posting `WM_CLOSE` (`wenter-process`, names in `wenter-core/src/names.rs`).
- The file is user-writable but read by an elevated process, so `Config::normalized()` must bring every new field into range. `AppLocation` accepts only local paths for the same reason.
- Every field needs a serde default, so older files still load. A file that fails to parse never replaces the settings in use.

**Layers.** `wenter-core` holds the rules and makes no window or input API calls, so logic belongs there where it can be tested without a desktop. `wenter-windows` is what both processes ask Windows (`Target` is a window, `Monitor`). The agent and settings crates don't depend on each other.

**Agent.** `event_window.rs` turns Windows messages into `Event`s in a queue, and `App` in `app.rs` handles them from the main loop. Never handle them inside the window procedure: an open tray menu runs its own message loop and would re-enter the app. `App::reload_config` compares old and new config and reapplies only what changed, so a new setting that needs applying must be added there. `window/auto_center` finds the windows to center unasked (new and restored ones); it follows moves only on the front window's thread, because a system-wide hook would wake the agent for every mouse move. After a trigger, call `AutoCenter::leave_alone` so that Wenter's own changes aren't taken for a restore. The agent listens only for triggers in use. Key taps come from Raw Input, not a hook. To keep its memory small, Task Scheduler work runs in a short-lived `--sync-startup` process.

**Placement** (`wenter-agent/src/window`). Centers the visible edges, not the outer rectangle with its invisible borders. Apps can refuse or round a size, so code reads back the actual result and centers that. `History` in core drives both undo and stepping through sizes, and treats a window as untouched only while it is still where Wenter put it.

**Settings window.** `Store` is a global GPUI entity. Read with `Store::config(cx)`, and change through `Store::edit(cx, |config| ...)`, which normalizes, saves and refreshes the theme. `store/saver.rs` writes in the background and merges edits made in a row, so anything that needs the file to be current must call `Store::save_now` first; closing the window does. The store emits `Replaced` when settings change from outside or defaults are restored; components that hold typed text must be rebuilt then (see `TriggersPage`). Each page is an entity that observes the store itself, so an edit doesn't rebuild the window. Nothing polls while the agent runs: Windows' colors, text size and animations arrive as events (`theme/watch.rs`), and `agent_status.rs` waits on the agent's process.

**Look.** The settings window looks like Windows 11's own, and [Extro](https://github.com/powoftech/extro), by the same author, is the least it has to match. `theme/palette.rs` holds the Fluent colors, `theme/type_scale.rs` the text styles. Build pages from `Page`, `Section`, `Card`, `Expander` and `SettingRow`. Lengths go through `scaled(..)` or GPUI's rem helpers, because Windows' text size (up to 225%) must scale them; only window chrome and drawings use `px`. A contrast theme replaces every color, so take colors from the theme or `theme::palette(cx)`. Icons are Microsoft's Fluent icons (`components/icons.rs`), which also replace those that GPUI Kit's controls draw. The accent pill beside the open page is Windows' own and a deliberate exception to the GPUI design guide.

## Texts

All user-visible text lives in `wenter-core/src/text`: add a field to the structs in `mod.rs`, then fill it in both `en.rs` and `vi.rs` (a missing one doesn't compile). `wenter-settings/locales/ui.yml` only translates GPUI Kit's own built-in strings.

## Tests

- Settings UI tests (`wenter-settings/src/root/tests.rs`) drive a headless window through `Harness` and check the saved config. File watching and agent detection are off under `cfg!(test)`.
- Agent placement tests (`wenter-agent/src/window/tests.rs`) move real windows on the desktop, so they need an interactive Windows session.

## Conventions

- Before changing `wenter-settings`, use the `gpui-kit` skill, and `gpui-kit-design-guides` for anything visual. `gpui-kit` is pinned to an exact version. The skills are vendored copies tracked by `skills-lock.json`, identical in `.claude/skills` and `.agents/skills`; don't edit them by hand.
- Every `unsafe` block has a `// SAFETY:` comment.
- Commits follow Conventional Commits, usually with a scope: `feat(agent): ...`.
- `windows` crate features are listed per crate; a new API may need its feature added in that crate's `Cargo.toml`.
