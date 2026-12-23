use gpui_kit::{Hsla, Rgba, black, rgb, white};
use wenter_core::config::Rgb;
use windows_registry::CURRENT_USER;

use super::palette::contrast;

const KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\Accent";
const BYTES_PER_COLOR: usize = 4;
/// The palette runs from lightest to darkest, with the accent itself fourth.
const LIGHTER: usize = 1;
const DARKER: usize = 4;

/// Readable text needs 4.5. The rest is for hovering, which dims the accent.
const TEXT_CONTRAST: f32 = 5.5;
const LIGHTNESS_STEP: f32 = 0.005;

/// The shades Windows uses for controls in each mode.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Accent {
    pub on_dark: Rgba,
    pub on_light: Rgba,
}

impl Default for Accent {
    /// Windows' own blue.
    fn default() -> Self {
        Self {
            on_dark: rgb(0x4CC2FF),
            on_light: rgb(0x005FB8),
        }
    }
}

impl Accent {
    /// Keeps the color's hue, and its lightness as far as text allows.
    pub fn readable(color: Rgb) -> Self {
        Self {
            on_dark: shade_until_readable(color, black(), LIGHTNESS_STEP),
            on_light: shade_until_readable(color, white(), -LIGHTNESS_STEP),
        }
    }

    pub fn shade(self, dark: bool) -> Rgba {
        if dark { self.on_dark } else { self.on_light }
    }
}

fn shade_until_readable(color: Rgb, text: Hsla, step: f32) -> Rgba {
    let mut shade = to_hsla(color);
    // Black on white is 21, so this always gets there.
    while contrast(shade.into(), text.into()) < TEXT_CONTRAST {
        shade.l += step;
    }
    shade.into()
}

pub fn to_hsla(color: Rgb) -> Hsla {
    let [r, g, b] = color.0;
    rgb(u32::from_be_bytes([0, r, g, b])).into()
}

pub fn to_rgb(color: Hsla) -> Rgb {
    let color = Rgba::from(color);
    Rgb([color.r, color.g, color.b].map(|channel| (channel * 255.).round() as u8))
}

pub fn load() -> Accent {
    CURRENT_USER
        .open(KEY)
        .and_then(|key| key.get_value("AccentPalette"))
        .ok()
        .and_then(|palette| parse(&palette))
        .unwrap_or_default()
}

fn parse(palette: &[u8]) -> Option<Accent> {
    let shade = |index: usize| {
        let bytes = palette.get(index * BYTES_PER_COLOR..)?.get(..3)?;
        let [r, g, b] = [bytes[0], bytes[1], bytes[2]].map(u32::from);
        Some(rgb(r << 16 | g << 8 | b))
    };
    Some(Accent {
        on_dark: shade(LIGHTER)?,
        on_light: shade(DARKER)?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_shades_windows_uses() {
        let palette = [
            0xB1, 0xE5, 0xF7, 0, 0x89, 0xC4, 0xEB, 0, 0x42, 0x8A, 0xDA, 0, 0x29, 0x74, 0xD0, 0,
            0x20, 0x5B, 0xB4, 0,
        ];
        let expected = Accent {
            on_dark: rgb(0x89C4EB),
            on_light: rgb(0x205BB4),
        };
        assert_eq!(parse(&palette), Some(expected));
        assert_eq!(parse(&palette[..8]), None);
    }
}
