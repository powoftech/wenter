//! How Wenter looks. The colors on screen are worked out by the settings window.

use std::{fmt, str::FromStr};

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Appearance {
    pub mode: ModeChoice,
    pub accent: AccentChoice,
    pub sidebar: SidebarState,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ModeChoice {
    /// Whatever Windows uses for apps.
    #[default]
    System,
    Light,
    Dark,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SidebarState {
    #[default]
    Expanded,
    /// Only icons.
    Collapsed,
}

/// Written as `system`, a color name such as `purple`, or `#7A4FC0`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub enum AccentChoice {
    /// Whatever Windows uses.
    #[default]
    System,
    Preset(AccentPreset),
    Custom(Rgb),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AccentPreset {
    Blue,
    Purple,
    Pink,
    Red,
    Orange,
    Green,
    Teal,
    Gray,
}

/// Red, green and blue.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rgb(pub [u8; 3]);

#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[error("\"{0}\" is not a color. Use a code such as #7A4FC0")]
pub struct ColorError(String);

impl ModeChoice {
    pub const ALL: [Self; 3] = [Self::System, Self::Light, Self::Dark];
}

impl AccentPreset {
    pub const ALL: [Self; 8] = [
        Self::Blue,
        Self::Purple,
        Self::Pink,
        Self::Red,
        Self::Orange,
        Self::Green,
        Self::Teal,
        Self::Gray,
    ];

    /// The name in the settings file.
    pub fn id(self) -> &'static str {
        match self {
            Self::Blue => "blue",
            Self::Purple => "purple",
            Self::Pink => "pink",
            Self::Red => "red",
            Self::Orange => "orange",
            Self::Green => "green",
            Self::Teal => "teal",
            Self::Gray => "gray",
        }
    }

    pub fn color(self) -> Rgb {
        Rgb(match self {
            Self::Blue => [0x00, 0x5F, 0xB8],
            Self::Purple => [0x7A, 0x4F, 0xC0],
            Self::Pink => [0xB4, 0x35, 0x8A],
            Self::Red => [0xC0, 0x35, 0x3B],
            Self::Orange => [0xA8, 0x50, 0x0A],
            Self::Green => [0x2B, 0x7A, 0x32],
            Self::Teal => [0x0A, 0x73, 0x77],
            Self::Gray => [0x5D, 0x66, 0x70],
        })
    }
}

impl FromStr for Rgb {
    type Err = ColorError;

    /// The `#` is optional.
    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let digits = text.trim();
        let digits = digits.strip_prefix('#').unwrap_or(digits);
        // `from_str_radix` would also take a sign.
        if digits.len() == 6 && digits.bytes().all(|digit| digit.is_ascii_hexdigit()) {
            let value = u32::from_str_radix(digits, 16).expect("only hex digits");
            let [_, r, g, b] = value.to_be_bytes();
            Ok(Self([r, g, b]))
        } else {
            Err(ColorError(text.to_owned()))
        }
    }
}

impl fmt::Display for Rgb {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let [r, g, b] = self.0;
        write!(f, "#{r:02X}{g:02X}{b:02X}")
    }
}

impl TryFrom<String> for AccentChoice {
    type Error = ColorError;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        if text == "system" {
            return Ok(Self::System);
        }
        match AccentPreset::ALL
            .into_iter()
            .find(|preset| preset.id() == text)
        {
            Some(preset) => Ok(Self::Preset(preset)),
            None => text.parse().map(Self::Custom),
        }
    }
}

impl From<AccentChoice> for String {
    fn from(accent: AccentChoice) -> Self {
        match accent {
            AccentChoice::System => "system".to_owned(),
            AccentChoice::Preset(preset) => preset.id().to_owned(),
            AccentChoice::Custom(color) => color.to_string(),
        }
    }
}
