//! Light or dark, as Windows has it.

use std::mem::size_of;

use wenter_core::config::ModeChoice;
use windows::Win32::{
    Graphics::Gdi::{COLOR_WINDOW, GetSysColor},
    UI::{
        Accessibility::{HCF_HIGHCONTRASTON, HIGHCONTRASTW},
        WindowsAndMessaging::{
            SPI_GETHIGHCONTRAST, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS, SystemParametersInfoW,
        },
    },
};
use windows_registry::CURRENT_USER;

const KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize";
const MIDDLE: u32 = 128;

/// The taskbar has its own light or dark setting, apart from the one for apps.
/// Contrast themes ignore both and use their own colors.
pub fn is_taskbar_light() -> bool {
    if is_contrast() {
        // SAFETY: no pointers involved.
        return brightness(unsafe { GetSysColor(COLOR_WINDOW) }) > MIDDLE;
    }
    uses_light("SystemUsesLightTheme").unwrap_or(false)
}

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

/// Perceived brightness of a `0x00BBGGRR` color, from 0 to 255.
fn brightness(color: u32) -> u32 {
    let channel = |shift: u32| (color >> shift) & 0xFF;
    (channel(0) * 299 + channel(8) * 587 + channel(16) * 114) / 1000
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tells_bright_from_dark() {
        assert_eq!(brightness(0x00FF_FFFF), 255);
        assert_eq!(brightness(0), 0);
        assert!(brightness(0x0000_FFFF) > MIDDLE, "yellow is bright");
        assert!(brightness(0x00FF_0000) < MIDDLE, "blue is dark");
    }
}
