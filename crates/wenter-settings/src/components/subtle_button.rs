//! A button that is only an icon until the pointer or focus is on it.

use gpui_kit::{
    component::{ActiveTheme, Icon as Drawing},
    prelude::*,
    *,
};

use super::icons::Icon;
use crate::theme::scaled;

/// For what GPUI Kit's own ghost button can't do, such as telling screen
/// readers that it expands something. A screen reader calls it `name`.
pub fn subtle_button(
    id: &'static str,
    icon: Icon,
    name: impl Into<SharedString>,
    cx: &App,
) -> base::Button {
    let theme = cx.theme();
    let (hover, hover_text) = (theme.accent, theme.accent_foreground);
    let (pressed, focus) = (theme.secondary_active, theme.ring);
    base::Button::new(id)
        .accessibility_label(name)
        .flex()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .size(scaled(32.))
        .rounded(theme.radius)
        .border_1()
        .border_color(theme.transparent)
        .focus_visible(move |style| style.border_color(focus))
        .hover(move |style| style.bg(hover).text_color(hover_text))
        .active(move |style| style.bg(pressed))
        .child(Drawing::new(icon).size(scaled(16.)))
}
