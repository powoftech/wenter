//! The Windows display settings that the look depends on.

use std::{mem::size_of, ptr};

use gpui_kit::{Rgba, rgb};
use windows_registry::CURRENT_USER;
use windows_sys::Win32::{
    Graphics::Gdi::{
        COLOR_BTNFACE, COLOR_BTNTEXT, COLOR_HIGHLIGHT, COLOR_HIGHLIGHTTEXT, COLOR_WINDOW,
        COLOR_WINDOWTEXT, GetSysColor, SYS_COLOR_INDEX,
    },
    UI::{
        Accessibility::{HCF_HIGHCONTRASTON, HIGHCONTRASTW},
        WindowsAndMessaging::{
            SPI_GETCLIENTAREAANIMATION, SPI_GETHIGHCONTRAST, SystemParametersInfoW,
        },
    },
};

use super::accent::{self, Accent};

const TEXT_SCALE_KEY: &str = r"Software\Microsoft\Accessibility";
/// The range of the text size slider in Windows, in percent.
const TEXT_SCALE: std::ops::RangeInclusive<u32> = 100..=225;

#[derive(Debug, Clone, PartialEq)]
pub struct SystemLook {
    pub accent: Accent,
    /// The colors of the contrast theme, if one is on.
    pub contrast: Option<ContrastColors>,
    pub text_scale: f32,
    pub animations: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ContrastColors {
    pub window: Rgba,
    pub window_text: Rgba,
    pub highlight: Rgba,
    pub highlight_text: Rgba,
    pub button: Rgba,
    pub button_text: Rgba,
}

impl SystemLook {
    pub fn load() -> Self {
        Self {
            accent: accent::load(),
            contrast: is_contrast_theme().then(ContrastColors::load),
            text_scale: text_scale(),
            animations: animations(),
        }
    }
}

impl ContrastColors {
    fn load() -> Self {
        Self {
            window: system_color(COLOR_WINDOW),
            window_text: system_color(COLOR_WINDOWTEXT),
            highlight: system_color(COLOR_HIGHLIGHT),
            highlight_text: system_color(COLOR_HIGHLIGHTTEXT),
            button: system_color(COLOR_BTNFACE),
            button_text: system_color(COLOR_BTNTEXT),
        }
    }
}

fn system_color(index: SYS_COLOR_INDEX) -> Rgba {
    // SAFETY: no pointers involved. The result is 0x00BBGGRR.
    let [r, g, b, _] = unsafe { GetSysColor(index) }.to_le_bytes();
    rgb(u32::from_be_bytes([0, r, g, b]))
}

fn text_scale() -> f32 {
    let percent = CURRENT_USER
        .open(TEXT_SCALE_KEY)
        .and_then(|key| key.get_u32("TextScaleFactor"))
        .unwrap_or(*TEXT_SCALE.start());
    percent.clamp(*TEXT_SCALE.start(), *TEXT_SCALE.end()) as f32 / 100.
}

fn animations() -> bool {
    let mut enabled = 1_i32;
    // SAFETY: Windows writes one BOOL, and `enabled` outlives the call. It keeps
    // its value if the call fails.
    unsafe {
        SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, (&raw mut enabled).cast(), 0);
    }
    enabled != 0
}

fn is_contrast_theme() -> bool {
    let mut contrast = HIGHCONTRASTW {
        cbSize: size_of::<HIGHCONTRASTW>() as u32,
        dwFlags: 0,
        lpszDefaultScheme: ptr::null_mut(),
    };
    // SAFETY: the structure has its size set and outlives the call. The flags
    // stay zero if the call fails.
    unsafe {
        SystemParametersInfoW(
            SPI_GETHIGHCONTRAST,
            contrast.cbSize,
            (&raw mut contrast).cast(),
            0,
        );
    }
    contrast.dwFlags & HCF_HIGHCONTRASTON != 0
}
