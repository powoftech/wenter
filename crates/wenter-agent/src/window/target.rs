//! Decides which window a trigger applies to, if any.

use std::mem::size_of;

use wenter_core::geometry::Rect;
use wenter_process::settings_window;
use windows::Win32::{
    Foundation::{HWND, RECT},
    Graphics::{
        Dwm::{DWMWA_CLOAKED, DWMWA_EXTENDED_FRAME_BOUNDS, DwmGetWindowAttribute},
        Gdi::{GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromWindow},
    },
    UI::WindowsAndMessaging::*,
};

/// Parts of Windows itself: desktop, taskbars, Start, task switcher, tray.
const SHELL_CLASSES: [&str; 8] = [
    "Progman",
    "WorkerW",
    "Shell_TrayWnd",
    "Shell_SecondaryTrayWnd",
    "NotifyIconOverflowWindow",
    "TopLevelWindowForOverflowXamlIsland",
    "XamlExplorerHostIslandWindow",
    "Windows.UI.Core.CoreWindow",
];

#[derive(Clone, Copy)]
pub struct Target(HWND);

pub struct Monitor {
    pub full: Rect,
    /// Without the taskbar.
    pub work: Rect,
}

impl Target {
    pub fn foreground() -> Option<Self> {
        // SAFETY: handles may be stale, which these calls report as failure.
        let window = unsafe { GetAncestor(GetForegroundWindow(), GA_ROOT) };
        let target = Self(window);
        (!window.is_invalid() && target.is_centerable()).then_some(target)
    }

    #[cfg(test)]
    pub fn from_handle(window: HWND) -> Self {
        Self(window)
    }

    pub fn handle(self) -> HWND {
        self.0
    }

    /// Identifies the window between triggers.
    pub fn id(self) -> isize {
        self.0.0 as isize
    }

    pub fn is_resizable(self) -> bool {
        self.style().contains(WS_THICKFRAME)
    }

    /// Wenter's own settings, whose layout is made for one size.
    pub fn is_settings(self) -> bool {
        settings_window::find() == Some(self.0)
    }

    pub fn is_maximized(self) -> bool {
        // SAFETY: a stale handle returns false.
        unsafe { IsZoomed(self.0).as_bool() }
    }

    /// The rectangle Windows moves, including invisible borders.
    pub fn outer_rect(self) -> Option<Rect> {
        let mut rect = RECT::default();
        // SAFETY: `rect` is valid for writes.
        unsafe { GetWindowRect(self.0, &mut rect).ok()? };
        Some(to_rect(rect))
    }

    /// The rectangle you can see.
    pub fn visible_rect(self) -> Option<Rect> {
        self.dwm_attribute::<RECT>(DWMWA_EXTENDED_FRAME_BOUNDS.0)
            .map(to_rect)
    }

    pub fn monitor(self) -> Option<Monitor> {
        let mut info = MONITORINFO {
            cbSize: size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        // SAFETY: `info` is valid for writes and has its size set.
        unsafe {
            let monitor = MonitorFromWindow(self.0, MONITOR_DEFAULTTONEAREST);
            GetMonitorInfoW(monitor, &mut info).ok().ok()?;
        }
        Some(Monitor {
            full: to_rect(info.rcMonitor),
            work: to_rect(info.rcWork),
        })
    }

    fn is_centerable(self) -> bool {
        // SAFETY: a stale handle makes these return false.
        let usable = unsafe {
            IsWindowVisible(self.0).as_bool()
                && !IsIconic(self.0).as_bool()
                && !IsHungAppWindow(self.0).as_bool()
        };
        usable
            && self.dwm_attribute::<u32>(DWMWA_CLOAKED.0) == Some(0)
            && !self.is_shell()
            && !self.is_bare_popup()
            && !self.is_fullscreen()
    }

    fn is_shell(self) -> bool {
        let mut name = [0; 64];
        // SAFETY: the buffer length is passed along with it.
        let length = unsafe { GetClassNameW(self.0, &mut name) } as usize;
        let name = String::from_utf16_lossy(&name[..length]);
        SHELL_CLASSES.contains(&name.as_str())
    }

    /// Menus, tooltips and splash screens.
    fn is_bare_popup(self) -> bool {
        let style = self.style();
        style.contains(WS_POPUP) && !style.contains(WS_CAPTION) && !style.contains(WS_THICKFRAME)
    }

    /// Games and video cover the monitor and drop their title bar.
    fn is_fullscreen(self) -> bool {
        if self.style().contains(WS_CAPTION) {
            return false;
        }
        match (self.outer_rect(), self.monitor()) {
            (Some(window), Some(monitor)) => {
                let Rect {
                    left,
                    top,
                    right,
                    bottom,
                } = monitor.full;
                window.left <= left
                    && window.top <= top
                    && window.right >= right
                    && window.bottom >= bottom
            }
            _ => false,
        }
    }

    fn style(self) -> WINDOW_STYLE {
        // SAFETY: a stale handle returns zero.
        WINDOW_STYLE(unsafe { GetWindowLongPtrW(self.0, GWL_STYLE) } as u32)
    }

    fn dwm_attribute<T: Default>(self, attribute: i32) -> Option<T> {
        let mut value = T::default();
        // SAFETY: callers pick the plain-data type documented for the attribute.
        unsafe {
            DwmGetWindowAttribute(
                self.0,
                windows::Win32::Graphics::Dwm::DWMWINDOWATTRIBUTE(attribute),
                (&raw mut value).cast(),
                size_of::<T>() as u32,
            )
            .ok()?;
        }
        Some(value)
    }
}

fn to_rect(rect: RECT) -> Rect {
    Rect {
        left: rect.left,
        top: rect.top,
        right: rect.right,
        bottom: rect.bottom,
    }
}
