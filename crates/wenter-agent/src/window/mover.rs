//! Puts a window at an exact place.

use std::mem::size_of;

use wenter_core::{
    geometry::{Extent, Rect},
    history::Placement,
};
use wenter_windows::{Monitor, Target};
use windows::{
    Win32::{
        Foundation::{E_FAIL, RECT},
        UI::WindowsAndMessaging::*,
    },
    core::Result,
};

/// Moves a window that isn't maximized. Returns the outer rectangle it ended
/// up with, since apps can refuse a size.
pub fn move_to(target: Target, outer: Rect) -> Result<Rect> {
    let Extent { width, height } = outer.extent();
    // SAFETY: a stale handle is reported as an error.
    unsafe {
        SetWindowPos(
            target.handle(),
            None,
            outer.left,
            outer.top,
            width,
            height,
            SWP_NOZORDER | SWP_NOACTIVATE | SWP_NOOWNERZORDER,
        )?;
    }
    Ok(target.outer_rect().unwrap_or(outer))
}

/// Takes a window out of its maximized state and straight to `outer`.
pub fn unmaximize_to(target: Target, outer: Rect) -> Result<()> {
    set_placement(target, outer, SW_SHOWNORMAL)
}

pub fn maximize(target: Target) {
    // SAFETY: a stale handle does nothing.
    let _ = unsafe { ShowWindow(target.handle(), SW_MAXIMIZE) };
}

/// Puts a window back where it once was.
pub fn put_back(target: Target, place: Placement) -> Result<()> {
    if place.maximized {
        // It maximizes on the monitor it is on.
        if Monitor::showing(place.rect) != target.monitor() {
            unmaximize_to(target, place.rect)?;
        }
        return set_placement(target, place.rect, SW_SHOWMAXIMIZED);
    }
    if target.is_maximized() {
        unmaximize_to(target, place.rect)?;
    }
    if move_to(target, place.rect)? != place.rect {
        // Apps resize themselves when they reach a monitor with another scale.
        move_to(target, place.rect)?;
    }
    Ok(())
}

fn set_placement(target: Target, outer: Rect, show: SHOW_WINDOW_CMD) -> Result<()> {
    let monitor = Monitor::showing(outer)
        .or_else(|| target.monitor())
        .ok_or(E_FAIL)?;
    let (x, y) = monitor.workspace_origin();
    let place = outer.offset(-x, -y);
    let placement = WINDOWPLACEMENT {
        length: size_of::<WINDOWPLACEMENT>() as u32,
        showCmd: show.0 as u32,
        rcNormalPosition: RECT {
            left: place.left,
            top: place.top,
            right: place.right,
            bottom: place.bottom,
        },
        ..Default::default()
    };
    // SAFETY: `placement` is complete and has its size set. A stale handle is
    // reported as an error.
    unsafe { SetWindowPlacement(target.handle(), &placement) }
}
