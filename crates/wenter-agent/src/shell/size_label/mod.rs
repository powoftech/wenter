//! A few characters on top of a window, telling the size it just got. The
//! label exists only while you can see it.

mod drawing;

use std::{cell::RefCell, ffi::c_void};

use wenter_core::{
    config::ModeChoice,
    geometry::{Extent, Rect},
};
use wenter_windows::{Target, text_scale};
use windows::{
    Win32::{
        Foundation::{COLORREF, HWND, LPARAM, LRESULT, RECT, WPARAM},
        Graphics::{Dwm::*, Gdi::*},
        System::LibraryLoader::GetModuleHandleW,
        UI::{
            HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI},
            WindowsAndMessaging::*,
        },
    },
    core::{Error, PCWSTR, Result, w},
};

use drawing::{Colors, Drawing};

const CLASS: PCWSTR = w!("wenter-size-label");
const SHOWN_MS: u32 = 1000;
const TIMER: usize = 1;
/// Lengths at normal scale.
const FONT_HEIGHT: f32 = 24.;
const PADDING: Extent = Extent {
    width: 20,
    height: 12,
};
const NORMAL_DPI: f32 = 96.;

/// The label on screen.
struct Label {
    window: HWND,
    drawing: Drawing,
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
    let height = FONT_HEIGHT * scale * text_scale();
    let drawing = Drawing::new(text, height, Colors::new(mode))?;
    let border = drawing.colors.border;
    let border = border.unwrap_or(COLORREF(DWMWA_COLOR_DEFAULT));
    set_attribute(window, DWMWA_BORDER_COLOR, &border);
    let place = place_for(drawing.measure(window), scale, over);
    LABEL.set(Some(Label { window, drawing }));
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
        set_attribute(window, DWMWA_WINDOW_CORNER_PREFERENCE, &DWMWCP_ROUND);
        Ok(window)
    }
}

/// Changes only looks, so it doesn't matter if it fails.
fn set_attribute<T>(window: HWND, attribute: DWMWINDOWATTRIBUTE, value: &T) {
    let pointer: *const c_void = (&raw const *value).cast();
    // SAFETY: callers pass the plain-data type documented for the attribute,
    // which Windows copies.
    let _ = unsafe { DwmSetWindowAttribute(window, attribute, pointer, size_of_val(value) as u32) };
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

fn place_for(text: Extent, scale: f32, over: Rect) -> Rect {
    let padded = |text: i32, padding: i32| text + 2 * (padding as f32 * scale).round() as i32;
    over.center(Extent {
        width: padded(text.width, PADDING.width),
        height: padded(text.height, PADDING.height),
    })
}

impl Label {
    fn paint(&mut self) {
        let mut area = RECT::default();
        let mut painting = PAINTSTRUCT::default();
        // SAFETY: called while Windows asks for painting, which ends here too.
        unsafe {
            let context = BeginPaint(self.window, &mut painting);
            let _ = GetClientRect(self.window, &mut area);
            self.drawing.paint(context, area);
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
        for (scale, width, height) in [(1., 100, 54), (1.5, 120, 66)] {
            let place = place_for(text, scale, over);
            assert_eq!(place.extent(), Extent { width, height });
            assert_eq!(place, over.center(place.extent()));
        }
    }

    /// Shows the label over the window in front, for a second in each mode.
    #[test]
    #[ignore = "only for looking at"]
    fn show_labels() {
        for mode in [ModeChoice::Light, ModeChoice::Dark] {
            let target = Target::foreground().expect("a window is in front");
            show("1280 × 720", target, mode).unwrap();
            let mut message = MSG::default();
            while LABEL.with_borrow(Option::is_some) {
                // SAFETY: `message` is valid for writes.
                unsafe {
                    let _ = GetMessageW(&mut message, None, 0, 0);
                    DispatchMessageW(&message);
                }
            }
        }
    }
}
