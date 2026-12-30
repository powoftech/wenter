//! Tells Windows whether the window is dark. Mica and the frame follow that.

use std::mem::size_of;

use gpui_kit::Window;
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use windows::{
    Win32::{
        Foundation::HWND,
        Graphics::Dwm::{DWMWA_USE_IMMERSIVE_DARK_MODE, DwmSetWindowAttribute},
    },
    core::BOOL,
};

pub fn set_dark(window: &Window, dark: bool) {
    // Test windows have no handle.
    let Ok(handle) = HasWindowHandle::window_handle(window) else {
        return;
    };
    let RawWindowHandle::Win32(handle) = handle.as_raw() else {
        return;
    };
    let dark = BOOL::from(dark);
    // SAFETY: the window is alive while it is borrowed, and the attribute is a
    // BOOL that Windows copies before returning. On failure nothing changes.
    let _ = unsafe {
        DwmSetWindowAttribute(
            HWND(handle.hwnd.get() as _),
            DWMWA_USE_IMMERSIVE_DARK_MODE,
            (&raw const dark).cast(),
            size_of::<BOOL>() as u32,
        )
    };
}
