//! Finds and starts the agent.

use std::{io, os::windows::process::CommandExt, process::Command};

use wenter_core::names::{AGENT_MUTEX, AGENT_WINDOW_CLASS, TASK_NAME};
use windows::{
    Win32::{
        Foundation::{ERROR_FILE_NOT_FOUND, HWND, WAIT_OBJECT_0},
        System::Threading::{
            CREATE_NO_WINDOW, INFINITE, OpenMutexW, OpenProcess, PROCESS_SYNCHRONIZE,
            SYNCHRONIZATION_SYNCHRONIZE, WaitForSingleObject,
        },
        UI::WindowsAndMessaging::{FindWindowW, GetWindowThreadProcessId},
    },
    core::{Error, HSTRING, Owned, PCWSTR, Result},
};

use crate::program::Program;

/// Runs `wenter.exe` as the agent.
pub const AGENT_ARGUMENT: &str = "--agent";

pub fn is_running() -> bool {
    // SAFETY: the name outlives the call, and the new handle is owned here only.
    unsafe {
        match OpenMutexW(
            SYNCHRONIZATION_SYNCHRONIZE,
            false,
            &HSTRING::from(AGENT_MUTEX),
        ) {
            Ok(handle) => {
                drop(Owned::new(handle));
                true
            }
            // An elevated agent refuses access, which still proves it exists.
            Err(error) => error.code() != ERROR_FILE_NOT_FOUND.to_hresult(),
        }
    }
}

/// Sleeps until the agent exits. Fails when there is none, or Windows doesn't
/// let this process wait for it.
pub fn wait_for_exit() -> Result<()> {
    let window = find_window().ok_or_else(Error::from_thread)?;
    let mut id = 0;
    // SAFETY: a stale window leaves the 0, which can't be opened. The new handle
    // is owned here only.
    unsafe {
        GetWindowThreadProcessId(window, Some(&mut id));
        let process = Owned::new(OpenProcess(PROCESS_SYNCHRONIZE, false, id)?);
        match WaitForSingleObject(*process, INFINITE) {
            WAIT_OBJECT_0 => Ok(()),
            _ => Err(Error::from_thread()),
        }
    }
}

/// The agent's hidden window.
pub fn find_window() -> Option<HWND> {
    // SAFETY: the class name outlives the call.
    unsafe { FindWindowW(&HSTRING::from(AGENT_WINDOW_CLASS), PCWSTR::null()).ok() }
}

/// Starts the agent through its scheduled task, so it is elevated without a
/// prompt. Returns `false` when there is no task, as in development.
pub fn start_task() -> io::Result<bool> {
    let output = Command::new("schtasks.exe")
        .args(["/run", "/tn", TASK_NAME])
        .creation_flags(CREATE_NO_WINDOW.0)
        .output()?;
    Ok(output.status.success())
}

/// Starts the agent in a process of its own, elevated if possible.
pub fn start() -> io::Result<()> {
    if !start_task()? {
        Command::new(Program::Agent.path()?)
            .arg(AGENT_ARGUMENT)
            .spawn()?;
    }
    Ok(())
}
