//! The name and icon of an app, as Windows shows them.

use std::{marker::PhantomData, mem::size_of};

use wenter_core::config::AppLocation;
use windows::{
    Win32::{
        Foundation::{PROPERTYKEY, SIZE},
        Graphics::Gdi::{
            BI_RGB, BITMAP, BITMAPINFO, BITMAPINFOHEADER, DIB_RGB_COLORS, GetDC, GetDIBits,
            GetObjectW, HBITMAP, ReleaseDC,
        },
        Storage::FileSystem::GetDriveTypeW,
        System::Com::{
            COINIT_APARTMENTTHREADED, COINIT_DISABLE_OLE1DDE, CoInitializeEx, CoTaskMemFree,
            CoUninitialize,
        },
        UI::Shell::{
            IShellItem2, IShellItemImageFactory, SHCreateItemFromParsingName, SIGDN_NORMALDISPLAY,
            SIIGBF_ICONONLY,
        },
    },
    core::{GUID, HSTRING, Interface, Owned, PWSTR, Result},
};

/// Sharp at twice the normal scale.
const ICON_SIZE: i32 = 64;
const DRIVE_REMOTE: u32 = 4;
/// What a program calls itself, such as "Google Chrome".
const FILE_DESCRIPTION: PROPERTYKEY = PROPERTYKEY {
    fmtid: GUID::from_u128(0x0CEF7D53_FA64_11D1_A203_0000F81FEDEE),
    pid: 3,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppInfo {
    pub name: Option<String>,
    pub icon: Option<AppIcon>,
}

/// Rows from top to bottom, four bytes per pixel: blue, green, red and alpha.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppIcon {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
}

/// Looks up apps. This can take a while, so use it on a thread of its own.
pub struct AppLookup {
    /// COM belongs to the thread that asked for it.
    _this_thread: PhantomData<*const ()>,
}

impl AppLookup {
    pub fn new() -> Result<Self> {
        // SAFETY: undone when this is dropped, on the same thread.
        unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE).ok()? };
        Ok(Self {
            _this_thread: PhantomData,
        })
    }

    /// `None` when there is no such app, or it is on another PC.
    pub fn get(&self, location: &AppLocation) -> Option<AppInfo> {
        if location.drive().is_some_and(is_remote) {
            return None;
        }
        // SAFETY: the string outlives the call.
        let item: IShellItem2 =
            unsafe { SHCreateItemFromParsingName(&HSTRING::from(location.as_str()), None) }.ok()?;
        Some(AppInfo {
            name: name(&item, location),
            icon: icon(&item).ok(),
        })
    }
}

impl Drop for AppLookup {
    fn drop(&mut self) {
        // SAFETY: matches the call in `new`.
        unsafe { CoUninitialize() };
    }
}

fn is_remote(drive: char) -> bool {
    // SAFETY: the string outlives the call.
    unsafe { GetDriveTypeW(&HSTRING::from(format!("{drive}:\\"))) == DRIVE_REMOTE }
}

fn name(item: &IShellItem2, location: &AppLocation) -> Option<String> {
    // SAFETY: the key is static, and `take` frees the strings.
    let name = unsafe {
        if location.drive().is_some() {
            take(item.GetString(&FILE_DESCRIPTION).ok()?)
        } else {
            take(item.GetDisplayName(SIGDN_NORMALDISPLAY).ok()?)
        }
    }?;
    let name = name.trim();
    (!name.is_empty()).then(|| name.to_owned())
}

/// # Safety
/// `text` has to come from COM and not be used afterwards.
unsafe fn take(text: PWSTR) -> Option<String> {
    // SAFETY: see above.
    unsafe {
        let taken = text.to_string().ok();
        CoTaskMemFree(Some(text.0.cast()));
        taken
    }
}

fn icon(item: &IShellItem2) -> Result<AppIcon> {
    let size = SIZE {
        cx: ICON_SIZE,
        cy: ICON_SIZE,
    };
    // SAFETY: the bitmap belongs to the caller, so it is freed here.
    let bitmap = unsafe {
        let factory: IShellItemImageFactory = item.cast()?;
        Owned::new(factory.GetImage(size, SIIGBF_ICONONLY)?)
    };
    let mut icon = read(*bitmap)?;
    fix_alpha(&mut icon.pixels);
    Ok(icon)
}

fn read(bitmap: HBITMAP) -> Result<AppIcon> {
    let mut shape = BITMAP::default();
    // SAFETY: `shape` is valid for writes of its size.
    let known = unsafe {
        GetObjectW(
            bitmap.into(),
            size_of::<BITMAP>() as i32,
            Some((&raw mut shape).cast()),
        )
    };
    let (width, height) = (shape.bmWidth, shape.bmHeight.abs());
    if known == 0 || !(1..=256).contains(&width) || !(1..=256).contains(&height) {
        return Err(windows::Win32::Foundation::E_FAIL.into());
    }
    let mut info = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: width,
            // Negative means that the top row comes first.
            biHeight: -height,
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB.0,
            ..Default::default()
        },
        ..Default::default()
    };
    let mut pixels = vec![0; (width * height * 4) as usize];
    // SAFETY: `pixels` has room for every row that `info` describes.
    let rows = unsafe {
        let screen = GetDC(None);
        let rows = GetDIBits(
            screen,
            bitmap,
            0,
            height as u32,
            Some(pixels.as_mut_ptr().cast()),
            &mut info,
            DIB_RGB_COLORS,
        );
        ReleaseDC(None, screen);
        rows
    };
    if rows != height {
        return Err(windows::Win32::Foundation::E_FAIL.into());
    }
    Ok(AppIcon {
        width: width as u32,
        height: height as u32,
        pixels,
    })
}

/// Windows multiplies colors by their alpha, and old icons have none at all.
fn fix_alpha(pixels: &mut [u8]) {
    let (pixels, _) = pixels.as_chunks_mut::<4>();
    let has_alpha = pixels.iter().any(|pixel| pixel[3] != 0);
    for [blue, green, red, alpha] in pixels {
        if !has_alpha {
            *alpha = u8::MAX;
        } else if *alpha != 0 {
            for color in [blue, green, red] {
                let full = u32::from(*color) * 255 / u32::from(*alpha);
                *color = full.min(255) as u8;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn programs_have_a_name_and_an_icon() {
        let windows = std::env::var("SystemRoot").unwrap();
        let explorer = AppLocation::program(&format!(r"{windows}\explorer.exe")).unwrap();
        let info = AppLookup::new().unwrap().get(&explorer).unwrap();
        assert!(info.name.is_some_and(|name| !name.contains(".exe")));
        let icon = info.icon.unwrap();
        assert_eq!(icon.pixels.len() as u32, icon.width * icon.height * 4);
        assert!(icon.pixels.iter().any(|byte| *byte != 0));
    }

    #[test]
    fn missing_apps_have_nothing() {
        let lookup = AppLookup::new().unwrap();
        let gone = AppLocation::program(r"C:\wenter-is-not-here\app.exe").unwrap();
        assert_eq!(lookup.get(&gone), None);
        let gone = AppLocation::store_app("Wenter.Missing_1234567890abc!App").unwrap();
        assert_eq!(lookup.get(&gone), None);
    }

    #[test]
    fn colors_are_undone_and_old_icons_become_solid() {
        let mut see_through = [64, 0, 128, 128, 0, 0, 0, 0];
        fix_alpha(&mut see_through);
        assert_eq!(see_through, [127, 0, 255, 128, 0, 0, 0, 0]);
        let mut old = [1, 2, 3, 0];
        fix_alpha(&mut old);
        assert_eq!(old, [1, 2, 3, 255]);
    }
}
