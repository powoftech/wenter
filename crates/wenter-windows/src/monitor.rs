use std::mem::size_of;

use wenter_core::geometry::Rect;
use windows::{
    Win32::{
        Foundation::{HWND, LPARAM, RECT},
        Graphics::Gdi::{
            EnumDisplayMonitors, GetMonitorInfoW, HDC, HMONITOR, MONITOR_DEFAULTTONEAREST,
            MONITOR_DEFAULTTONULL, MONITORINFO, MonitorFromRect, MonitorFromWindow,
        },
        UI::WindowsAndMessaging::{GetSystemMetrics, SM_CMONITORS},
    },
    core::BOOL,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Monitor {
    pub full: Rect,
    /// Without the taskbar.
    pub work: Rect,
}

impl Monitor {
    pub fn all() -> Vec<Self> {
        let mut handles: Vec<HMONITOR> = Vec::new();
        // SAFETY: the callback only runs during the call and gets a pointer to
        // `handles`, which outlives it.
        let _ = unsafe {
            EnumDisplayMonitors(None, None, Some(collect), LPARAM(&raw mut handles as isize))
        };
        handles.into_iter().filter_map(Self::from_handle).collect()
    }

    /// The main one, where Windows counts from.
    pub fn primary() -> Option<Self> {
        Self::all()
            .into_iter()
            .find(|monitor| (monitor.full.left, monitor.full.top) == (0, 0))
    }

    /// The one that Windows knows by this handle.
    pub fn from_id(id: u64) -> Option<Self> {
        Self::from_handle(HMONITOR(id as _))
    }

    pub fn count() -> usize {
        // SAFETY: no pointers involved.
        unsafe { GetSystemMetrics(SM_CMONITORS) }
            .try_into()
            .unwrap_or(0)
    }

    /// The one that shows most of `rect`. `None` when it is off every screen.
    pub fn showing(rect: Rect) -> Option<Self> {
        let rect = RECT {
            left: rect.left,
            top: rect.top,
            right: rect.right,
            bottom: rect.bottom,
        };
        // SAFETY: `rect` is valid for reads.
        Self::from_handle(unsafe { MonitorFromRect(&rect, MONITOR_DEFAULTTONULL) })
    }

    /// Where Windows counts from when it stores the place of a window.
    pub fn workspace_origin(&self) -> (i32, i32) {
        (
            self.work.left - self.full.left,
            self.work.top - self.full.top,
        )
    }

    pub(crate) fn of_window(window: HWND) -> Option<Self> {
        // SAFETY: a stale handle gives some monitor.
        Self::from_handle(unsafe { MonitorFromWindow(window, MONITOR_DEFAULTTONEAREST) })
    }

    fn from_handle(monitor: HMONITOR) -> Option<Self> {
        let mut info = MONITORINFO {
            cbSize: size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        // SAFETY: `info` is valid for writes and has its size set.
        unsafe { GetMonitorInfoW(monitor, &mut info).ok().ok()? };
        Some(Self {
            full: to_rect(info.rcMonitor),
            work: to_rect(info.rcWork),
        })
    }
}

unsafe extern "system" fn collect(
    monitor: HMONITOR,
    _: HDC,
    _: *mut RECT,
    handles: LPARAM,
) -> BOOL {
    // SAFETY: `Monitor::all` passes a vector that nothing else uses meanwhile.
    unsafe { (*(handles.0 as *mut Vec<HMONITOR>)).push(monitor) };
    true.into()
}

pub(crate) fn to_rect(rect: RECT) -> Rect {
    Rect {
        left: rect.left,
        top: rect.top,
        right: rect.right,
        bottom: rect.bottom,
    }
}
