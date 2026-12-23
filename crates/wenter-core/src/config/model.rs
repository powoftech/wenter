use std::ops::RangeInclusive;

use serde::{Deserialize, Serialize};

use super::appearance::Appearance;
use crate::{shortcut::Shortcut, text::LanguageChoice};

pub const VERSION: u32 = 1;
/// Five Shift presses opens the Sticky Keys prompt, so stop at four.
pub const PRESSES: RangeInclusive<u8> = 2..=4;
pub const TIMEOUT_MS: RangeInclusive<u32> = 300..=3000;
pub const PERCENT: RangeInclusive<u8> = 20..=100;
pub const MAX_PRESETS: usize = 6;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub version: u32,
    pub tap: Tap,
    pub shortcut: ShortcutTrigger,
    pub size: Size,
    pub appearance: Appearance,
    pub general: General,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Tap {
    pub enabled: bool,
    pub key: TapKey,
    pub presses: u8,
    pub timeout_ms: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TapKey {
    LeftShift,
    RightShift,
    LeftCtrl,
    RightCtrl,
    LeftAlt,
    RightAlt,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ShortcutTrigger {
    pub enabled: bool,
    pub keys: Shortcut,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Size {
    pub resize: bool,
    pub force_non_resizable: bool,
    pub presets: Vec<Preset>,
}

/// Share of the monitor's work area, in percent.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Preset {
    pub width: u8,
    pub height: u8,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct General {
    pub start_at_login: bool,
    pub open_settings_on_start: bool,
    pub language: LanguageChoice,
}

impl Config {
    /// Brings every value into its allowed range. The file is user-writable and
    /// read by an elevated process, so nothing out of range may get through.
    pub fn normalized(mut self) -> Self {
        self.version = VERSION;
        self.tap.presses = clamp(self.tap.presses, PRESSES);
        self.tap.timeout_ms = clamp(self.tap.timeout_ms, TIMEOUT_MS);
        self.size.presets.truncate(MAX_PRESETS);
        if self.size.presets.is_empty() {
            self.size.presets = Size::default().presets;
        }
        for preset in &mut self.size.presets {
            *preset = Preset::new(preset.width, preset.height);
        }
        self
    }
}

impl TapKey {
    pub const ALL: [Self; 6] = [
        Self::LeftShift,
        Self::RightShift,
        Self::LeftCtrl,
        Self::RightCtrl,
        Self::LeftAlt,
        Self::RightAlt,
    ];
}

impl Preset {
    pub fn new(width: u8, height: u8) -> Self {
        Self {
            width: clamp(width, PERCENT),
            height: clamp(height, PERCENT),
        }
    }
}

impl Default for Config {
    fn default() -> Self {
        Self {
            version: VERSION,
            tap: Tap::default(),
            shortcut: ShortcutTrigger::default(),
            size: Size::default(),
            appearance: Appearance::default(),
            general: General::default(),
        }
    }
}

impl Default for Tap {
    fn default() -> Self {
        Self {
            enabled: true,
            key: TapKey::RightShift,
            presses: 3,
            timeout_ms: 1050,
        }
    }
}

impl Default for ShortcutTrigger {
    fn default() -> Self {
        Self {
            enabled: true,
            keys: Shortcut::default(),
        }
    }
}

impl Default for Size {
    fn default() -> Self {
        Self {
            resize: true,
            force_non_resizable: false,
            presets: [90, 75, 60].map(|p| Preset::new(p, p)).to_vec(),
        }
    }
}

impl Default for General {
    fn default() -> Self {
        Self {
            start_at_login: true,
            open_settings_on_start: false,
            language: LanguageChoice::default(),
        }
    }
}

fn clamp<T: Ord + Copy>(value: T, range: RangeInclusive<T>) -> T {
    value.clamp(*range.start(), *range.end())
}
