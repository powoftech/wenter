//! Hears from Windows what happens to the windows of other apps.

use wenter_windows::Target;
use windows::{
    Win32::{
        Foundation::{E_FAIL, HWND},
        UI::{
            Accessibility::{HWINEVENTHOOK, SetWinEventHook, UnhookWinEvent},
            WindowsAndMessaging::{
                CHILDID_SELF, EVENT_OBJECT_LOCATIONCHANGE, EVENT_SYSTEM_FOREGROUND, OBJID_WINDOW,
                WINEVENT_OUTOFCONTEXT, WINEVENT_SKIPOWNPROCESS,
            },
        },
    },
    core::Result,
};

use crate::event_window::{self, Event};

/// Raises events while it exists. Nothing is loaded into other apps: Windows
/// sends this thread a message.
pub struct WindowWatch(HWINEVENTHOOK);

impl WindowWatch {
    /// Raises [`Event::Foreground`] when another window comes to the front.
    pub fn foreground() -> Result<Self> {
        Self::new(EVENT_SYSTEM_FOREGROUND, 0)
    }

    /// Raises [`Event::WindowChanged`] when a window of this thread moves or
    /// changes its size. Listening to every thread would also bring each move
    /// of the mouse.
    pub fn changes_on(thread: u32) -> Result<Self> {
        Self::new(EVENT_OBJECT_LOCATIONCHANGE, thread)
    }

    /// Thread 0 stands for all of them.
    fn new(event: u32, thread: u32) -> Result<Self> {
        // SAFETY: the callback is a plain function, called on this thread.
        let hook = unsafe {
            SetWinEventHook(
                event,
                event,
                None,
                Some(on_event),
                0,
                thread,
                WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS,
            )
        };
        if hook.is_invalid() {
            return Err(E_FAIL.into());
        }
        Ok(Self(hook))
    }
}

impl Drop for WindowWatch {
    fn drop(&mut self) {
        // SAFETY: set by `new` on this thread and removed once.
        let _ = unsafe { UnhookWinEvent(self.0) };
    }
}

unsafe extern "system" fn on_event(
    _: HWINEVENTHOOK,
    event: u32,
    window: HWND,
    object: i32,
    child: i32,
    _: u32,
    _: u32,
) {
    // Carets, scroll bars and the mouse pointer move too.
    if object != OBJID_WINDOW.0 || child != CHILDID_SELF as i32 {
        return;
    }
    let Some(target) = Target::root_of(window) else {
        return;
    };
    match event {
        EVENT_SYSTEM_FOREGROUND => event_window::push(Event::Foreground(target)),
        // Controls inside a window move along with it.
        EVENT_OBJECT_LOCATIONCHANGE if target.handle() == window => {
            event_window::push(Event::WindowChanged(target));
        }
        _ => {}
    }
}
