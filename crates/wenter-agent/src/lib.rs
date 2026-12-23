//! The part of Wenter in the notification area. It listens for the triggers
//! and centers windows.

mod app;
mod config_watch;
mod event_window;
mod input;
mod shell;
mod window;

use wenter_core::names::AGENT_MUTEX;
use wenter_process::Lock;
use windows::core::Result;

pub use shell::startup_task;

/// Runs until you exit. Does nothing if another agent is running.
pub fn run() -> Result<()> {
    match Lock::acquire(AGENT_MUTEX)? {
        Some(_lock) => app::run(),
        None => Ok(()),
    }
}
