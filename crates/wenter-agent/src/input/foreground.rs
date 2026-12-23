//! Hears from Windows when another window comes to the front.

use wenter_windows::Target;
use windows::{
    Win32::{
        Foundation::{E_FAIL, HWND},
        UI::{
            Accessibility::{HWINEVENTHOOK, SetWinEventHook, UnhookWinEvent},
            WindowsAndMessaging::{
                EVENT_SYSTEM_FOREGROUND, OBJID_WINDOW, WINEVENT_OUTOFCONTEXT,
                WINEVENT_SKIPOWNPROCESS,
            },
        },
    },
    core::Result,
};

use crate::event_window::{self, Event};

/// Raises [`Event::Foreground`] while it exists. Nothing is loaded into other
/// apps: Windows sends this thread a message.
pub struct ForegroundWatch(HWINEVENTHOOK);

impl ForegroundWatch {
    pub fn new() -> Result<Self> {
        // SAFETY: the callback is a plain function, called on this thread.
        let hook = unsafe {
            SetWinEventHook(
                EVENT_SYSTEM_FOREGROUND,
                EVENT_SYSTEM_FOREGROUND,
                None,
                Some(on_foreground),
                0,
                0,
                WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS,
            )
        };
        if hook.is_invalid() {
            return Err(E_FAIL.into());
        }
        Ok(Self(hook))
    }
}

impl Drop for ForegroundWatch {
    fn drop(&mut self) {
        // SAFETY: set by `new` on this thread and removed once.
        let _ = unsafe { UnhookWinEvent(self.0) };
    }
}

unsafe extern "system" fn on_foreground(
    _: HWINEVENTHOOK,
    _: u32,
    window: HWND,
    object: i32,
    _: i32,
    _: u32,
    _: u32,
) {
    if object == OBJID_WINDOW.0
        && let Some(target) = Target::root_of(window)
    {
        event_window::push(Event::Foreground(target));
    }
}
