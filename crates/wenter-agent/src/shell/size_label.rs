//! A few characters on top of a window, telling the size it just got. The
//! label exists only while you can see it.

use std::cell::RefCell;

use wenter_core::{
    config::ModeChoice,
    geometry::{Extent, Rect},
};
use wenter_windows::{Target, text_scale};
use windows::{
    Win32::{
        Foundation::{COLORREF, HWND, LPARAM, LRESULT, RECT, SIZE, WPARAM},
        Graphics::{Dwm::*, Gdi::*},
        System::LibraryLoader::GetModuleHandleW,
        UI::{
            HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI},
            WindowsAndMessaging::*,
        },
    },
    core::{Error, HSTRING, Owned, PCWSTR, Result, w},
};

use super::theme;

const CLASS: PCWSTR = w!("wenter-size-label");
const SHOWN_MS: u32 = 1000;
const TIMER: usize = 1;
/// Lengths at normal scale.
const FONT_HEIGHT: f32 = 28.;
const PADDING: Extent = Extent {
    width: 20,
    height: 10,
};
const NORMAL_DPI: f32 = 96.;

/// The label on screen.
struct Label {
    window: HWND,
    text: Vec<u16>,
    font: Owned<HFONT>,
    colors: Colors,
}

struct Colors {
    text: COLORREF,
    background: COLORREF,
}

impl Colors {
    fn new(mode: ModeChoice) -> Self {
        if theme::is_contrast() {
            // SAFETY: no pointers involved.
            let system = |index| COLORREF(unsafe { GetSysColor(index) });
            return Self {
                text: system(COLOR_WINDOWTEXT),
                background: system(COLOR_WINDOW),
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
        }
    }
}

thread_local! {
    static LABEL: RefCell<Option<Label>> = const { RefCell::new(None) };
}

/// Shows `text` in the middle of a window, instead of what was there before.
pub fn show(text: &str, target: Target, mode: ModeChoice) -> Result<()> {
    let over = target
        .visible_rect()
        .or_else(|| target.outer_rect())
        .ok_or_else(Error::from_thread)?;
    let scale = scale_for(target.handle());
    let window = match LABEL.with_borrow(|label| label.as_ref().map(|label| label.window)) {
        Some(window) => window,
        None => create()?,
    };
    let label = Label {
        window,
        text: text.encode_utf16().collect(),
        font: font(FONT_HEIGHT * scale * text_scale())?,
        colors: Colors::new(mode),
    };
    let place = place_for(label.measure(), scale, over);
    LABEL.set(Some(label));
    let Extent { width, height } = place.extent();
    // SAFETY: the window belongs to this thread.
    unsafe {
        SetWindowPos(
            window,
            Some(HWND_TOPMOST),
            place.left,
            place.top,
            width,
            height,
            SWP_NOACTIVATE | SWP_SHOWWINDOW,
        )?;
        let _ = InvalidateRect(Some(window), None, false);
        // Counts from the start again if it is already running.
        SetTimer(Some(window), TIMER, SHOWN_MS, None);
    }
    Ok(())
}

fn create() -> Result<HWND> {
    // SAFETY: plain window creation on this thread, with static strings.
    unsafe {
        let instance = GetModuleHandleW(None)?.into();
        // Fails when it already exists, which is fine.
        RegisterClassW(&WNDCLASSW {
            lpfnWndProc: Some(window_procedure),
            hInstance: instance,
            lpszClassName: CLASS,
            ..Default::default()
        });
        let window = CreateWindowExW(
            // Out of the way of focus, clicks and the task switcher.
            WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_LAYERED | WS_EX_TRANSPARENT,
            CLASS,
            None,
            WS_POPUP,
            0,
            0,
            0,
            0,
            None,
            None,
            Some(instance),
            None,
        )?;
        // Layered windows stay invisible until they get an opacity.
        SetLayeredWindowAttributes(window, COLORREF(0), u8::MAX, LWA_ALPHA)?;
        let rounded = DWMWCP_ROUND;
        // Only looks.
        let _ = DwmSetWindowAttribute(
            window,
            DWMWA_WINDOW_CORNER_PREFERENCE,
            (&raw const rounded).cast(),
            size_of_val(&rounded) as u32,
        );
        Ok(window)
    }
}

/// The scale of the monitor that shows a window.
fn scale_for(window: HWND) -> f32 {
    let (mut x, mut y) = (0, 0);
    // SAFETY: both numbers are valid for writes.
    let read = unsafe {
        let monitor = MonitorFromWindow(window, MONITOR_DEFAULTTONEAREST);
        GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut x, &mut y)
    };
    read.map_or(1., |()| x as f32 / NORMAL_DPI)
}

fn font(height: f32) -> Result<Owned<HFONT>> {
    // SAFETY: Windows copies the name.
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
            &HSTRING::from("Segoe UI"),
        );
        if font.is_invalid() {
            return Err(Error::from_thread());
        }
        Ok(Owned::new(font))
    }
}

fn place_for(text: Extent, scale: f32, over: Rect) -> Rect {
    let padded = |text: i32, padding: i32| text + 2 * (padding as f32 * scale).round() as i32;
    over.center(Extent {
        width: padded(text.width, PADDING.width),
        height: padded(text.height, PADDING.height),
    })
}

impl Label {
    fn measure(&self) -> Extent {
        let mut size = SIZE::default();
        // SAFETY: the device context is released, with its old font back in it.
        unsafe {
            let context = GetDC(Some(self.window));
            let old = SelectObject(context, (*self.font).into());
            let _ = GetTextExtentPoint32W(context, &self.text, &mut size);
            SelectObject(context, old);
            ReleaseDC(Some(self.window), context);
        }
        Extent {
            width: size.cx,
            height: size.cy,
        }
    }

    fn paint(&mut self) {
        let mut area = RECT::default();
        let mut painting = PAINTSTRUCT::default();
        // SAFETY: everything selected or made for painting is undone or freed.
        unsafe {
            let context = BeginPaint(self.window, &mut painting);
            let _ = GetClientRect(self.window, &mut area);
            let brush = Owned::new(CreateSolidBrush(self.colors.background));
            FillRect(context, &area, *brush);
            SetBkMode(context, TRANSPARENT);
            SetTextColor(context, self.colors.text);
            let old = SelectObject(context, (*self.font).into());
            let format = DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX;
            DrawTextW(context, &mut self.text, &mut area, format);
            SelectObject(context, old);
            let _ = EndPaint(self.window, &painting);
        }
    }
}

unsafe extern "system" fn window_procedure(
    window: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match message {
        WM_PAINT => {
            let painted = LABEL.with_borrow_mut(|label| label.as_mut().map(Label::paint).is_some());
            if painted {
                return LRESULT(0);
            }
        }
        WM_TIMER => {
            // SAFETY: the window belongs to this thread. Its timer goes with it.
            let _ = unsafe { DestroyWindow(window) };
            LABEL.take();
            return LRESULT(0);
        }
        _ => {}
    }
    // SAFETY: forwards the arguments Windows passed in.
    unsafe { DefWindowProcW(window, message, wparam, lparam) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labels_are_centered_and_grow_with_the_scale() {
        let over = Rect {
            left: 100,
            top: 100,
            right: 1100,
            bottom: 700,
        };
        let text = Extent {
            width: 60,
            height: 30,
        };
        for (scale, width, height) in [(1., 100, 50), (1.5, 120, 60)] {
            let place = place_for(text, scale, over);
            assert_eq!(place.extent(), Extent { width, height });
            assert_eq!(place, over.center(place.extent()));
        }
    }
}
