//! Recognises a key tapped several times in quick succession.

use std::collections::VecDeque;

use crate::config::Tap;

/// Held longer than this, a key is being used as a modifier, not tapped.
const MAX_HOLD_MS: u64 = 400;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyEvent {
    TargetDown,
    TargetUp,
    /// Any other key went down, including the same modifier on the other side,
    /// or a mouse button.
    OtherDown,
}

#[derive(Debug)]
pub struct TapDetector {
    presses: usize,
    timeout_ms: u64,
    held_since: Option<u64>,
    interrupted: bool,
    /// When each recent tap was pressed, oldest first.
    taps: VecDeque<u64>,
}

impl TapDetector {
    pub fn new(settings: &Tap) -> Self {
        Self {
            presses: settings.presses.into(),
            timeout_ms: settings.timeout_ms.into(),
            held_since: None,
            interrupted: false,
            taps: VecDeque::new(),
        }
    }

    /// Feeds one key event, timed by any steady millisecond clock.
    /// Returns true when it completes the sequence.
    pub fn on_key(&mut self, event: KeyEvent, now_ms: u64) -> bool {
        match event {
            KeyEvent::OtherDown => {
                self.taps.clear();
                self.interrupted = true;
                false
            }
            KeyEvent::TargetDown => {
                // Already held means the keyboard is auto-repeating.
                if self.held_since.is_none() {
                    self.held_since = Some(now_ms);
                    self.interrupted = false;
                }
                false
            }
            KeyEvent::TargetUp => self.finish_press(now_ms),
        }
    }

    /// A press that may still become a tap. A mouse click would end it.
    pub fn is_pressing(&self) -> bool {
        self.held_since.is_some() && !self.interrupted
    }

    fn finish_press(&mut self, now_ms: u64) -> bool {
        let Some(pressed_at) = self.held_since.take() else {
            return false;
        };
        if self.interrupted || now_ms.saturating_sub(pressed_at) > MAX_HOLD_MS {
            self.taps.clear();
            return false;
        }
        self.taps.push_back(pressed_at);
        self.taps
            .retain(|tap| now_ms.saturating_sub(*tap) <= self.timeout_ms);
        let complete = self.taps.len() >= self.presses;
        if complete {
            self.taps.clear();
        }
        complete
    }
}
