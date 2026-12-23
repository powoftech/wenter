//! The settings window has one size, which only Windows' text size changes.

use gpui_kit::*;

use crate::theme;

const NORMAL: Size<Pixels> = size(px(880.), px(640.));
/// The most of the screen it may take.
const MAX_SHARE: f32 = 0.9;

pub fn current(cx: &App) -> Size<Pixels> {
    let wanted = NORMAL.map(|side| side * theme::text_scale(cx));
    cx.primary_display().map_or(wanted, |display| {
        wanted.min(&display.bounds().size.map(|side| side * MAX_SHARE))
    })
}
