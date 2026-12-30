//! Remembers what Wenter did to recent windows: where each one was before,
//! where it was put, and which size it got.

use std::collections::VecDeque;

use crate::geometry::Rect;

/// Apps may round their size, for example terminals to whole characters.
const TOLERANCE: i32 = 2;
const MAX_WINDOWS: usize = 32;

/// Where a window is. A maximized one has the place it returns to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Placement {
    pub rect: Rect,
    pub maximized: bool,
}

#[derive(Debug, Default)]
pub struct History {
    /// The most recent one is last.
    entries: VecDeque<Entry>,
}

#[derive(Debug)]
struct Entry {
    window: isize,
    original: Placement,
    placed: Rect,
    preset: Option<usize>,
}

impl History {
    /// The size step a window is on, unless it was moved since.
    pub fn preset(&self, window: isize, now: Placement) -> Option<usize> {
        self.untouched(window, now)?.preset
    }

    /// Which size to give a window next.
    pub fn next_preset(&self, window: isize, now: Placement, preset_count: usize) -> usize {
        self.preset(window, now)
            .map_or(0, |preset| (preset + 1) % preset_count.max(1))
    }

    /// Remembers a change. The original place stays the same until someone
    /// else moves the window.
    pub fn record(
        &mut self,
        window: isize,
        before: Placement,
        placed: Rect,
        preset: Option<usize>,
    ) {
        let original = self
            .untouched(window, before)
            .map_or(before, |entry| entry.original);
        self.forget(window);
        if self.entries.len() == MAX_WINDOWS {
            self.entries.pop_front();
        }
        self.entries.push_back(Entry {
            window,
            original,
            placed,
            preset,
        });
    }

    /// Where the window was before Wenter changed it.
    pub fn original(&self, window: isize) -> Option<Placement> {
        self.entry(window).map(|entry| entry.original)
    }

    pub fn forget(&mut self, window: isize) {
        self.entries.retain(|entry| entry.window != window);
    }

    /// Starts every window at the first size again.
    pub fn restart_presets(&mut self) {
        for entry in &mut self.entries {
            entry.preset = None;
        }
    }

    fn entry(&self, window: isize) -> Option<&Entry> {
        self.entries.iter().find(|entry| entry.window == window)
    }

    fn untouched(&self, window: isize, now: Placement) -> Option<&Entry> {
        self.entry(window)
            .filter(|entry| !now.maximized && entry.placed.is_near(now.rect, TOLERANCE))
    }
}
