use super::{Config, ShortcutTrigger};

/// What a regular shortcut can do. When two share their keys, the first one
/// here gets them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Center,
    Undo,
    NextMonitor,
}

impl Action {
    pub const ALL: [Self; 3] = [Self::Center, Self::Undo, Self::NextMonitor];
}

impl Config {
    pub fn trigger(&self, action: Action) -> &ShortcutTrigger {
        match action {
            Action::Center => &self.shortcut,
            Action::Undo => &self.undo,
            Action::NextMonitor => &self.next_monitor,
        }
    }

    pub fn trigger_mut(&mut self, action: Action) -> &mut ShortcutTrigger {
        match action {
            Action::Center => &mut self.shortcut,
            Action::Undo => &mut self.undo,
            Action::NextMonitor => &mut self.next_monitor,
        }
    }

    /// Another action in use with the same keys.
    pub fn shares_keys_with(&self, action: Action) -> Option<Action> {
        let keys = self.trigger(action).keys;
        Action::ALL.into_iter().find(|other| {
            let trigger = self.trigger(*other);
            *other != action && trigger.enabled && trigger.keys == keys
        })
    }
}
