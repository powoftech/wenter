use std::path::Path;

use windows::{
    Win32::{
        Foundation::{HANDLE, WAIT_OBJECT_0},
        Storage::FileSystem::{
            FILE_NOTIFY_CHANGE_FILE_NAME, FILE_NOTIFY_CHANGE_LAST_WRITE,
            FindCloseChangeNotification, FindFirstChangeNotificationW, FindNextChangeNotification,
        },
        System::Threading::{INFINITE, WaitForSingleObject},
        UI::WindowsAndMessaging::{MWMO_INPUTAVAILABLE, MsgWaitForMultipleObjectsEx, QS_ALLINPUT},
    },
    core::{HSTRING, Result},
};

/// What ended a wait.
pub enum Wake {
    Message,
    FolderChanged,
}

/// Notices changes to files in a folder. Saving often replaces a file, so
/// watching just the file would miss it.
pub struct FolderWatch(HANDLE);

impl FolderWatch {
    pub fn new(folder: &Path) -> Result<Self> {
        std::fs::create_dir_all(folder)?;
        // SAFETY: the path outlives the call.
        let handle = unsafe {
            FindFirstChangeNotificationW(
                &HSTRING::from(folder),
                false,
                FILE_NOTIFY_CHANGE_FILE_NAME | FILE_NOTIFY_CHANGE_LAST_WRITE,
            )?
        };
        Ok(Self(handle))
    }

    /// Sleeps until the folder changes.
    pub fn wait(&self) -> Result<()> {
        // SAFETY: the handle stays open for the lifetime of `self`.
        unsafe {
            WaitForSingleObject(self.0, INFINITE);
            FindNextChangeNotification(self.0)
        }
    }

    /// Sleeps until there is a message to pump or the folder changes.
    pub fn wait_with_messages(&self) -> Result<Wake> {
        // SAFETY: the handle stays open for the lifetime of `self`.
        unsafe {
            let woken_by = MsgWaitForMultipleObjectsEx(
                Some(&[self.0]),
                INFINITE,
                QS_ALLINPUT,
                MWMO_INPUTAVAILABLE,
            );
            if woken_by == WAIT_OBJECT_0 {
                FindNextChangeNotification(self.0)?;
                return Ok(Wake::FolderChanged);
            }
        }
        Ok(Wake::Message)
    }
}

impl Drop for FolderWatch {
    fn drop(&mut self) {
        // SAFETY: opened by `new` and closed once.
        let _ = unsafe { FindCloseChangeNotification(self.0) };
    }
}
