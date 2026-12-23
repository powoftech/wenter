//! Places real windows on the real desktop, without taking focus.

use std::{
    cell::{Cell, RefCell},
    sync::{Once, mpsc},
    thread,
    time::Duration,
};

use wenter_core::{
    config::{AppRule, AppSize, Config, ModeChoice, Preset, Size},
    geometry::{Extent, Rect},
    history::History,
};
use wenter_windows::Target;
use windows::{
    Win32::{
        Foundation::{HWND, LPARAM, LRESULT, POINT, WPARAM},
        System::{LibraryLoader::GetModuleHandleW, Threading::GetCurrentThreadId},
        UI::{
            HiDpi::{DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetThreadDpiAwarenessContext},
            WindowsAndMessaging::*,
        },
    },
    core::w,
};

use crate::{event_window::pump_messages, shell::size_label};

use super::{
    new_windows::{CHECK_MS, NewWindows},
    placement,
};

/// Fits on small screens, such as those of build servers.
const MINIMUM: i32 = 500;

thread_local! {
    /// Smallest width and height of this test's window.
    static SMALLEST: Cell<i32> = const { Cell::new(0) };
    /// Every place this test's windows have been.
    static PLACES: RefCell<Vec<Rect>> = const { RefCell::new(Vec::new()) };
}

struct TestWindow(HWND);

impl TestWindow {
    fn new(style: WINDOW_STYLE) -> Self {
        Self::with_owner(style, None)
    }

    fn with_owner(style: WINDOW_STYLE, owner: Option<HWND>) -> Self {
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
                owner,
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
        Target::root_of(self.0).unwrap()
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
    if message == WM_WINDOWPOSCHANGED {
        let rect = Target::root_of(window).and_then(Target::outer_rect);
        PLACES.with_borrow_mut(|places| places.extend(rect));
    }
    // SAFETY: forwards the arguments Windows passed in.
    unsafe { DefWindowProcW(window, message, wparam, lparam) }
}

fn presets(percents: &[u8]) -> Size {
    Size {
        presets: percents
            .iter()
            .map(|p| Preset::percent((*p).into(), (*p).into()))
            .collect(),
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
    let (size, mut history) = (presets(&[90, 75]), History::default());
    for percent in [90, 75, 90] {
        placement::center(target, &size, &mut history).unwrap();
        let expected = Preset::percent(percent, percent).extent(work);
        assert_eq!(assert_centered(target), expected, "{percent}%");
    }
}

#[test]
fn pixel_sizes_are_exact_and_fit_on_the_screen() {
    let window = TestWindow::new(WS_OVERLAPPEDWINDOW);
    let target = window.target();
    let work = target.monitor().unwrap().work.extent();
    let size = Size {
        presets: vec![Preset::pixels(640, 480), Preset::pixels(8000, 8000)],
        ..Size::default()
    };
    let mut history = History::default();
    let used = placement::center(target, &size, &mut history).unwrap();
    assert_eq!(used, Some(Preset::pixels(640, 480)));
    let expected = Extent {
        width: 640,
        height: 480,
    };
    assert_eq!(assert_centered(target), expected);
    placement::center(target, &size, &mut history).unwrap();
    assert_eq!(assert_centered(target), work);
}

#[test]
fn windows_follow_the_rule_for_their_app() {
    let window = TestWindow::new(WS_OVERLAPPEDWINDOW);
    let target = window.target();
    let work = target.monitor().unwrap().work.extent();
    let mut rule = AppRule::new(target.app().unwrap(), None);
    rule.size = AppSize::Own;
    rule.presets = vec![Preset::percent(50, 40)];
    let mut config = Config::default();
    config.apps.push(rule);
    let center = |config: &Config| {
        let size = config.size_for(config.app(&target.app().unwrap()));
        placement::center(target, &size, &mut History::default()).unwrap();
        assert_centered(target)
    };
    let own = Preset::percent(50, 40).extent(work);
    assert_eq!(center(&config), own);
    config.apps[0].size = AppSize::Keep;
    assert_eq!(center(&config), own, "it keeps what it has");
    config.apps[0].size = AppSize::Shared;
    assert_eq!(center(&config), Preset::percent(90, 90).extent(work));
}

#[test]
fn maximized_windows_are_restored_to_the_first_preset() {
    let window = TestWindow::new(WS_OVERLAPPEDWINDOW);
    let target = window.target();
    let (size, mut history) = (presets(&[90, 75]), History::default());
    placement::center(target, &size, &mut history).unwrap();
    // SAFETY: created on this thread.
    let _ = unsafe { ShowWindow(window.0, SW_MAXIMIZE) };
    assert!(target.is_maximized());
    placement::center(target, &size, &mut history).unwrap();
    assert!(!target.is_maximized());
    let work = target.monitor().unwrap().work.extent();
    assert_eq!(
        assert_centered(target),
        Preset::percent(90, 90).extent(work)
    );
}

#[test]
fn fixed_size_windows_keep_their_size_unless_forced() {
    let window = TestWindow::new(WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU);
    let target = window.target();
    let (mut size, mut history) = (presets(&[90]), History::default());
    let before = target.visible_rect().unwrap().extent();
    placement::center(target, &size, &mut history).unwrap();
    assert_eq!(assert_centered(target), before);

    size.force_non_resizable = true;
    placement::center(target, &size, &mut history).unwrap();
    assert_ne!(assert_centered(target), before);
}

#[test]
fn minimum_sizes_stay_centered_and_still_cycle() {
    SMALLEST.set(MINIMUM);
    let window = TestWindow::new(WS_OVERLAPPEDWINDOW);
    let target = window.target();
    let size = Size {
        // Smaller than the minimum on every screen, unlike a percentage.
        presets: vec![Preset::pixels(200, 200), Preset::percent(90, 90)],
        ..Size::default()
    };
    let mut history = History::default();
    placement::center(target, &size, &mut history).unwrap();
    let small: Rect = target.outer_rect().unwrap();
    assert_eq!(small.extent().width, MINIMUM);
    assert_centered(target);
    placement::center(target, &size, &mut history).unwrap();
    assert!(assert_centered(target).width > MINIMUM);
}

fn maximize(window: &TestWindow) {
    // SAFETY: created on this thread.
    let _ = unsafe { ShowWindow(window.0, SW_MAXIMIZE) };
    assert!(window.target().is_maximized());
}

#[test]
fn maximized_windows_go_straight_to_the_center() {
    let window = TestWindow::new(WS_OVERLAPPEDWINDOW);
    let target = window.target();
    let old = target.outer_rect().unwrap();
    maximize(&window);
    PLACES.take();
    placement::center(target, &presets(&[50]), &mut History::default()).unwrap();
    let last = target.outer_rect().unwrap();
    let places = PLACES.take();
    assert!(
        !places.contains(&old),
        "it went back to its old place first"
    );
    // Up to one invisible border away from the end.
    assert!(
        places.iter().all(|place| place.is_near(last, 40)),
        "{places:?} are not all close to {last:?}"
    );
}

#[test]
fn maximized_windows_keep_the_size_they_return_to() {
    let window = TestWindow::new(WS_OVERLAPPEDWINDOW);
    let target = window.target();
    let before = target.outer_rect().unwrap().extent();
    maximize(&window);
    let size = Size {
        resize: false,
        ..Size::default()
    };
    placement::center(target, &size, &mut History::default()).unwrap();
    assert_centered(target);
    assert_eq!(target.outer_rect().unwrap().extent(), before);
}

#[test]
fn undo_returns_to_the_exact_old_place() {
    let window = TestWindow::new(WS_OVERLAPPEDWINDOW);
    let target = window.target();
    let before = target.outer_rect();
    let (size, mut history) = (presets(&[90, 75, 60]), History::default());
    placement::undo(target, &mut history).unwrap();
    assert_eq!(target.outer_rect(), before, "nothing to undo");
    for _ in 0..2 {
        placement::center(target, &size, &mut history).unwrap();
    }
    placement::undo(target, &mut history).unwrap();
    assert_eq!(target.outer_rect(), before);
    placement::center(target, &size, &mut history).unwrap();
    let work = target.monitor().unwrap().work.extent();
    assert_eq!(
        assert_centered(target),
        Preset::percent(90, 90).extent(work)
    );
}

#[test]
fn undo_maximizes_again_and_keeps_the_place_below() {
    let window = TestWindow::new(WS_OVERLAPPEDWINDOW);
    let target = window.target();
    maximize(&window);
    let before = target.placement();
    let mut history = History::default();
    placement::center(target, &presets(&[50]), &mut history).unwrap();
    assert!(!target.is_maximized());
    placement::undo(target, &mut history).unwrap();
    assert!(target.is_maximized());
    assert_eq!(target.placement(), before);
}

#[test]
fn undo_works_after_someone_maximized_a_centered_window() {
    let window = TestWindow::new(WS_OVERLAPPEDWINDOW);
    let target = window.target();
    let before = target.placement();
    let mut history = History::default();
    placement::center(target, &presets(&[50]), &mut history).unwrap();
    maximize(&window);
    placement::undo(target, &mut history).unwrap();
    assert_eq!(target.placement(), before);
}

#[test]
fn a_single_monitor_leaves_windows_alone() {
    if wenter_windows::Monitor::count() != 1 {
        return;
    }
    let window = TestWindow::new(WS_OVERLAPPEDWINDOW);
    let before = window.target().outer_rect();
    let mut history = History::default();
    placement::move_to_next_monitor(window.target(), &Size::default(), &mut history).unwrap();
    assert_eq!(window.target().outer_rect(), before);
}

#[test]
fn a_busy_window_is_noticed_quickly() {
    let (send, receive) = mpsc::channel();
    let (finish, wait) = mpsc::channel::<()>();
    let busy = thread::spawn(move || {
        let window = TestWindow::new(WS_OVERLAPPEDWINDOW);
        send.send(window.0.0 as isize).unwrap();
        // Doesn't handle messages meanwhile.
        let _ = wait.recv();
    });
    let window = HWND(receive.recv().unwrap() as _);
    let clock = std::time::Instant::now();
    assert!(!Target::root_of(window).unwrap().responds());
    assert!(clock.elapsed() < Duration::from_secs(1));
    finish.send(()).unwrap();
    busy.join().unwrap();
    assert!(TestWindow::new(WS_OVERLAPPEDWINDOW).target().responds());
}

/// Lets new windows settle, as the agent's timer does. Returns those to center.
fn settle(new_windows: &mut NewWindows, dialogs: bool) -> Vec<Target> {
    let mut ready = Vec::new();
    while new_windows.is_waiting() {
        thread::sleep(Duration::from_millis(CHECK_MS.into()));
        ready.extend(new_windows.check(dialogs));
    }
    ready
}

#[test]
fn only_windows_opened_later_are_new_and_only_once() {
    let old = TestWindow::new(WS_OVERLAPPEDWINDOW);
    let mut new_windows = NewWindows::starting_now();
    let new = TestWindow::new(WS_OVERLAPPEDWINDOW);
    assert!(!new_windows.on_foreground(old.target()));
    assert!(new_windows.on_foreground(new.target()));
    assert!(!new_windows.on_foreground(new.target()));
    assert_eq!(settle(&mut new_windows, false), [new.target()]);
    assert!(!new_windows.on_foreground(new.target()));
}

#[test]
fn windows_that_would_be_disturbed_are_left_alone() {
    let mut new_windows = NewWindows::starting_now();
    let main = TestWindow::new(WS_OVERLAPPEDWINDOW);
    let maximized = TestWindow::new(WS_OVERLAPPEDWINDOW);
    maximize(&maximized);
    let popup = TestWindow::new(WS_POPUP);
    let dialog = TestWindow::with_owner(WS_POPUP | WS_CAPTION, Some(main.0));
    let closed = TestWindow::new(WS_OVERLAPPEDWINDOW);
    for window in [&main, &maximized, &popup, &dialog, &closed] {
        assert!(new_windows.on_foreground(window.target()));
    }
    drop(closed);
    assert_eq!(settle(&mut new_windows, false), [main.target()]);

    let mut with_dialogs = NewWindows::starting_now();
    let dialog = TestWindow::with_owner(WS_POPUP | WS_CAPTION, Some(main.0));
    with_dialogs.on_foreground(dialog.target());
    assert_eq!(settle(&mut with_dialogs, true), [dialog.target()]);
}

#[test]
fn a_window_that_is_still_moving_is_waited_for() {
    let mut new_windows = NewWindows::starting_now();
    let window = TestWindow::new(WS_OVERLAPPEDWINDOW);
    new_windows.on_foreground(window.target());
    for step in 0..4 {
        // SAFETY: created on this thread.
        unsafe { MoveWindow(window.0, 50 + 10 * step, 50, 400, 300, false).unwrap() };
        assert!(new_windows.check(false).is_empty(), "step {step}");
    }
    assert_eq!(settle(&mut new_windows, false), [window.target()]);
}

/// The size labels of this thread.
fn labels() -> Vec<Target> {
    let class = w!("wenter-size-label");
    let mut found = Vec::new();
    let mut last = None;
    // SAFETY: static string. Handles only get compared.
    while let Ok(label) = unsafe { FindWindowExW(None, last, class, None) } {
        last = Some(label);
        if unsafe { GetWindowThreadProcessId(label, None) == GetCurrentThreadId() } {
            found.extend(Target::root_of(label));
        }
    }
    found
}

#[test]
fn the_size_label_shows_once_without_focus_and_goes_away() {
    let window = TestWindow::new(WS_OVERLAPPEDWINDOW);
    let target = window.target();
    // SAFETY: no pointers involved.
    let focus = || unsafe { GetForegroundWindow() };
    size_label::show("75%", target, ModeChoice::Dark).unwrap();
    size_label::show("1280 × 720", target, ModeChoice::Light).unwrap();
    pump_messages();
    let [label] = labels()[..] else {
        panic!("there is not exactly one label");
    };
    assert!(label.is_visible());
    assert_ne!(focus(), label.handle());
    let place = label.outer_rect().unwrap();
    let over = target.visible_rect().unwrap();
    assert!(place.is_near(over.center(place.extent()), 1));
    thread::sleep(Duration::from_millis(1100));
    pump_messages();
    assert!(labels().is_empty());
}
