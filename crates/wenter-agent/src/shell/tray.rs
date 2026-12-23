use std::mem::size_of;

use wenter_core::text::TrayText;
use windows::{
    Win32::{
        Foundation::HWND,
        System::LibraryLoader::GetModuleHandleW,
        UI::{HiDpi::*, Shell::*, WindowsAndMessaging::*},
    },
    core::{Owned, PCWSTR, Result, w},
};

use super::taskbar_theme;
use crate::event_window::WM_TRAY;

const ICON_ID: u32 = 1;

pub struct Tray {
    window: HWND,
    text: &'static TrayText,
    paused: bool,
    glyph: Glyph,
    icon: Owned<HICON>,
}

/// Which picture to draw, and how large.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Glyph {
    resource: u16,
    size: i32,
}

impl Tray {
    pub fn new(window: HWND, text: &'static TrayText) -> Result<Self> {
        let glyph = Glyph::current(false);
        let tray = Self {
            window,
            text,
            paused: false,
            glyph,
            icon: glyph.load()?,
        };
        tray.show();
        Ok(tray)
    }

    /// Adds the icon. Also needed after Explorer restarts.
    pub fn show(&self) {
        let mut data = self.describe();
        data.Anonymous.uVersion = NOTIFYICON_VERSION_4;
        notify(NIM_ADD, &data);
        notify(NIM_SETVERSION, &data);
    }

    pub fn set_paused(&mut self, paused: bool) {
        self.paused = paused;
        self.refresh();
    }

    pub fn set_text(&mut self, text: &'static TrayText) {
        self.text = text;
        self.refresh();
    }

    /// Matches the icon to the taskbar's color and scale.
    pub fn refresh(&mut self) {
        let glyph = Glyph::current(self.paused);
        // Keep the old picture rather than show none.
        if glyph != self.glyph
            && let Ok(icon) = glyph.load()
        {
            let old = std::mem::replace(&mut self.icon, icon);
            self.glyph = glyph;
            notify(NIM_MODIFY, &self.describe());
            drop(old);
        } else {
            notify(NIM_MODIFY, &self.describe());
        }
    }

    pub fn show_message(&self, title: &str, text: &str) {
        let mut data = self.describe();
        data.uFlags |= NIF_INFO;
        data.dwInfoFlags = NIIF_WARNING;
        copy_text(&mut data.szInfoTitle, title);
        copy_text(&mut data.szInfo, text);
        notify(NIM_MODIFY, &data);
    }

    fn describe(&self) -> NOTIFYICONDATAW {
        let mut data = NOTIFYICONDATAW {
            cbSize: size_of::<NOTIFYICONDATAW>() as u32,
            hWnd: self.window,
            uID: ICON_ID,
            uFlags: NIF_ICON | NIF_MESSAGE | NIF_TIP | NIF_SHOWTIP,
            uCallbackMessage: WM_TRAY,
            hIcon: *self.icon,
            ..Default::default()
        };
        let tip = if self.paused {
            self.text.tip_paused
        } else {
            self.text.tip
        };
        copy_text(&mut data.szTip, tip);
        data
    }
}

/// Explorer may still be starting when you sign in.
pub fn taskbar_exists() -> bool {
    // SAFETY: static string.
    unsafe { FindWindowW(w!("Shell_TrayWnd"), None).is_ok() }
}

impl Drop for Tray {
    fn drop(&mut self) {
        notify(NIM_DELETE, &self.describe());
    }
}

impl Glyph {
    fn current(paused: bool) -> Self {
        // Numbers from app.rc.
        let resource = match (taskbar_theme::is_light(), paused) {
            (false, false) => 2,
            (false, true) => 3,
            (true, false) => 4,
            (true, true) => 5,
        };
        // SAFETY: plain queries. A missing taskbar gives a scale of zero.
        let size = unsafe {
            let taskbar = FindWindowW(w!("Shell_TrayWnd"), None).unwrap_or_default();
            let dpi = match GetDpiForWindow(taskbar) {
                0 => GetDpiForSystem(),
                dpi => dpi,
            };
            GetSystemMetricsForDpi(SM_CXSMICON, dpi)
        };
        Self { resource, size }
    }

    fn load(self) -> Result<Owned<HICON>> {
        // SAFETY: loads this program's own icon resource. It isn't shared, so
        // owning and destroying it is correct.
        unsafe {
            let handle = LoadImageW(
                Some(GetModuleHandleW(None)?.into()),
                PCWSTR(usize::from(self.resource) as *const u16),
                IMAGE_ICON,
                self.size,
                self.size,
                LR_DEFAULTCOLOR,
            )?;
            Ok(Owned::new(HICON(handle.0)))
        }
    }
}

/// Fails while Explorer is starting. The icon is added again once it is ready.
fn notify(action: NOTIFY_ICON_MESSAGE, data: &NOTIFYICONDATAW) {
    // SAFETY: `data` is complete and has its size set.
    let _ = unsafe { Shell_NotifyIconW(action, data) };
}

/// Truncates to fit and always leaves a terminating zero.
fn copy_text(buffer: &mut [u16], text: &str) {
    let room = buffer.len() - 1;
    for (slot, unit) in buffer[..room].iter_mut().zip(text.encode_utf16()) {
        *slot = unit;
    }
}
