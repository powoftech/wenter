//! What only Windows can do to the window. Test windows have no handle, so
//! nothing happens to them.

use std::mem::size_of;

use gpui_kit::Window;
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use windows::{
    Win32::{
        Foundation::{HWND, LPARAM, WPARAM},
        Graphics::Dwm::{DWMWA_USE_IMMERSIVE_DARK_MODE, DwmSetWindowAttribute},
        UI::WindowsAndMessaging::{PostMessageW, SC_MAXIMIZE, SC_RESTORE, WM_SYSCOMMAND},
    },
    core::BOOL,
};

fn handle(window: &Window) -> Option<HWND> {
    match HasWindowHandle::window_handle(window).ok()?.as_raw() {
        RawWindowHandle::Win32(handle) => Some(HWND(handle.hwnd.get() as _)),
        _ => None,
    }
}

/// Tells Windows whether the window is dark. Mica and the frame follow that.
pub fn set_dark(window: &Window, dark: bool) {
    let Some(handle) = handle(window) else {
        return;
    };
    let dark = BOOL::from(dark);
    // SAFETY: the window is alive while it is borrowed, and the attribute is a
    // BOOL that Windows copies before returning. On failure nothing changes.
    let _ = unsafe {
        DwmSetWindowAttribute(
            handle,
            DWMWA_USE_IMMERSIVE_DARK_MODE,
            (&raw const dark).cast(),
            size_of::<BOOL>() as u32,
        )
    };
}

/// What the button in the middle of the title bar does. GPUI can maximize a
/// window but not undo it.
pub fn toggle_maximized(window: &Window) {
    let Some(handle) = handle(window) else {
        return;
    };
    let command = if window.is_maximized() {
        SC_RESTORE
    } else {
        SC_MAXIMIZE
    };
    // SAFETY: a message without pointers. Posting it doesn't re-enter GPUI.
    let _ = unsafe {
        PostMessageW(
            Some(handle),
            WM_SYSCOMMAND,
            WPARAM(command as usize),
            LPARAM(0),
        )
    };
}
