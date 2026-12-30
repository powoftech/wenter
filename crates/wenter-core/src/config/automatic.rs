//! Which windows get centered without being asked to, and at what size.

use super::{AppRule, AutoSize, Config, size::Size};

/// Why a window is centered although nobody pressed anything.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Occasion {
    /// It is new.
    Opened,
    /// It was maximized until now.
    Restored,
}

impl Config {
    /// Whether windows are centered on any occasion.
    pub fn centers_automatically(&self) -> bool {
        self.new_windows.enabled || self.restored_windows.enabled
    }

    /// What to do with the size of a window, given the rule for its app.
    /// `None` when the window is to be left alone.
    pub fn automatic_size(&self, occasion: Occasion, rule: Option<&AppRule>) -> Option<Size> {
        let (enabled, size, allowed) = match occasion {
            Occasion::Opened => (
                self.new_windows.enabled,
                self.new_windows.size,
                rule.is_none_or(|rule| rule.new_windows),
            ),
            Occasion::Restored => (
                self.restored_windows.enabled,
                self.restored_windows.size,
                rule.is_none_or(|rule| rule.restored_windows),
            ),
        };
        (enabled && allowed).then(|| {
            let shared = self.size_for(rule);
            Size {
                resize: shared.resize && size == AutoSize::First,
                ..shared
            }
        })
    }
}
