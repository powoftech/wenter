//! What the shortcuts do to a window. Its visible edges are what gets
//! centered, not the invisible borders around them.

use wenter_core::{
    config::{Preset, Size},
    geometry::{Extent, Insets, Rect, next_monitor},
    history::{History, Placement},
};
use wenter_process::settings_window;
use wenter_windows::{Monitor, Target};
use windows::{Win32::Foundation::E_FAIL, core::Result};

use super::mover;

/// Which of the sizes a window gets.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    /// The one after its current one.
    Next,
    First,
}

/// Centers the window, choosing its size from the presets when it can resize.
/// Returns the one it chose.
pub fn center(
    target: Target,
    size: &Size,
    step: Step,
    history: &mut History,
) -> Result<Option<Preset>> {
    let before = target.placement().ok_or(E_FAIL)?;
    let work = target.monitor().ok_or(E_FAIL)?.work;
    let index = can_resize(target, size).then(|| match step {
        Step::Next => history.next_preset(target.id(), before, size.presets.len()),
        Step::First => 0,
    });
    let preset = index.and_then(|index| size.presets.get(index)).copied();
    let wanted = preset.map(|preset| preset.extent(work.extent()));
    let placed = put_in_center(target, before, work, wanted)?;
    // One that keeps its size also keeps its step.
    let index = index.or_else(|| history.preset(target.id(), before));
    history.record(target.id(), before, placed, index);
    Ok(preset)
}

/// Puts the window back where it was before Wenter changed it.
pub fn undo(target: Target, history: &mut History) -> Result<()> {
    let Some(original) = history.original(target.id()) else {
        return Ok(());
    };
    // That monitor may be gone.
    if Monitor::showing(original.rect).is_some() {
        mover::put_back(target, original)?;
    }
    history.forget(target.id());
    Ok(())
}

/// Centers the window on the next monitor, where it takes up the same share.
pub fn move_to_next_monitor(target: Target, size: &Size, history: &mut History) -> Result<()> {
    let from = target.monitor().ok_or(E_FAIL)?;
    let monitors = Monitor::all();
    let places: Vec<Rect> = monitors.iter().map(|monitor| monitor.full).collect();
    let Some(to) = next_monitor(&places, from.full).map(|index| monitors[index]) else {
        return Ok(());
    };
    let before = target.placement().ok_or(E_FAIL)?;
    let preset = history.preset(target.id(), before);
    let (from, to) = (from.work, to.work);
    let carry = |extent: Extent| extent.carry(from.extent(), to.extent());

    let placed = if before.maximized {
        mover::unmaximize_to(target, to.center(carry(before.rect.extent())))?;
        mover::maximize(target);
        target.outer_rect().ok_or(E_FAIL)?
    } else {
        let visible = target.visible_rect().unwrap_or(before.rect).extent();
        let wanted = can_resize(target, size).then(|| carry(visible));
        // Arrive first. Apps may resize themselves for the new scale, and
        // their borders change with it.
        mover::move_to(target, to.center(before.rect.extent()))?;
        put_in_center(target, before, to, wanted)?
    };
    history.record(target.id(), before, placed, preset);
    Ok(())
}

/// Wenter's own settings are made for one size.
fn can_resize(target: Target, size: &Size) -> bool {
    let is_settings = || settings_window::find() == Some(target.handle());
    size.resize && (target.is_resizable() || (size.force_non_resizable && !is_settings()))
}

/// Without a wanted size, the window keeps its own. Returns the outer
/// rectangle it ended up with.
fn put_in_center(
    target: Target,
    before: Placement,
    work: Rect,
    wanted: Option<Extent>,
) -> Result<Rect> {
    if before.maximized {
        // Close to the final place, so that nobody sees it jump twice. Its
        // borders can only be measured afterwards.
        let extent = wanted.unwrap_or(before.rect.extent());
        mover::unmaximize_to(target, work.center(extent))?;
    }
    let outer = target.outer_rect().ok_or(E_FAIL)?;
    let visible = target.visible_rect().unwrap_or(outer);
    let insets = Insets::between(outer, visible);
    let place = |extent| mover::move_to(target, work.center(extent).expand(insets));

    let wanted = wanted.unwrap_or(visible.extent());
    let placed = place(wanted)?;
    // Apps can enforce a minimum or rounded size. Center what we really got.
    let actual = target.visible_rect().unwrap_or(placed).extent();
    if actual == wanted {
        Ok(placed)
    } else {
        place(actual)
    }
}
