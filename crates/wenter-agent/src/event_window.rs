//! The agent's hidden window. It turns Windows messages into [`Event`]s.
//!
//! Events are queued rather than handled inside the window procedure, because
//! an open tray menu runs its own message loop and would re-enter the app.

use std::{cell::RefCell, collections::VecDeque, sync::OnceLock};

use wenter_core::{
    config::Action,
    names::{AGENT_WINDOW_CLASS, WINDOW_TITLE},
};
use wenter_windows::Target;
use windows::{
    Win32::{
        Foundation::{HWND, LPARAM, LRESULT, POINT, WPARAM},
        System::{LibraryLoader::GetModuleHandleW, SystemInformation::GetTickCount64},
        UI::{
            Input::HRAWINPUT,
            Shell::{NIN_SELECT, NINF_KEY},
            WindowsAndMessaging::*,
        },
    },
    core::{HSTRING, PCWSTR, Result, w},
};

use crate::input::{
    hotkeys,
    raw_input::{self, RawInput},
};

pub const WM_TRAY: u32 = WM_APP + 1;
const NIN_KEYSELECT: u32 = NIN_SELECT | NINF_KEY;
const CONFIG_TIMER: usize = 1;
const CHECK_TIMER: usize = 2;
/// Editors often save in several steps. Wait for them to finish.
const CONFIG_SETTLE_MS: u32 = 100;

#[derive(Debug)]
pub enum Event {
    Input {
        input: RawInput,
        at_ms: u64,
    },
    Shortcut(Action),
    /// Another window came to the front.
    Foreground(Target),
    /// The window in front, or another one of its thread, moved.
    WindowChanged(Target),
    /// Time to look again at windows that may get centered.
    CheckWindows,
    ConfigChanged,
    TrayActivated,
    TrayMenu {
        at: POINT,
    },
    TaskbarCreated,
    /// The taskbar may have a new color or scale.
    AppearanceChanged,
    /// A monitor may have come or gone.
    DisplaysChanged,
    /// Another process asked Wenter to exit.
    ExitRequested,
}

thread_local! {
    static EVENTS: RefCell<VecDeque<Event>> = const { RefCell::new(VecDeque::new()) };
}

pub struct EventWindow(HWND);

impl EventWindow {
    /// A top-level window, not a message-only one, so that it hears Explorer
    /// announce a new taskbar.
    pub fn create() -> Result<Self> {
        let class_name = HSTRING::from(AGENT_WINDOW_CLASS);
        // SAFETY: plain window creation on this thread. Windows copies the strings.
        unsafe {
            let instance = GetModuleHandleW(None)?.into();
            let class = WNDCLASSW {
                lpfnWndProc: Some(window_procedure),
                hInstance: instance,
                lpszClassName: PCWSTR(class_name.as_ptr()),
                ..Default::default()
            };
            RegisterClassW(&class);
            let window = CreateWindowExW(
                WINDOW_EX_STYLE::default(),
                &class_name,
                &HSTRING::from(WINDOW_TITLE),
                WS_POPUP,
                0,
                0,
                0,
                0,
                None,
                None,
                Some(instance),
                None,
            )?;
            // Explorer runs without elevation, so an elevated agent has to let
            // its messages in.
            for message in [taskbar_created_message(), WM_TRAY, WM_SETTINGCHANGE] {
                ChangeWindowMessageFilterEx(window, message, MSGFLT_ALLOW, None)?;
            }
            Ok(Self(window))
        }
    }

    pub fn handle(&self) -> HWND {
        self.0
    }

    /// Raises [`Event::ConfigChanged`] once changes stop arriving.
    pub fn schedule_config_reload(&self) {
        // SAFETY: the window is alive and belongs to this thread.
        unsafe { SetTimer(Some(self.0), CONFIG_TIMER, CONFIG_SETTLE_MS, None) };
    }

    /// Raises [`Event::CheckWindows`] over and over until turned off.
    pub fn repeat_checks(&self, every_ms: Option<u32>) {
        // SAFETY: the window is alive and belongs to this thread.
        unsafe {
            match every_ms {
                Some(every_ms) => {
                    SetTimer(Some(self.0), CHECK_TIMER, every_ms, None);
                }
                // Turning it off when it was never on is reported as an error.
                None => {
                    let _ = KillTimer(Some(self.0), CHECK_TIMER);
                }
            }
        }
    }
}

impl Drop for EventWindow {
    fn drop(&mut self) {
        // SAFETY: created by this thread and destroyed once.
        let _ = unsafe { DestroyWindow(self.0) };
    }
}

/// For callbacks that Windows runs while messages are pumped.
pub fn push(event: Event) {
    EVENTS.with_borrow_mut(|events| events.push_back(event));
}

pub fn next_event() -> Option<Event> {
    EVENTS.with_borrow_mut(VecDeque::pop_front)
}

/// Dispatches every waiting message, which may queue events.
pub fn pump_messages() {
    let mut message = MSG::default();
    // SAFETY: `message` is valid for writes.
    unsafe {
        while PeekMessageW(&mut message, None, 0, 0, PM_REMOVE).as_bool() {
            DispatchMessageW(&message);
        }
    }
}

fn taskbar_created_message() -> u32 {
    static MESSAGE: OnceLock<u32> = OnceLock::new();
    // SAFETY: static string.
    *MESSAGE.get_or_init(|| unsafe { RegisterWindowMessageW(w!("TaskbarCreated")) })
}

unsafe extern "system" fn window_procedure(
    window: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if let Some(event) = translate(window, message, wparam, lparam) {
        push(event);
    }
    if message == WM_CLOSE {
        // The app destroys the window itself, after leaving an open menu.
        // SAFETY: no arguments.
        let _ = unsafe { EndMenu() };
        return LRESULT(0);
    }
    // SAFETY: forwards the arguments Windows passed in. WM_INPUT needs this too.
    unsafe { DefWindowProcW(window, message, wparam, lparam) }
}

fn translate(window: HWND, message: u32, wparam: WPARAM, lparam: LPARAM) -> Option<Event> {
    match message {
        WM_INPUT => {
            let input = raw_input::read(HRAWINPUT(lparam.0 as _))?;
            // SAFETY: no arguments.
            let at_ms = unsafe { GetTickCount64() };
            Some(Event::Input { input, at_ms })
        }
        WM_HOTKEY => hotkeys::action(wparam.0).map(Event::Shortcut),
        WM_CLOSE => Some(Event::ExitRequested),
        WM_TIMER if wparam.0 == CONFIG_TIMER => {
            // SAFETY: the timer belongs to this window.
            let _ = unsafe { KillTimer(Some(window), CONFIG_TIMER) };
            Some(Event::ConfigChanged)
        }
        WM_TIMER if wparam.0 == CHECK_TIMER => Some(Event::CheckWindows),
        WM_TRAY => match low_word(lparam.0 as usize) {
            NIN_SELECT | NIN_KEYSELECT => Some(Event::TrayActivated),
            WM_CONTEXTMENU => Some(Event::TrayMenu {
                at: POINT {
                    x: signed(low_word(wparam.0)),
                    y: signed(low_word(wparam.0 >> 16)),
                },
            }),
            _ => None,
        },
        // What changed is not read from the message, since any program may send it.
        WM_SETTINGCHANGE | WM_SYSCOLORCHANGE | WM_DPICHANGED => Some(Event::AppearanceChanged),
        WM_DISPLAYCHANGE => Some(Event::DisplaysChanged),
        _ if message == taskbar_created_message() => Some(Event::TaskbarCreated),
        _ => None,
    }
}

fn low_word(value: usize) -> u32 {
    (value & 0xFFFF) as u32
}

/// Screen coordinates are negative on monitors left of or above the main one.
fn signed(word: u32) -> i32 {
    i32::from(word as u16 as i16)
}
