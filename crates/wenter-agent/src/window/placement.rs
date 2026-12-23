//! Moves and resizes a window so that its visible edges are centered.

use wenter_core::{
    config::Size,
    cycle::Cycle,
    geometry::{Extent, Insets, Rect},
};
use windows::{
    Win32::{
        Foundation::{E_FAIL, HWND},
        UI::WindowsAndMessaging::*,
    },
    core::Result,
};

use super::target::Target;

/// Centers the window, choosing its size from the presets when it can resize.
pub fn center(target: Target, size: &Size, cycle: &mut Cycle) -> Result<()> {
    if target.is_maximized() {
        restore(target.handle());
        cycle.reset();
    }
    let outer = target.outer_rect().ok_or(E_FAIL)?;
    let visible = target.visible_rect().unwrap_or(outer);
    let work = target.monitor().ok_or(E_FAIL)?.work;
    let insets = Insets::between(outer, visible);

    let resizable = target.is_resizable() || (size.force_non_resizable && !target.is_settings());
    if !(size.resize && resizable) {
        return place(target, work, visible.extent(), insets).map(drop);
    }

    let index = cycle.next(target.id(), outer, size.presets.len());
    let Some(preset) = size.presets.get(index) else {
        return Ok(());
    };
    let wanted = work.extent().scale(*preset);
    let mut result = place(target, work, wanted, insets)?;
    // Apps can enforce a minimum or rounded size. Center what we really got.
    let actual = target.visible_rect().unwrap_or(result).extent();
    if actual != wanted {
        result = place(target, work, actual, insets)?;
    }
    cycle.record(target.id(), result, index);
    Ok(())
}

/// Returns the outer rectangle the window ended up with.
fn place(target: Target, work: Rect, visible: Extent, insets: Insets) -> Result<Rect> {
    let outer = work.center(visible).expand(insets);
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

fn restore(window: HWND) {
    // SAFETY: a stale handle does nothing.
    let _ = unsafe { ShowWindow(window, SW_RESTORE) };
}
