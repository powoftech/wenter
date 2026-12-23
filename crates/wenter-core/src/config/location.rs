//! Where an app is, to look up its name and icon.

use serde::{Deserialize, Serialize};

/// Holds every installed Store app.
const APPS_FOLDER: &str = r"shell:AppsFolder\";
/// The longest path Windows allows.
const MAX_LENGTH: usize = 32_767;

/// The path of a program, or the entry of a Store app in the Start menu's
/// folder of apps. Only places on this PC count, so that a name in the settings
/// file can't make Windows contact another one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AppLocation(String);

impl AppLocation {
    pub fn program(path: &str) -> Option<Self> {
        Some(Self(path.to_owned())).filter(Self::is_valid)
    }

    /// `id` is an application user model ID, such as `Microsoft.Paint_8wekyb3d8bbwe!App`.
    pub fn store_app(id: &str) -> Option<Self> {
        Some(Self(format!("{APPS_FOLDER}{id}"))).filter(Self::is_valid)
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The letter of the drive a program is on.
    pub fn drive(&self) -> Option<char> {
        match self.0.as_bytes() {
            [letter, b':', b'\\', _, ..] if letter.is_ascii_alphabetic() => Some((*letter).into()),
            _ => None,
        }
    }

    pub(super) fn is_valid(&self) -> bool {
        let is_store_app = || {
            self.0.strip_prefix(APPS_FOLDER).is_some_and(|id| {
                id.contains('!')
                    && id
                        .chars()
                        .all(|c| c.is_ascii_alphanumeric() || "._-!".contains(c))
            })
        };
        self.0.len() <= MAX_LENGTH
            && !self.0.contains(|c: char| c.is_control() || c == '/')
            && (self.drive().is_some() || is_store_app())
    }
}
