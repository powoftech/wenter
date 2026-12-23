//! Closes Wenter from outside, so an installer can replace its file.

use std::{
    io, thread,
    time::{Duration, Instant},
};

use windows::Win32::{
    Foundation::{ERROR_ACCESS_DENIED, HWND, LPARAM, WAIT_TIMEOUT, WPARAM},
    System::Threading::{OpenProcess, PROCESS_SYNCHRONIZE, WaitForSingleObject},
    UI::WindowsAndMessaging::{GetWindowThreadProcessId, PostMessageW, WM_CLOSE},
};
use windows::core::Owned;

use crate::{agent, settings_window};

const TIMEOUT: Duration = Duration::from_secs(10);
const CHECK_EVERY: Duration = Duration::from_millis(50);

/// Asks both parts to close and waits until their processes are gone. Fine if
/// neither runs. Needs elevation when the agent is elevated.
pub fn exit_and_wait() -> io::Result<()> {
    let windows = [agent::find_window(), settings_window::find()];
    let processes: Vec<u32> = windows.into_iter().flatten().map(process_of).collect();
    for window in windows.into_iter().flatten() {
        // A window that closed by itself in the meantime is fine too.
        // SAFETY: a stale handle makes this fail.
        let _ = unsafe { PostMessageW(Some(window), WM_CLOSE, WPARAM(0), LPARAM(0)) };
    }
    let deadline = Instant::now() + TIMEOUT;
    while processes.iter().any(|&process| is_alive(process)) {
        if Instant::now() > deadline {
            return Err(io::Error::new(
                io::ErrorKind::TimedOut,
                "Wenter did not close in time",
            ));
        }
        thread::sleep(CHECK_EVERY);
    }
    Ok(())
}

fn process_of(window: HWND) -> u32 {
    let mut process = 0;
    // SAFETY: a stale handle leaves the 0, which is never a process of ours.
    unsafe { GetWindowThreadProcessId(window, Some(&mut process)) };
    process
}

fn is_alive(process: u32) -> bool {
    // SAFETY: the new handle is owned here only.
    unsafe {
        match OpenProcess(PROCESS_SYNCHRONIZE, false, process) {
            Ok(handle) => WaitForSingleObject(*Owned::new(handle), 0) == WAIT_TIMEOUT,
            // Being refused, as for another account's process, proves it exists.
            // Process 0 is refused as invalid instead.
            Err(error) => error.code() == ERROR_ACCESS_DENIED.to_hresult(),
        }
    }
}
