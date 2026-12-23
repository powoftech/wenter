//! Steps through size presets when the same window is triggered again.

use crate::geometry::Rect;

/// Apps may round their size, for example terminals to whole characters.
const TOLERANCE: i32 = 2;

#[derive(Debug, Default)]
pub struct Cycle {
    last: Option<Placement>,
}

#[derive(Debug)]
struct Placement {
    window: isize,
    rect: Rect,
    preset: usize,
}

impl Cycle {
    /// Which preset to apply to a window currently at `rect`.
    pub fn next(&self, window: isize, rect: Rect, preset_count: usize) -> usize {
        match &self.last {
            Some(last) if last.window == window && last.rect.is_near(rect, TOLERANCE) => {
                (last.preset + 1) % preset_count.max(1)
            }
            _ => 0,
        }
    }

    /// Remembers where the window really ended up.
    pub fn record(&mut self, window: isize, rect: Rect, preset: usize) {
        self.last = Some(Placement {
            window,
            rect,
            preset,
        });
    }

    pub fn reset(&mut self) {
        self.last = None;
    }
}
