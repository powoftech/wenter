//! Finds the windows to center without being asked to: new ones, and those
//! that stop being maximized.

mod new_windows;
mod restored;
mod settling;

use wenter_core::config::{Config, Occasion};
use wenter_windows::Target;

use new_windows::NewWindows;
use restored::RestoredWindows;
use settling::Settling;

/// How often to look at a window that has just opened or been restored.
pub const CHECK_MS: u32 = 50;

/// Hears nothing by itself. Whoever owns it passes on what happens.
pub struct AutoCenter {
    new_windows: Option<NewWindows>,
    restored: Option<RestoredWindows>,
    settling: Settling,
}

impl AutoCenter {
    /// Looks only for what is turned on.
    pub fn starting_now(config: &Config) -> Self {
        let mut restored = config
            .restored_windows
            .enabled
            .then(RestoredWindows::default);
        if let (Some(restored), Some(front)) = (&mut restored, Target::foreground()) {
            restored.on_foreground(front);
        }
        Self {
            new_windows: config.new_windows.enabled.then(NewWindows::starting_now),
            restored,
            settling: Settling::default(),
        }
    }

    /// A window came to the front. Returns whether to check it soon.
    pub fn on_foreground(&mut self, target: Target) -> bool {
        if let Some(restored) = &mut self.restored {
            restored.on_foreground(target);
        }
        let new = self
            .new_windows
            .as_mut()
            .is_some_and(|new_windows| new_windows.on_foreground(target));
        if new {
            self.settling.add(target, Occasion::Opened);
        }
        new
    }

    /// A window moved. Returns whether to check it soon.
    pub fn on_change(&mut self, target: Target) -> bool {
        let restored = self
            .restored
            .as_mut()
            .is_some_and(|restored| restored.on_change(target));
        if restored {
            self.settling.add(target, Occasion::Restored);
        }
        restored
    }

    /// Someone used a trigger on this window, so what it looks like now is
    /// what they want.
    pub fn leave_alone(&mut self, target: Target) {
        self.settling.remove(target);
        if let Some(restored) = &mut self.restored {
            restored.on_change(target);
        }
    }

    /// Looks at the waiting windows and returns those that are ready.
    pub fn check(&mut self, dialogs: bool) -> Vec<(Target, Occasion)> {
        self.settling.check(dialogs)
    }

    pub fn is_waiting(&self) -> bool {
        !self.settling.is_empty()
    }
}
