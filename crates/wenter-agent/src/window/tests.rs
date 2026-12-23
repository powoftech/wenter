//! Places real windows on the real desktop, without taking focus.

use std::{cell::Cell, sync::Once};

use wenter_core::{
    config::{Preset, Size},
    cycle::Cycle,
    geometry::{Extent, Rect},
};
use windows::{
    Win32::{
        Foundation::{HWND, LPARAM, LRESULT, POINT, WPARAM},
        System::LibraryLoader::GetModuleHandleW,
        UI::{
            HiDpi::{DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetThreadDpiAwarenessContext},
            WindowsAndMessaging::*,
        },
    },
    core::w,
};

use super::{placement, target::Target};

/// Fits on small screens, such as those of build servers.
const MINIMUM: i32 = 500;

thread_local! {
    /// Smallest width and height of this test's window.
    static SMALLEST: Cell<i32> = const { Cell::new(0) };
}

struct TestWindow(HWND);

impl TestWindow {
    fn new(style: WINDOW_STYLE) -> Self {
        static SETUP: Once = Once::new();
        // SAFETY: plain window creation with static strings.
        unsafe {
            // The manifest that does this is only in wenter.exe.
            SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
            let instance = GetModuleHandleW(None).unwrap().into();
            SETUP.call_once(|| {
                RegisterClassW(&WNDCLASSW {
                    lpfnWndProc: Some(procedure),
                    hInstance: instance,
                    lpszClassName: w!("wenter-test"),
                    ..Default::default()
                });
            });
            let window = CreateWindowExW(
                WS_EX_NOACTIVATE,
                w!("wenter-test"),
                w!("wenter test"),
                style,
                40,
                40,
                600,
                550,
                None,
                None,
                Some(instance),
                None,
            )
            .unwrap();
            let _ = ShowWindow(window, SW_SHOWNOACTIVATE);
            Self(window)
        }
    }

    fn target(&self) -> Target {
        Target::from_handle(self.0)
    }
}

impl Drop for TestWindow {
    fn drop(&mut self) {
        // SAFETY: created on this thread.
        unsafe { DestroyWindow(self.0).unwrap() };
    }
}

unsafe extern "system" fn procedure(
    window: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if message == WM_GETMINMAXINFO {
        // SAFETY: Windows passes a valid MINMAXINFO with this message.
        unsafe {
            (*(lparam.0 as *mut MINMAXINFO)).ptMinTrackSize = POINT {
                x: SMALLEST.get(),
                y: SMALLEST.get(),
            }
        };
        return LRESULT(0);
    }
    // SAFETY: forwards the arguments Windows passed in.
    unsafe { DefWindowProcW(window, message, wparam, lparam) }
}

fn presets(percents: &[u8]) -> Size {
    Size {
        presets: percents.iter().map(|p| Preset::new(*p, *p)).collect(),
        ..Size::default()
    }
}

#[track_caller]
fn assert_centered(target: Target) -> Extent {
    let visible = target.visible_rect().unwrap();
    let work = target.monitor().unwrap().work;
    let expected = work.center(visible.extent());
    assert!(visible.is_near(expected, 1), "{visible:?} != {expected:?}");
    visible.extent()
}

#[test]
fn resizable_windows_step_through_presets() {
    let window = TestWindow::new(WS_OVERLAPPEDWINDOW);
    let target = window.target();
    let work = target.monitor().unwrap().work.extent();
    let (size, mut cycle) = (presets(&[90, 75]), Cycle::default());
    for percent in [90, 75, 90] {
        placement::center(target, &size, &mut cycle).unwrap();
        let expected = work.scale(Preset::new(percent, percent));
        assert_eq!(assert_centered(target), expected, "{percent}%");
    }
}

#[test]
fn maximized_windows_are_restored_to_the_first_preset() {
    let window = TestWindow::new(WS_OVERLAPPEDWINDOW);
    let target = window.target();
    let (size, mut cycle) = (presets(&[90, 75]), Cycle::default());
    placement::center(target, &size, &mut cycle).unwrap();
    // SAFETY: created on this thread.
    let _ = unsafe { ShowWindow(window.0, SW_MAXIMIZE) };
    assert!(target.is_maximized());
    placement::center(target, &size, &mut cycle).unwrap();
    assert!(!target.is_maximized());
    let work = target.monitor().unwrap().work.extent();
    assert_eq!(assert_centered(target), work.scale(Preset::new(90, 90)));
}

#[test]
fn fixed_size_windows_keep_their_size_unless_forced() {
    let window = TestWindow::new(WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU);
    let target = window.target();
    let (mut size, mut cycle) = (presets(&[90]), Cycle::default());
    let before = target.visible_rect().unwrap().extent();
    placement::center(target, &size, &mut cycle).unwrap();
    assert_eq!(assert_centered(target), before);

    size.force_non_resizable = true;
    placement::center(target, &size, &mut cycle).unwrap();
    assert_ne!(assert_centered(target), before);
}

#[test]
fn minimum_sizes_stay_centered_and_still_cycle() {
    SMALLEST.set(MINIMUM);
    let window = TestWindow::new(WS_OVERLAPPEDWINDOW);
    let target = window.target();
    let (size, mut cycle) = (presets(&[20, 90]), Cycle::default());
    placement::center(target, &size, &mut cycle).unwrap();
    let small: Rect = target.outer_rect().unwrap();
    assert_eq!(small.extent().width, MINIMUM);
    assert_centered(target);
    placement::center(target, &size, &mut cycle).unwrap();
    assert!(assert_centered(target).width > MINIMUM);
}
