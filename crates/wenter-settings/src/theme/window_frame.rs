//! Tells Windows whether the window is dark. Mica and the frame follow that.

use std::{ffi::c_void, mem::size_of};

use gpui_kit::Window;
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use windows_sys::Win32::Graphics::Dwm::{DWMWA_USE_IMMERSIVE_DARK_MODE, DwmSetWindowAttribute};

pub fn set_dark(window: &Window, dark: bool) {
    // Test windows have no handle.
    let Ok(handle) = HasWindowHandle::window_handle(window) else {
        return;
    };
    let RawWindowHandle::Win32(handle) = handle.as_raw() else {
        return;
    };
    let dark = i32::from(dark);
    // SAFETY: the window is alive while it is borrowed, and the attribute is a
    // BOOL that Windows copies before returning. On failure nothing changes.
    unsafe {
        DwmSetWindowAttribute(
            handle.hwnd.get() as *mut c_void,
            DWMWA_USE_IMMERSIVE_DARK_MODE as u32,
            (&raw const dark).cast(),
            size_of::<i32>() as u32,
        );
    }
}
