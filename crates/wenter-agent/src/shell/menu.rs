use wenter_core::{config::ModeChoice, text::TrayText};
use windows::{
    Win32::{
        Foundation::{HWND, POINT},
        System::LibraryLoader::{GetProcAddress, LOAD_LIBRARY_SEARCH_SYSTEM32, LoadLibraryExW},
        UI::WindowsAndMessaging::*,
    },
    core::{HSTRING, Owned, PCSTR, Result, w},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(usize)]
pub enum Command {
    TogglePause = 1,
    OpenSettings,
    Exit,
}

impl Command {
    fn from_id(id: i32) -> Option<Self> {
        [Self::TogglePause, Self::OpenSettings, Self::Exit]
            .into_iter()
            .find(|command| *command as i32 == id)
    }
}

/// Shows the tray menu and waits for a choice.
pub fn show(window: HWND, at: POINT, paused: bool, text: &TrayText) -> Result<Option<Command>> {
    // SAFETY: the menu is owned here and copies the strings.
    unsafe {
        let menu = Owned::new(CreatePopupMenu()?);
        let pause = if paused { text.resume } else { text.pause };
        let add = |command: Command, label: &str| {
            AppendMenuW(*menu, MF_STRING, command as usize, &HSTRING::from(label))
        };
        add(Command::TogglePause, pause)?;
        add(Command::OpenSettings, text.settings)?;
        AppendMenuW(*menu, MF_SEPARATOR, 0, None)?;
        add(Command::Exit, text.exit)?;
        // Without focus, the menu would stay open when you click elsewhere.
        let _ = SetForegroundWindow(window);
        let chosen = TrackPopupMenuEx(
            *menu,
            (TPM_RETURNCMD | TPM_NONOTIFY | TPM_RIGHTBUTTON).0,
            at.x,
            at.y,
            window,
            None,
        );
        Ok(Command::from_id(chosen.0))
    }
}

/// Makes menus light or dark. Windows has no documented way to do this, so it
/// looks up private functions and leaves the menu alone if they are missing.
pub fn set_mode(mode: ModeChoice) {
    const SET_PREFERRED_APP_MODE: usize = 135;
    const FLUSH_MENU_THEMES: usize = 136;
    type SetPreferredAppMode = unsafe extern "system" fn(i32) -> i32;
    type FlushMenuThemes = unsafe extern "system" fn();
    let mode = match mode {
        ModeChoice::System => 1,
        ModeChoice::Dark => 2,
        ModeChoice::Light => 3,
    };
    // SAFETY: these ordinals have had these signatures since Windows 10 1903,
    // and the app only supports Windows 11. The library stays loaded.
    unsafe {
        let Ok(theme) = LoadLibraryExW(w!("uxtheme.dll"), None, LOAD_LIBRARY_SEARCH_SYSTEM32)
        else {
            return;
        };
        let find = |ordinal: usize| GetProcAddress(theme, PCSTR(ordinal as *const u8));
        if let (Some(set_mode), Some(flush)) =
            (find(SET_PREFERRED_APP_MODE), find(FLUSH_MENU_THEMES))
        {
            let set_mode: SetPreferredAppMode = std::mem::transmute(set_mode);
            let flush: FlushMenuThemes = std::mem::transmute(flush);
            set_mode(mode);
            // Menus keep the look they were first shown with otherwise.
            flush();
        }
    }
}
