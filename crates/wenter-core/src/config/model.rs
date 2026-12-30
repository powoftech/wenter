use std::ops::RangeInclusive;

use serde::{Deserialize, Deserializer, Serialize};

use super::{
    appearance::Appearance,
    apps::{self, AppRule},
    size::{self, Size},
};
use crate::{shortcut::Shortcut, text::LanguageChoice};

pub const VERSION: u32 = 1;
/// Five Shift presses opens the Sticky Keys prompt, so stop at four.
pub const PRESSES: RangeInclusive<u8> = 2..=4;
pub const TIMEOUT_MS: RangeInclusive<u32> = 300..=3000;
const UNDO_KEYS: Shortcut = Shortcut::ctrl_alt(b'Z');
const NEXT_MONITOR_KEYS: Shortcut = Shortcut::ctrl_alt(b'M');

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub version: u32,
    pub tap: Tap,
    pub shortcut: ShortcutTrigger,
    #[serde(deserialize_with = "undo_trigger")]
    pub undo: ShortcutTrigger,
    #[serde(deserialize_with = "next_monitor_trigger")]
    pub next_monitor: ShortcutTrigger,
    pub size: Size,
    pub new_windows: NewWindows,
    pub restored_windows: RestoredWindows,
    pub appearance: Appearance,
    pub general: General,
    pub apps: Vec<AppRule>,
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

/// Centering windows as they open.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct NewWindows {
    pub enabled: bool,
    pub size: AutoSize,
    /// Windows that belong to another one. They always keep their size.
    pub dialogs: bool,
}

/// Centering windows when they stop being maximized.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct RestoredWindows {
    pub enabled: bool,
    pub size: AutoSize,
}

/// The size of a window that is centered without being asked to.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AutoSize {
    #[default]
    Keep,
    /// The first of the size presets.
    First,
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
        size::normalize(&mut self.size.presets);
        apps::normalize(&mut self.apps);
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

impl Default for Config {
    fn default() -> Self {
        Self {
            version: VERSION,
            tap: Tap::default(),
            shortcut: ShortcutTrigger::default(),
            undo: ShortcutTrigger::on(UNDO_KEYS),
            next_monitor: ShortcutTrigger::on(NEXT_MONITOR_KEYS),
            size: Size::default(),
            new_windows: NewWindows::default(),
            restored_windows: RestoredWindows::default(),
            appearance: Appearance::default(),
            general: General::default(),
            apps: Vec::new(),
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
        Self::on(Shortcut::default())
    }
}

impl ShortcutTrigger {
    fn on(keys: Shortcut) -> Self {
        Self {
            enabled: true,
            keys,
        }
    }
}

/// A shortcut whose missing parts come from its own defaults. Those of
/// [`ShortcutTrigger`] would give it the keys that center windows.
fn trigger_with<'de, D: Deserializer<'de>>(
    default_keys: Shortcut,
    deserializer: D,
) -> Result<ShortcutTrigger, D::Error> {
    #[derive(Deserialize)]
    struct Partial {
        enabled: Option<bool>,
        keys: Option<Shortcut>,
    }
    let Partial { enabled, keys } = Partial::deserialize(deserializer)?;
    Ok(ShortcutTrigger {
        enabled: enabled.unwrap_or(true),
        keys: keys.unwrap_or(default_keys),
    })
}

fn undo_trigger<'de, D: Deserializer<'de>>(deserializer: D) -> Result<ShortcutTrigger, D::Error> {
    trigger_with(UNDO_KEYS, deserializer)
}

fn next_monitor_trigger<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<ShortcutTrigger, D::Error> {
    trigger_with(NEXT_MONITOR_KEYS, deserializer)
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

pub(super) fn clamp<T: Ord + Copy>(value: T, range: RangeInclusive<T>) -> T {
    value.clamp(*range.start(), *range.end())
}
