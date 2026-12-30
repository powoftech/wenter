use wenter_core::{
    config::Action,
    shortcut::{Modifiers, Shortcut},
};
use windows::{
    Win32::{
        Foundation::HWND,
        UI::Input::KeyboardAndMouse::{
            HOT_KEY_MODIFIERS, MOD_ALT, MOD_CONTROL, MOD_NOREPEAT, MOD_SHIFT, MOD_WIN,
            RegisterHotKey, UnregisterHotKey,
        },
    },
    core::Result,
};

/// The regular shortcuts, at most one for each action.
pub struct Hotkeys {
    window: HWND,
    registered: [Option<Shortcut>; Action::ALL.len()],
}

impl Hotkeys {
    pub fn new(window: HWND) -> Self {
        Self {
            window,
            registered: Default::default(),
        }
    }

    /// Switches to the wanted shortcuts. Returns those that another app
    /// already owns.
    pub fn set(&mut self, wanted: impl Fn(Action) -> Option<Shortcut>) -> Vec<Shortcut> {
        // Release first, so that two actions can swap their keys.
        for action in Action::ALL {
            if self.registered[action as usize] != wanted(action) {
                self.clear(action);
            }
        }
        let mut taken = Vec::new();
        for action in Action::ALL {
            if let Some(shortcut) = wanted(action)
                && self.registered[action as usize].is_none()
            {
                match self.register(action, shortcut) {
                    Ok(()) => self.registered[action as usize] = Some(shortcut),
                    Err(_) => taken.push(shortcut),
                }
            }
        }
        taken
    }

    fn register(&self, action: Action, shortcut: Shortcut) -> Result<()> {
        // SAFETY: the window belongs to this thread.
        unsafe {
            RegisterHotKey(
                Some(self.window),
                id(action),
                flags(shortcut.modifiers()) | MOD_NOREPEAT,
                shortcut.key().virtual_key(),
            )
        }
    }

    fn clear(&mut self, action: Action) {
        if self.registered[action as usize].take().is_some() {
            // SAFETY: registered by `set` on this thread.
            let _ = unsafe { UnregisterHotKey(Some(self.window), id(action)) };
        }
    }
}

impl Drop for Hotkeys {
    fn drop(&mut self) {
        for action in Action::ALL {
            self.clear(action);
        }
    }
}

/// Which action a `WM_HOTKEY` message is about.
pub fn action(hotkey_id: usize) -> Option<Action> {
    Action::ALL
        .into_iter()
        .find(|action| id(*action) as usize == hotkey_id)
}

fn id(action: Action) -> i32 {
    action as i32 + 1
}

fn flags(modifiers: Modifiers) -> HOT_KEY_MODIFIERS {
    [
        (modifiers.ctrl, MOD_CONTROL),
        (modifiers.alt, MOD_ALT),
        (modifiers.shift, MOD_SHIFT),
        (modifiers.win, MOD_WIN),
    ]
    .into_iter()
    .filter(|(held, _)| *held)
    .fold(HOT_KEY_MODIFIERS::default(), |all, (_, flag)| all | flag)
}
