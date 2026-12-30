//! The Windows display settings that the look depends on.

use std::mem::size_of;

use gpui_kit::{Rgba, rgb};
use windows::{
    UI::ViewManagement::{UIColorType, UISettings},
    Win32::{
        Graphics::Gdi::{
            COLOR_BTNFACE, COLOR_BTNTEXT, COLOR_HIGHLIGHT, COLOR_HIGHLIGHTTEXT, COLOR_WINDOW,
            COLOR_WINDOWTEXT, GetSysColor, SYS_COLOR_INDEX,
        },
        UI::{
            Accessibility::{HCF_HIGHCONTRASTON, HIGHCONTRASTW},
            WindowsAndMessaging::{
                SPI_GETHIGHCONTRAST, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS, SystemParametersInfoW,
            },
        },
    },
    core::Result,
};

use super::accent::Accent;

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
    /// What Windows doesn't tell stays at its usual value.
    pub fn load() -> Self {
        let settings = UISettings::new().ok();
        let settings = settings.as_ref();
        Self {
            accent: settings
                .and_then(|settings| accent(settings).ok())
                .unwrap_or_default(),
            contrast: is_contrast_theme().then(ContrastColors::load),
            text_scale: settings
                .and_then(|settings| settings.TextScaleFactor().ok())
                .map_or(1., |scale| scale as f32),
            animations: settings
                .and_then(|settings| settings.AnimationsEnabled().ok())
                .unwrap_or(true),
        }
    }
}

/// The shades that Windows' own controls have.
fn accent(settings: &UISettings) -> Result<Accent> {
    let color = |kind| {
        let color = settings.GetColorValue(kind)?;
        Result::Ok(rgb(u32::from_be_bytes([0, color.R, color.G, color.B])))
    };
    Ok(Accent {
        on_dark: color(UIColorType::AccentLight2)?,
        on_light: color(UIColorType::AccentDark1)?,
    })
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

fn is_contrast_theme() -> bool {
    let mut contrast = HIGHCONTRASTW {
        cbSize: size_of::<HIGHCONTRASTW>() as u32,
        ..Default::default()
    };
    // SAFETY: the structure has its size set and outlives the call.
    let read = unsafe {
        SystemParametersInfoW(
            SPI_GETHIGHCONTRAST,
            contrast.cbSize,
            Some((&raw mut contrast).cast()),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS::default(),
        )
    };
    read.is_ok() && contrast.dwFlags.contains(HCF_HIGHCONTRASTON)
}
