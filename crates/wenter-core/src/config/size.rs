//! The sizes that windows get.

use std::{fmt, ops::RangeInclusive};

use serde::{Deserialize, Serialize};

use super::model::clamp;
use crate::geometry::Extent;

pub const MAX_PRESETS: usize = 6;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Size {
    pub resize: bool,
    pub force_non_resizable: bool,
    /// Shows the new size on the window for a moment.
    pub show_label: bool,
    pub presets: Vec<Preset>,
}

/// How large to make the visible part of a window.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Preset {
    pub width: u16,
    pub height: u16,
    #[serde(default, skip_serializing_if = "Unit::is_percent")]
    pub unit: Unit,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Unit {
    /// Share of the monitor's work area.
    #[default]
    #[serde(rename = "%")]
    Percent,
    /// Real pixels of the monitor, whatever its scale.
    #[serde(rename = "px")]
    Pixels,
}

impl Unit {
    pub const ALL: [Self; 2] = [Self::Percent, Self::Pixels];

    /// What a width or height may be.
    pub const fn range(self) -> RangeInclusive<u16> {
        match self {
            Self::Percent => 20..=100,
            Self::Pixels => 200..=8000,
        }
    }

    pub const fn symbol(self) -> &'static str {
        match self {
            Self::Percent => "%",
            Self::Pixels => "px",
        }
    }

    fn is_percent(&self) -> bool {
        *self == Self::Percent
    }
}

impl Preset {
    /// Brings both sides into the range of the unit.
    pub fn new(width: u16, height: u16, unit: Unit) -> Self {
        Self {
            width: clamp(width, unit.range()),
            height: clamp(height, unit.range()),
            unit,
        }
    }

    pub fn percent(width: u16, height: u16) -> Self {
        Self::new(width, height, Unit::Percent)
    }

    pub fn pixels(width: u16, height: u16) -> Self {
        Self::new(width, height, Unit::Pixels)
    }

    /// The size this is in a work area. Pixels that don't fit are cut off.
    pub fn extent(self, work: Extent) -> Extent {
        let side = |side: u16, work: i32| match self.unit {
            Unit::Percent => (work * i32::from(side) + 50) / 100,
            Unit::Pixels => i32::from(side).min(work),
        };
        Extent {
            width: side(self.width, work.width),
            height: side(self.height, work.height),
        }
    }

    /// About the same size in another unit.
    pub fn converted(self, unit: Unit, work: Extent) -> Self {
        if unit == self.unit {
            return self;
        }
        let Extent { width, height } = self.extent(work);
        let side = |side: i32, work: i32| {
            let side = match unit {
                Unit::Percent => (side * 100 + work / 2) / work.max(1),
                Unit::Pixels => side,
            };
            u16::try_from(side).unwrap_or(u16::MAX)
        };
        Self::new(side(width, work.width), side(height, work.height), unit)
    }
}

impl Size {
    /// The first size in a work area. `None` when windows keep theirs.
    pub fn first_extent(&self, work: Extent) -> Option<Extent> {
        let first = self.presets.first().filter(|_| self.resize)?;
        Some(first.extent(work))
    }
}

/// Such as `75%`, `75 × 60%` or `1280 × 720`.
impl fmt::Display for Preset {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self {
            width,
            height,
            unit,
        } = self;
        match unit {
            Unit::Percent if width == height => write!(f, "{width}%"),
            Unit::Percent => write!(f, "{width} × {height}%"),
            Unit::Pixels => write!(f, "{width} × {height}"),
        }
    }
}

impl Default for Size {
    fn default() -> Self {
        Self {
            resize: true,
            force_non_resizable: false,
            show_label: false,
            presets: [90, 75, 60].map(|p| Preset::percent(p, p)).to_vec(),
        }
    }
}

/// Fixes a list that windows step through. There is always at least one size.
pub(super) fn normalize(presets: &mut Vec<Preset>) {
    presets.truncate(MAX_PRESETS);
    if presets.is_empty() {
        *presets = Size::default().presets;
    }
    for preset in presets {
        *preset = Preset::new(preset.width, preset.height, preset.unit);
    }
}
