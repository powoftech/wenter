//! Which app a window belongs to.

use std::path::Path;

use wenter_core::config::AppName;
use windows::{
    Win32::{
        Foundation::HWND,
        System::Threading::{
            GetCurrentProcessId, OpenProcess, PROCESS_NAME_WIN32,
            PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW,
        },
        UI::WindowsAndMessaging::{FindWindowExW, GetWindowThreadProcessId},
    },
    core::{Owned, PCWSTR, PWSTR, w},
};

use crate::Target;

/// Shows the frame around Store apps, which run in processes of their own.
const STORE_APP_FRAME: &str = "ApplicationFrameHost.exe";

/// Apps with a window you can center, sorted by name. Leaves out this one.
pub fn open_apps() -> Vec<AppName> {
    // SAFETY: no arguments.
    let own = unsafe { GetCurrentProcessId() };
    let mut apps: Vec<AppName> = Vec::new();
    for target in Target::all() {
        if target.is_app_window()
            && process_of(target.handle()) != own
            && let Some(app) = target.app()
            && !apps.contains(&app)
        {
            apps.push(app);
        }
    }
    apps.sort_by_key(|app| app.as_str().to_lowercase());
    apps
}

impl Target {
    /// `None` when Windows won't tell, or a Store app is still starting.
    pub fn app(self) -> Option<AppName> {
        let app = name_of(process_of(self.handle()))?;
        if app != AppName::new(STORE_APP_FRAME) {
            return Some(app);
        }
        // SAFETY: a stale parent makes this fail. The class name is static.
        let content = unsafe {
            FindWindowExW(
                Some(self.handle()),
                None,
                w!("Windows.UI.Core.CoreWindow"),
                PCWSTR::null(),
            )
        };
        name_of(process_of(content.ok()?))
    }
}

fn process_of(window: HWND) -> u32 {
    let mut process = 0;
    // SAFETY: `process` is valid for writes. A stale handle leaves it at zero.
    unsafe { GetWindowThreadProcessId(window, Some(&mut process)) };
    process
}

fn name_of(process: u32) -> Option<AppName> {
    let mut path = [0; 1024];
    let mut length = path.len() as u32;
    // SAFETY: the buffer length is passed along with it.
    unsafe {
        let process =
            Owned::new(OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, process).ok()?);
        QueryFullProcessImageNameW(
            *process,
            PROCESS_NAME_WIN32,
            PWSTR(path.as_mut_ptr()),
            &mut length,
        )
        .ok()?;
    }
    let path = String::from_utf16_lossy(&path[..length as usize]);
    let name = Path::new(&path).file_name()?.to_str()?;
    Some(AppName::new(name))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn processes_have_the_name_of_their_file() {
        let own = std::env::current_exe().unwrap();
        let own = AppName::new(own.file_name().unwrap().to_str().unwrap());
        assert_eq!(name_of(std::process::id()), Some(own.clone()));
        assert_eq!(name_of(0), None);
        assert!(!open_apps().contains(&own));
    }
}
