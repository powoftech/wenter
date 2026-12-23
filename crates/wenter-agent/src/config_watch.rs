use std::path::Path;

use windows::{
    Win32::{
        Foundation::{HANDLE, WAIT_OBJECT_0},
        Storage::FileSystem::{
            FILE_NOTIFY_CHANGE_FILE_NAME, FILE_NOTIFY_CHANGE_LAST_WRITE,
            FindCloseChangeNotification, FindFirstChangeNotificationW, FindNextChangeNotification,
        },
        System::Threading::INFINITE,
        UI::WindowsAndMessaging::{MWMO_INPUTAVAILABLE, MsgWaitForMultipleObjectsEx, QS_ALLINPUT},
    },
    core::{HSTRING, Result},
};

pub enum Wake {
    Message,
    FolderChanged,
}

/// Watches the folder rather than the file, because saving replaces the file.
pub struct ConfigWatch(HANDLE);

impl ConfigWatch {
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

    /// Sleeps until there is a message to pump or the folder changes.
    pub fn wait(&self) -> Result<Wake> {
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

impl Drop for ConfigWatch {
    fn drop(&mut self) {
        // SAFETY: opened by `new` and closed once.
        let _ = unsafe { FindCloseChangeNotification(self.0) };
    }
}
