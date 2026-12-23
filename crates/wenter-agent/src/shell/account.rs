//! Who runs this process and who is signed in, as security identifiers. They
//! differ when another account approved the administrator prompt.

use windows::{
    Win32::{
        Foundation::{HANDLE, HLOCAL, LocalFree},
        Security::{
            Authorization::ConvertSidToStringSidW, GetTokenInformation, LookupAccountNameW, PSID,
            SID_NAME_USE, TOKEN_QUERY, TOKEN_USER, TokenUser,
        },
        System::{
            RemoteDesktop::{
                WTS_CURRENT_SESSION, WTS_INFO_CLASS, WTSDomainName, WTSFreeMemory,
                WTSQuerySessionInformationW, WTSUserName,
            },
            Threading::{GetCurrentProcess, OpenProcessToken},
        },
    },
    core::{HSTRING, Owned, PCWSTR, PWSTR, Result},
};

pub fn current_user() -> Result<String> {
    // SAFETY: the buffer is aligned for TOKEN_USER and as large as Windows asks.
    unsafe {
        let mut token = HANDLE::default();
        OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token)?;
        let token = Owned::new(token);
        let mut size = 0;
        let _ = GetTokenInformation(*token, TokenUser, None, 0, &mut size);
        let mut buffer = aligned_buffer(size);
        GetTokenInformation(
            *token,
            TokenUser,
            Some(buffer.as_mut_ptr().cast()),
            size,
            &mut size,
        )?;
        let user = &*buffer.as_ptr().cast::<TOKEN_USER>();
        to_text(user.User.Sid)
    }
}

/// Returns `None` when nobody is signed in to this session, as when a service
/// installs Wenter.
pub fn session_user() -> Result<Option<String>> {
    let name = session_text(WTSUserName)?;
    if name.is_empty() {
        return Ok(None);
    }
    let account = HSTRING::from(format!("{}\\{name}", session_text(WTSDomainName)?));
    let mut kind = SID_NAME_USE::default();
    let (mut size, mut domain_length) = (0, 0);
    // SAFETY: the first call only asks for the sizes the second one uses.
    unsafe {
        let _ = LookupAccountNameW(
            PCWSTR::null(),
            &account,
            None,
            &mut size,
            None,
            &mut domain_length,
            &mut kind,
        );
        let mut buffer = aligned_buffer(size);
        let mut domain = vec![0; domain_length as usize];
        let sid = PSID(buffer.as_mut_ptr().cast());
        LookupAccountNameW(
            PCWSTR::null(),
            &account,
            Some(sid),
            &mut size,
            Some(PWSTR(domain.as_mut_ptr())),
            &mut domain_length,
            &mut kind,
        )?;
        to_text(sid).map(Some)
    }
}

fn session_text(kind: WTS_INFO_CLASS) -> Result<String> {
    let mut text = PWSTR::null();
    // SAFETY: Windows allocates the text, which is copied before it is freed.
    unsafe {
        WTSQuerySessionInformationW(None, WTS_CURRENT_SESSION, kind, &mut text, &mut 0)?;
        let copy = String::from_utf16_lossy(text.as_wide());
        WTSFreeMemory(text.0.cast());
        Ok(copy)
    }
}

/// SAFETY: `sid` has to be valid.
unsafe fn to_text(sid: PSID) -> Result<String> {
    let mut text = PWSTR::null();
    // SAFETY: Windows allocates the text, which is copied before it is freed.
    unsafe {
        ConvertSidToStringSidW(sid, &mut text)?;
        let copy = String::from_utf16_lossy(text.as_wide());
        LocalFree(Some(HLOCAL(text.0.cast())));
        Ok(copy)
    }
}

fn aligned_buffer(bytes: u32) -> Vec<u64> {
    vec![0; (bytes as usize).div_ceil(size_of::<u64>())]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_signed_in_user_is_found_the_same_way_as_the_current_one() {
        // Nobody is signed in where tests run as a service.
        if let Some(user) = session_user().unwrap() {
            assert_eq!(user, current_user().unwrap());
        }
    }
}
