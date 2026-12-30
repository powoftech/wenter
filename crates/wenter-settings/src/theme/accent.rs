use gpui_kit::{Hsla, Rgba, black, rgb, white};
use wenter_core::config::Rgb;

use super::palette::contrast;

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
