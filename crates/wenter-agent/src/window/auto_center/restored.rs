//! Notices when the window in front stops being maximized. Only that one is
//! followed, since windows come to the front to be restored.

use wenter_windows::Target;

use crate::input::window_events::WindowWatch;

#[derive(Default)]
pub struct RestoredWindows {
    front: Option<Front>,
    /// Kept while windows of the same thread take turns in front.
    watch: Option<(u32, WindowWatch)>,
}

struct Front {
    target: Target,
    was_maximized: bool,
}

impl RestoredWindows {
    /// Follows this window from now on.
    pub fn on_foreground(&mut self, target: Target) {
        self.front = Some(Front {
            target,
            was_maximized: target.is_maximized(),
        });
        let thread = target.thread();
        if self.watch.as_ref().is_none_or(|(old, _)| *old != thread) {
            // The old one goes first. A closed window has no thread, and
            // thread 0 would stand for all of them.
            self.watch = None;
            self.watch = (thread != 0)
                .then(|| WindowWatch::changes_on(thread))
                .and_then(Result::ok)
                .map(|watch| (thread, watch));
        }
    }

    /// A window moved. Returns whether it just stopped being maximized.
    pub fn on_change(&mut self, target: Target) -> bool {
        let Some(front) = self.front.as_mut().filter(|front| front.target == target) else {
            return false;
        };
        // A minimized window may still return to being maximized.
        if target.is_minimized() {
            return false;
        }
        let was_maximized = std::mem::replace(&mut front.was_maximized, target.is_maximized());
        was_maximized && !front.was_maximized
    }
}
