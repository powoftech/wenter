//! Tells new windows from those that were already open.

use std::collections::HashSet;

use wenter_windows::Target;

/// Closed windows are forgotten once this many are known.
const MANY_WINDOWS: usize = 512;

/// Every window that was here before or has had its turn.
pub struct NewWindows(HashSet<isize>);

impl NewWindows {
    /// Windows that are already open aren't new.
    pub fn starting_now() -> Self {
        Self(
            Target::all()
                .into_iter()
                .filter(|target| target.is_visible())
                .map(Target::id)
                .collect(),
        )
    }

    /// A window came to the front. Returns whether it is a new one.
    pub fn on_foreground(&mut self, target: Target) -> bool {
        if self.0.len() >= MANY_WINDOWS {
            let open: HashSet<isize> = Target::all().into_iter().map(Target::id).collect();
            self.0.retain(|id| open.contains(id));
        }
        self.0.insert(target.id())
    }
}
