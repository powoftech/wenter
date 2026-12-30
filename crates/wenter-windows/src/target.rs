//! A window, and what Windows knows about it.

use std::mem::size_of;

use wenter_core::{geometry::Rect, history::Placement};
use windows::{
    Win32::{
        Foundation::{ERROR_ACCESS_DENIED, GetLastError, HWND, LPARAM, RECT, WPARAM},
        Graphics::Dwm::{
            DWMWA_CLOAKED, DWMWA_EXTENDED_FRAME_BOUNDS, DWMWINDOWATTRIBUTE, DwmGetWindowAttribute,
        },
        UI::WindowsAndMessaging::*,
    },
    core::BOOL,
};

use crate::monitor::{Monitor, to_rect};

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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Target(HWND);

impl Target {
    /// The window in front, if it is one that can be moved.
    pub fn foreground() -> Option<Self> {
        // SAFETY: no arguments.
        let target = Self::root_of(unsafe { GetForegroundWindow() })?;
        (target.is_ready() && target.is_centerable()).then_some(target)
    }

    /// The top-level window that this one is part of.
    pub fn root_of(window: HWND) -> Option<Self> {
        // SAFETY: a stale handle gives none.
        let root = unsafe { GetAncestor(window, GA_ROOT) };
        (!root.is_invalid()).then_some(Self(root))
    }

    /// Every top-level window, from front to back.
    pub fn all() -> Vec<Self> {
        let mut windows: Vec<Self> = Vec::new();
        // SAFETY: the callback only runs during the call and gets a pointer to
        // `windows`, which outlives it.
        let _ = unsafe { EnumWindows(Some(collect), LPARAM(&raw mut windows as isize)) };
        windows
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

    pub fn is_maximized(self) -> bool {
        // SAFETY: a stale handle returns false.
        unsafe { IsZoomed(self.0).as_bool() }
    }

    pub fn is_minimized(self) -> bool {
        // SAFETY: a stale handle returns false.
        unsafe { IsIconic(self.0).as_bool() }
    }

    /// The thread that made the window. Zero once it is closed.
    pub fn thread(self) -> u32 {
        // SAFETY: a stale handle gives zero.
        unsafe { GetWindowThreadProcessId(self.0, None) }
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
        Monitor::of_window(self.0)
    }

    /// Where the window is, or returns to if it is maximized.
    pub fn placement(self) -> Option<Placement> {
        let maximized = self.is_maximized();
        let rect = if maximized {
            self.normal_rect()?
        } else {
            self.outer_rect()?
        };
        Some(Placement { rect, maximized })
    }

    fn normal_rect(self) -> Option<Rect> {
        let mut placement = WINDOWPLACEMENT {
            length: size_of::<WINDOWPLACEMENT>() as u32,
            ..Default::default()
        };
        // SAFETY: `placement` is valid for writes and has its size set.
        unsafe { GetWindowPlacement(self.0, &mut placement).ok()? };
        let (x, y) = self.monitor()?.workspace_origin();
        Some(to_rect(placement.rcNormalPosition).offset(x, y))
    }

    pub fn exists(self) -> bool {
        // SAFETY: made for handles that may be stale.
        unsafe { IsWindow(Some(self.0)).as_bool() }
    }

    /// Whether the window reacts soon. Moving one that doesn't would make the
    /// caller wait for it.
    pub fn responds(self) -> bool {
        const PATIENCE_MS: u32 = 200;
        // SAFETY: an empty message without pointers.
        unsafe {
            let answered = SendMessageTimeoutW(
                self.0,
                WM_NULL,
                WPARAM(0),
                LPARAM(0),
                SMTO_ABORTIFHUNG,
                PATIENCE_MS,
                None,
            );
            // A refusal is no silence. Moving the window reports it properly.
            answered.0 != 0 || GetLastError() == ERROR_ACCESS_DENIED
        }
    }

    /// Placed at an edge or in a layout by Windows.
    pub fn is_snapped(self) -> bool {
        // SAFETY: a stale handle returns false.
        unsafe { IsWindowArranged(self.0).as_bool() }
    }

    /// Being moved or resized with the mouse or keyboard.
    pub fn is_being_moved(self) -> bool {
        let mut info = GUITHREADINFO {
            cbSize: size_of::<GUITHREADINFO>() as u32,
            ..Default::default()
        };
        let thread = self.thread();
        // SAFETY: `info` is valid for writes and has its size set.
        unsafe {
            thread != 0
                && GetGUIThreadInfo(thread, &mut info).is_ok()
                && info.flags.contains(GUI_INMOVESIZE)
        }
    }

    /// A window with a title bar or a resizable frame, unlike menus, tooltips
    /// and splash screens.
    pub fn has_frame(self) -> bool {
        let style = self.style();
        style.contains(WS_CAPTION) || style.contains(WS_THICKFRAME)
    }

    /// Belongs to another window, or looks like it.
    pub fn is_dialog(self) -> bool {
        const DIALOG_CLASS: &str = "#32770";
        // SAFETY: a stale handle has no owner.
        let owned = unsafe { GetWindow(self.0, GW_OWNER) }.is_ok();
        owned || self.class() == DIALOG_CLASS
    }

    /// One that shows up in the taskbar.
    pub fn is_app_window(self) -> bool {
        self.is_visible()
            && !self.is_cloaked()
            && !self.is_shell()
            && self.has_frame()
            && !self.is_dialog()
            && !self.is_tool()
    }

    /// Floating palettes and the like.
    pub fn is_tool(self) -> bool {
        // SAFETY: a stale handle returns zero.
        let style = WINDOW_EX_STYLE(unsafe { GetWindowLongPtrW(self.0, GWL_EXSTYLE) } as u32);
        style.contains(WS_EX_TOOLWINDOW) && !style.contains(WS_EX_APPWINDOW)
    }

    /// Not hidden by its app. It may still be minimized or on another desktop.
    pub fn is_visible(self) -> bool {
        // SAFETY: a stale handle returns false.
        unsafe { IsWindowVisible(self.0).as_bool() }
    }

    /// On screen and working, so it can be moved.
    pub fn is_ready(self) -> bool {
        // SAFETY: a stale handle returns false.
        let hung = unsafe { IsHungAppWindow(self.0).as_bool() };
        !hung && !self.is_minimized() && self.is_visible() && !self.is_cloaked()
    }

    /// An ordinary window that isn't covering the whole screen.
    pub fn is_centerable(self) -> bool {
        !self.is_shell() && !self.is_bare_popup() && !self.is_fullscreen()
    }

    /// Drawn nowhere, such as on another virtual desktop or while starting.
    fn is_cloaked(self) -> bool {
        self.dwm_attribute::<u32>(DWMWA_CLOAKED.0) != Some(0)
    }

    fn is_shell(self) -> bool {
        SHELL_CLASSES.contains(&self.class().as_str())
    }

    fn class(self) -> String {
        let mut name = [0; 64];
        // SAFETY: the buffer length is passed along with it.
        let length = unsafe { GetClassNameW(self.0, &mut name) } as usize;
        String::from_utf16_lossy(&name[..length])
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
            (Some(window), Some(monitor)) => window.contains(monitor.full),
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
                DWMWINDOWATTRIBUTE(attribute),
                (&raw mut value).cast(),
                size_of::<T>() as u32,
            )
            .ok()?;
        }
        Some(value)
    }
}

unsafe extern "system" fn collect(window: HWND, windows: LPARAM) -> BOOL {
    // SAFETY: `Target::all` passes a vector that nothing else uses meanwhile.
    unsafe { (*(windows.0 as *mut Vec<Target>)).push(Target(window)) };
    true.into()
}
