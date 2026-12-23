use windows::{
    Win32::{
        Foundation::{ERROR_ALREADY_EXISTS, GetLastError, HANDLE},
        System::Threading::CreateMutexW,
    },
    core::{HSTRING, Owned, Result},
};

/// Held for as long as this process is the only one of its kind.
pub struct Lock(#[allow(dead_code)] Owned<HANDLE>);

impl Lock {
    /// Returns `None` when another process holds it.
    pub fn acquire(name: &str) -> Result<Option<Self>> {
        // SAFETY: the name outlives the call, and the new handle is owned here only.
        unsafe {
            let handle = CreateMutexW(None, false, &HSTRING::from(name))?;
            let already_held = GetLastError() == ERROR_ALREADY_EXISTS;
            let handle = Owned::new(handle);
            Ok((!already_held).then_some(Self(handle)))
        }
    }
}
