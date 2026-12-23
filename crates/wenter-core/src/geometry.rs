//! Window placement maths, in physical pixels.

use crate::config::Preset;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rect {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Extent {
    pub width: i32,
    pub height: i32,
}

/// Invisible border between a window's outer rectangle and what you can see.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Insets {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

impl Rect {
    pub fn extent(self) -> Extent {
        Extent {
            width: self.right - self.left,
            height: self.bottom - self.top,
        }
    }

    /// Centers a box of this size here. One too big to fit starts at the
    /// top-left corner instead, so its title bar stays reachable.
    pub fn center(self, inner: Extent) -> Self {
        let outer = self.extent();
        let left = self.left + ((outer.width - inner.width) / 2).max(0);
        let top = self.top + ((outer.height - inner.height) / 2).max(0);
        Self {
            left,
            top,
            right: left + inner.width,
            bottom: top + inner.height,
        }
    }

    pub fn expand(self, insets: Insets) -> Self {
        Self {
            left: self.left - insets.left,
            top: self.top - insets.top,
            right: self.right + insets.right,
            bottom: self.bottom + insets.bottom,
        }
    }

    pub fn is_near(self, other: Self, tolerance: i32) -> bool {
        [
            self.left - other.left,
            self.top - other.top,
            self.right - other.right,
            self.bottom - other.bottom,
        ]
        .iter()
        .all(|difference| difference.abs() <= tolerance)
    }
}

impl Extent {
    pub fn scale(self, preset: Preset) -> Self {
        let percent = |length: i32, share: u8| (length * i32::from(share) + 50) / 100;
        Self {
            width: percent(self.width, preset.width),
            height: percent(self.height, preset.height),
        }
    }
}

impl Insets {
    pub fn between(outer: Rect, visible: Rect) -> Self {
        Self {
            left: visible.left - outer.left,
            top: visible.top - outer.top,
            right: outer.right - visible.right,
            bottom: outer.bottom - visible.bottom,
        }
    }
}
