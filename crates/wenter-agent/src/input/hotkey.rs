use wenter_core::shortcut::{Modifiers, Shortcut};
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

const HOTKEY_ID: i32 = 1;

/// The regular shortcut, at most one at a time.
pub struct Hotkey {
    window: HWND,
    registered: Option<Shortcut>,
}

impl Hotkey {
    pub fn new(window: HWND) -> Self {
        Self {
            window,
            registered: None,
        }
    }

    /// Switches to `wanted`. Fails when another app already owns it.
    pub fn set(&mut self, wanted: Option<Shortcut>) -> Result<()> {
        if self.registered == wanted {
            return Ok(());
        }
        self.clear();
        if let Some(shortcut) = wanted {
            // SAFETY: the window belongs to this thread.
            unsafe {
                RegisterHotKey(
                    Some(self.window),
                    HOTKEY_ID,
                    flags(shortcut.modifiers()) | MOD_NOREPEAT,
                    shortcut.key().virtual_key(),
                )?;
            }
            self.registered = wanted;
        }
        Ok(())
    }

    fn clear(&mut self) {
        if self.registered.take().is_some() {
            // SAFETY: registered by `set` on this thread.
            let _ = unsafe { UnregisterHotKey(Some(self.window), HOTKEY_ID) };
        }
    }
}

impl Drop for Hotkey {
    fn drop(&mut self) {
        self.clear();
    }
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
