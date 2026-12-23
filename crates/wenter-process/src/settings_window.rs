//! Opens, finds and closes the settings window.

use std::{env, io, mem::size_of, path::PathBuf, process::Command};

use wenter_core::names::WINDOW_TITLE;
use windows::{
    Win32::{
        Foundation::{HANDLE, HWND, LPARAM, WPARAM},
        Security::{GetTokenInformation, TOKEN_ELEVATION, TOKEN_QUERY, TokenElevation},
        System::{
            SystemInformation::GetWindowsDirectoryW,
            Threading::{GetCurrentProcess, OpenProcessToken},
        },
        UI::WindowsAndMessaging::{
            FindWindowW, IsIconic, PostMessageW, SW_RESTORE, SetForegroundWindow, ShowWindow,
            WM_CLOSE,
        },
    },
    core::{HSTRING, Owned, PCWSTR, Result, w},
};

/// Runs `wenter.exe` as the settings window.
pub const SETTINGS_ARGUMENT: &str = "--settings";
/// GPUI’s name for its windows. The title alone would match an Explorer window
/// for a folder too. `scripts/test-start.ps1` notices if GPUI changes it.
const CLASS: PCWSTR = w!("Zed::Window");

pub fn find() -> Option<HWND> {
    // SAFETY: both strings outlive the call.
    unsafe { FindWindowW(CLASS, &HSTRING::from(WINDOW_TITLE)).ok() }
}

/// Opens settings from the agent, without elevation.
pub fn open() -> io::Result<()> {
    let wenter = env::current_exe()?;
    if is_elevated().unwrap_or(true) {
        // Explorer passes no options on, but Wenter opens settings anyway when
        // the agent is running.
        Command::new(windows_folder().join("explorer.exe"))
            .arg(wenter)
            .spawn()?;
    } else {
        Command::new(wenter).arg(SETTINGS_ARGUMENT).spawn()?;
    }
    Ok(())
}

/// Brings the window to the front if it is open.
pub fn show() {
    let Some(window) = find() else {
        return;
    };
    // SAFETY: a stale handle makes these fail.
    unsafe {
        if IsIconic(window).as_bool() {
            let _ = ShowWindow(window, SW_RESTORE);
        }
        let _ = SetForegroundWindow(window);
    }
}

/// Asks the window to close, if it is open.
pub fn close() {
    if let Some(window) = find() {
        // SAFETY: a stale handle makes this fail.
        let _ = unsafe { PostMessageW(Some(window), WM_CLOSE, WPARAM(0), LPARAM(0)) };
    }
}

fn is_elevated() -> Result<bool> {
    let mut elevation = TOKEN_ELEVATION::default();
    // SAFETY: the buffer is as large as the size passed along with it.
    unsafe {
        let mut token = HANDLE::default();
        OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token)?;
        let token = Owned::new(token);
        GetTokenInformation(
            *token,
            TokenElevation,
            Some((&raw mut elevation).cast()),
            size_of::<TOKEN_ELEVATION>() as u32,
            &mut 0,
        )?;
    }
    Ok(elevation.TokenIsElevated != 0)
}

fn windows_folder() -> PathBuf {
    let mut buffer = [0; 260];
    // SAFETY: the buffer length is passed along with it.
    let length = unsafe { GetWindowsDirectoryW(Some(&mut buffer)) } as usize;
    String::from_utf16_lossy(&buffer[..length]).into()
}
