//! Regular shortcuts such as `Ctrl+Alt+C`.

use std::{fmt, str::FromStr};

use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Modifiers {
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    pub win: bool,
}

/// A letter, a digit, or F1 to F24 without F12, which Windows reserves.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Key {
    Character(u8),
    Function(u8),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Shortcut {
    modifiers: Modifiers,
    key: Key,
}

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ShortcutError {
    #[error("add Ctrl, Alt or Win to the shortcut")]
    MissingModifier,
    #[error("add a letter, number or function key to the shortcut")]
    MissingKey,
    #[error("\"{0}\" can't be used in a shortcut")]
    UnsupportedKey(String),
}

impl Shortcut {
    /// For defaults. `letter` is upper case.
    pub(crate) const fn ctrl_alt(letter: u8) -> Self {
        Self {
            modifiers: Modifiers {
                ctrl: true,
                alt: true,
                shift: false,
                win: false,
            },
            key: Key::Character(letter),
        }
    }

    pub fn new(modifiers: Modifiers, key: Key) -> Result<Self, ShortcutError> {
        if modifiers.ctrl || modifiers.alt || modifiers.win {
            Ok(Self { modifiers, key })
        } else {
            Err(ShortcutError::MissingModifier)
        }
    }

    pub fn modifiers(self) -> Modifiers {
        self.modifiers
    }

    pub fn key(self) -> Key {
        self.key
    }
}

impl Key {
    /// Windows virtual-key code.
    pub fn virtual_key(self) -> u32 {
        const VK_F1: u32 = 0x70;
        match self {
            Self::Character(character) => u32::from(character),
            Self::Function(number) => VK_F1 + u32::from(number) - 1,
        }
    }
}

impl Default for Shortcut {
    fn default() -> Self {
        Self::ctrl_alt(b'C')
    }
}

impl FromStr for Key {
    type Err = ShortcutError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let upper = text.to_ascii_uppercase();
        if let [character] = upper.as_bytes()
            && character.is_ascii_alphanumeric()
        {
            return Ok(Self::Character(*character));
        }
        upper
            .strip_prefix('F')
            .and_then(|number| number.parse().ok())
            .filter(|number| (1..=24).contains(number) && *number != 12)
            .map(Self::Function)
            .ok_or_else(|| ShortcutError::UnsupportedKey(text.to_owned()))
    }
}

impl fmt::Display for Key {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Character(character) => write!(f, "{}", char::from(*character)),
            Self::Function(number) => write!(f, "F{number}"),
        }
    }
}

impl FromStr for Shortcut {
    type Err = ShortcutError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let mut modifiers = Modifiers::default();
        let mut key = None;
        for part in text.split('+').map(str::trim).filter(|p| !p.is_empty()) {
            match part.to_ascii_lowercase().as_str() {
                "ctrl" | "control" => modifiers.ctrl = true,
                "alt" => modifiers.alt = true,
                "shift" => modifiers.shift = true,
                "win" => modifiers.win = true,
                _ if key.is_none() => key = Some(part.parse()?),
                _ => return Err(ShortcutError::UnsupportedKey(part.to_owned())),
            }
        }
        Self::new(modifiers, key.ok_or(ShortcutError::MissingKey)?)
    }
}

impl fmt::Display for Shortcut {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Modifiers {
            ctrl,
            alt,
            shift,
            win,
        } = self.modifiers;
        for (held, name) in [(win, "Win"), (ctrl, "Ctrl"), (alt, "Alt"), (shift, "Shift")] {
            if held {
                write!(f, "{name}+")?;
            }
        }
        write!(f, "{}", self.key)
    }
}

impl TryFrom<String> for Shortcut {
    type Error = ShortcutError;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        text.parse()
    }
}

impl From<Shortcut> for String {
    fn from(shortcut: Shortcut) -> Self {
        shortcut.to_string()
    }
}
