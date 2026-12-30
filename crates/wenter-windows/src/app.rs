//! Which app a window belongs to.

use std::path::Path;

use wenter_core::config::{AppLocation, AppName};
use windows::{
    Win32::{
        Foundation::{ERROR_SUCCESS, HANDLE, HWND},
        Storage::Packaging::Appx::{
            APPLICATION_USER_MODEL_ID_MAX_LENGTH, GetApplicationUserModelId,
        },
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

/// An app that has a window on some desktop.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpenApp {
    pub name: AppName,
    pub location: Option<AppLocation>,
}

/// Apps with a window you can center, sorted by name. Leaves out this one.
pub fn open_apps() -> Vec<OpenApp> {
    // SAFETY: no arguments.
    let own = unsafe { GetCurrentProcessId() };
    let mut apps: Vec<OpenApp> = Vec::new();
    for target in Target::all() {
        if target.is_app_window()
            && process_of(target.handle()) != own
            && let Some(process) = target.process()
            && let Some(name) = process.name()
            && apps.iter().all(|app| app.name != name)
        {
            let location = process.location();
            apps.push(OpenApp { name, location });
        }
    }
    apps.sort_by_key(|app| app.name.as_str().to_lowercase());
    apps
}

impl Target {
    /// `None` when Windows won't tell, or a Store app is still starting.
    pub fn app(self) -> Option<AppName> {
        self.process()?.name()
    }

    fn process(self) -> Option<Process> {
        let process = Process::open(process_of(self.handle()))?;
        if process.name()? != AppName::new(STORE_APP_FRAME) {
            return Some(process);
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
        Process::open(process_of(content.ok()?))
    }
}

fn process_of(window: HWND) -> u32 {
    let mut process = 0;
    // SAFETY: `process` is valid for writes. A stale handle leaves it at zero.
    unsafe { GetWindowThreadProcessId(window, Some(&mut process)) };
    process
}

/// A running program, opened to ask about it.
struct Process(Owned<HANDLE>);

impl Process {
    fn open(id: u32) -> Option<Self> {
        // SAFETY: the handle is closed when this is dropped.
        unsafe {
            let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, id).ok()?;
            Some(Self(Owned::new(process)))
        }
    }

    fn path(&self) -> Option<String> {
        let mut path = [0; 1024];
        let mut length = path.len() as u32;
        // SAFETY: the buffer length is passed along with it.
        unsafe {
            QueryFullProcessImageNameW(
                *self.0,
                PROCESS_NAME_WIN32,
                PWSTR(path.as_mut_ptr()),
                &mut length,
            )
            .ok()?;
        }
        Some(String::from_utf16_lossy(&path[..length as usize]))
    }

    fn name(&self) -> Option<AppName> {
        let path = self.path()?;
        Some(AppName::new(Path::new(&path).file_name()?.to_str()?))
    }

    fn location(&self) -> Option<AppLocation> {
        self.store_id()
            .and_then(|id| AppLocation::store_app(&id))
            .or_else(|| AppLocation::program(&self.path()?))
    }

    /// `None` for anything but Store apps.
    fn store_id(&self) -> Option<String> {
        let mut id = [0; APPLICATION_USER_MODEL_ID_MAX_LENGTH as usize];
        let mut length = id.len() as u32;
        // SAFETY: the buffer length is passed along with it.
        let found = unsafe {
            GetApplicationUserModelId(*self.0, &mut length, Some(PWSTR(id.as_mut_ptr())))
        };
        // The length includes the zero at the end.
        let id = id.get(..(length as usize).checked_sub(1)?)?;
        (found == ERROR_SUCCESS).then(|| String::from_utf16_lossy(id))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn processes_have_the_name_of_their_file() {
        let own = std::env::current_exe().unwrap();
        let own = AppName::new(own.file_name().unwrap().to_str().unwrap());
        let process = Process::open(std::process::id()).unwrap();
        assert_eq!(process.name(), Some(own.clone()));
        assert_eq!(process.store_id(), None);
        let path = std::env::current_exe().unwrap();
        assert_eq!(process.location().unwrap().as_str(), path.to_str().unwrap());
        assert!(Process::open(0).is_none());
        assert!(open_apps().iter().all(|app| app.name != own));
    }

    /// Shows what the settings window would offer. Depends on what is open.
    #[test]
    #[ignore = "only for looking at"]
    fn list_open_apps() {
        let lookup = crate::AppLookup::new().unwrap();
        for app in open_apps() {
            let info = app.location.as_ref().and_then(|place| lookup.get(place));
            let icon = info.as_ref().is_some_and(|info| info.icon.is_some());
            println!(
                "{} | {:?} | icon {icon}",
                app.name,
                info.and_then(|info| info.name)
            );
        }
    }
}
