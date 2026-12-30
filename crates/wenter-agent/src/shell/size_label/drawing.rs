//! What the size label looks like: a line of text on Windows' flyout color.

use wenter_core::{config::ModeChoice, geometry::Extent};
use windows::{
    Win32::{
        Foundation::{COLORREF, HWND, RECT, SIZE},
        Graphics::Gdi::*,
    },
    core::{Error, Owned, PCWSTR, Result, w},
};

use crate::shell::theme;

/// Semibold, under the name that GDI knows it by.
const FONT: PCWSTR = w!("Segoe UI Variable Display Semib");

pub struct Drawing {
    text: Vec<u16>,
    font: Owned<HFONT>,
    pub colors: Colors,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Colors {
    text: COLORREF,
    background: COLORREF,
    /// Only in contrast themes. Windows' own is right otherwise.
    pub border: Option<COLORREF>,
}

impl Colors {
    pub fn new(mode: ModeChoice) -> Self {
        if theme::is_contrast() {
            // SAFETY: no pointers involved.
            let system = |index| COLORREF(unsafe { GetSysColor(index) });
            return Self {
                text: system(COLOR_WINDOWTEXT),
                background: system(COLOR_WINDOW),
                border: Some(system(COLOR_WINDOWTEXT)),
            };
        }
        let gray = |level: u32| COLORREF(level << 16 | level << 8 | level);
        let (text, background) = if theme::is_app_light(mode) {
            (0x1A, 0xF9)
        } else {
            (0xFF, 0x2C)
        };
        Self {
            text: gray(text),
            background: gray(background),
            border: None,
        }
    }
}

impl Drawing {
    /// The height is that of the characters, in pixels.
    pub fn new(text: &str, height: f32, colors: Colors) -> Result<Self> {
        Ok(Self {
            text: text.encode_utf16().collect(),
            font: font(height)?,
            colors,
        })
    }

    pub fn measure(&self, window: HWND) -> Extent {
        let mut size = SIZE::default();
        // SAFETY: the device context is released, with its old font back in it.
        unsafe {
            let context = GetDC(Some(window));
            let old = SelectObject(context, (*self.font).into());
            let _ = GetTextExtentPoint32W(context, &self.text, &mut size);
            SelectObject(context, old);
            ReleaseDC(Some(window), context);
        }
        Extent {
            width: size.cx,
            height: size.cy,
        }
    }

    pub fn paint(&mut self, context: HDC, mut area: RECT) {
        // SAFETY: everything selected or made for painting is undone or freed.
        unsafe {
            let brush = Owned::new(CreateSolidBrush(self.colors.background));
            FillRect(context, &area, *brush);
            SetBkMode(context, TRANSPARENT);
            SetTextColor(context, self.colors.text);
            let old = SelectObject(context, (*self.font).into());
            let format = DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX;
            DrawTextW(context, &mut self.text, &mut area, format);
            SelectObject(context, old);
        }
    }
}

fn font(height: f32) -> Result<Owned<HFONT>> {
    // SAFETY: the name is static.
    unsafe {
        let font = CreateFontW(
            // Negative means the height of the characters.
            -height.round() as i32,
            0,
            0,
            0,
            FW_SEMIBOLD.0 as i32,
            0,
            0,
            0,
            DEFAULT_CHARSET,
            OUT_DEFAULT_PRECIS,
            CLIP_DEFAULT_PRECIS,
            CLEARTYPE_QUALITY,
            Default::default(),
            FONT,
        );
        if font.is_invalid() {
            return Err(Error::from_thread());
        }
        Ok(Owned::new(font))
    }
}
