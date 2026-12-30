//! Light or dark, as Windows has it.

use std::mem::size_of;

use wenter_core::config::ModeChoice;
use windows::Win32::UI::{
    Accessibility::{HCF_HIGHCONTRASTON, HIGHCONTRASTW},
    WindowsAndMessaging::{
        SPI_GETHIGHCONTRAST, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS, SystemParametersInfoW,
    },
};
use windows_registry::CURRENT_USER;

const KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize";

/// What the choice in settings comes down to.
pub fn is_app_light(mode: ModeChoice) -> bool {
    match mode {
        ModeChoice::System => uses_light("AppsUseLightTheme").unwrap_or(true),
        ModeChoice::Light => true,
        ModeChoice::Dark => false,
    }
}

fn uses_light(setting: &str) -> Option<bool> {
    let key = CURRENT_USER.open(KEY).ok()?;
    key.get_u32(setting).ok().map(|light| light != 0)
}

pub fn is_contrast() -> bool {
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
