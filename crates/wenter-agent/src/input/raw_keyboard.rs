//! Keyboard input from every app, through Raw Input. Unlike a keyboard hook it
//! can't slow typing down, and Windows never silently removes it.

use std::mem::size_of;

use wenter_core::{config::TapKey, tap::KeyEvent};
use windows::{
    Win32::{
        Foundation::HWND,
        UI::Input::{
            GetRawInputData, HRAWINPUT, KeyboardAndMouse::*, RAWINPUT, RAWINPUTDEVICE,
            RAWINPUTHEADER, RID_INPUT, RIDEV_INPUTSINK, RIDEV_REMOVE, RIM_TYPEKEYBOARD,
            RegisterRawInputDevices,
        },
        UI::WindowsAndMessaging::{RI_KEY_BREAK, RI_KEY_E0},
    },
    core::Result,
};

const RIGHT_SHIFT_SCAN_CODE: u16 = 0x36;
/// Sent with some navigation keys. It is not a real key press.
const FAKE_KEY: u16 = 0xFF;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RawKey {
    virtual_key: u16,
    scan_code: u16,
    extended: bool,
    down: bool,
}

/// Starts or stops delivering `WM_INPUT` to the window.
pub fn listen(window: HWND, on: bool) -> Result<()> {
    const GENERIC_DESKTOP: u16 = 1;
    const KEYBOARD: u16 = 6;
    let device = RAWINPUTDEVICE {
        usUsagePage: GENERIC_DESKTOP,
        usUsage: KEYBOARD,
        dwFlags: if on { RIDEV_INPUTSINK } else { RIDEV_REMOVE },
        hwndTarget: if on { window } else { HWND::default() },
    };
    // SAFETY: one valid device description of the given size.
    unsafe { RegisterRawInputDevices(&[device], size_of::<RAWINPUTDEVICE>() as u32) }
}

/// Reads a keyboard event during `WM_INPUT`.
pub fn read(handle: HRAWINPUT) -> Option<RawKey> {
    let mut input = RAWINPUT::default();
    let mut size = size_of::<RAWINPUT>() as u32;
    // SAFETY: the buffer is `size` bytes, and the union is read as a keyboard
    // only after the header says it is one.
    let keyboard = unsafe {
        let read = GetRawInputData(
            handle,
            RID_INPUT,
            Some((&raw mut input).cast()),
            &mut size,
            size_of::<RAWINPUTHEADER>() as u32,
        );
        if read == u32::MAX || input.header.dwType != RIM_TYPEKEYBOARD.0 {
            return None;
        }
        input.data.keyboard
    };
    let flags = u32::from(keyboard.Flags);
    let key = RawKey {
        virtual_key: keyboard.VKey,
        scan_code: keyboard.MakeCode,
        extended: flags & RI_KEY_E0 != 0,
        down: flags & RI_KEY_BREAK == 0,
    };
    (!key.is_fake()).then_some(key)
}

impl RawKey {
    /// What this means to a detector waiting for `target`.
    pub fn as_tap_event(self, target: TapKey) -> Option<KeyEvent> {
        match (self.tap_key() == Some(target), self.down) {
            (true, true) => Some(KeyEvent::TargetDown),
            (true, false) => Some(KeyEvent::TargetUp),
            (false, true) => Some(KeyEvent::OtherDown),
            (false, false) => None,
        }
    }

    /// The numeric keypad and arrows wrap themselves in extended Shift presses.
    fn is_fake(self) -> bool {
        self.virtual_key == FAKE_KEY || (self.virtual_key == VK_SHIFT.0 && self.extended)
    }

    fn tap_key(self) -> Option<TapKey> {
        let is_right = self.extended || self.scan_code == RIGHT_SHIFT_SCAN_CODE;
        match (VIRTUAL_KEY(self.virtual_key), is_right) {
            (VK_SHIFT, false) => Some(TapKey::LeftShift),
            (VK_SHIFT, true) => Some(TapKey::RightShift),
            (VK_CONTROL, false) => Some(TapKey::LeftCtrl),
            (VK_CONTROL, true) => Some(TapKey::RightCtrl),
            (VK_MENU, false) => Some(TapKey::LeftAlt),
            (VK_MENU, true) => Some(TapKey::RightAlt),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(virtual_key: VIRTUAL_KEY, scan_code: u16, extended: bool) -> RawKey {
        RawKey {
            virtual_key: virtual_key.0,
            scan_code,
            extended,
            down: true,
        }
    }

    #[test]
    fn tells_left_and_right_modifiers_apart() {
        let cases = [
            (key(VK_SHIFT, 0x2A, false), TapKey::LeftShift),
            (key(VK_SHIFT, 0x36, false), TapKey::RightShift),
            (key(VK_CONTROL, 0x1D, false), TapKey::LeftCtrl),
            (key(VK_CONTROL, 0x1D, true), TapKey::RightCtrl),
            (key(VK_MENU, 0x38, false), TapKey::LeftAlt),
            (key(VK_MENU, 0x38, true), TapKey::RightAlt),
        ];
        for (raw, expected) in cases {
            for target in TapKey::ALL {
                let event = if target == expected {
                    KeyEvent::TargetDown
                } else {
                    KeyEvent::OtherDown
                };
                assert_eq!(raw.as_tap_event(target), Some(event), "{raw:?} {target:?}");
            }
        }
    }

    #[test]
    fn ignores_fake_shifts_and_other_releases() {
        assert!(key(VK_SHIFT, 0x2A, true).is_fake());
        assert!(!key(VK_SHIFT, 0x2A, false).is_fake());
        let release = RawKey {
            down: false,
            ..key(VK_A, 0x1E, false)
        };
        assert_eq!(release.as_tap_event(TapKey::RightShift), None);
    }
}
