//! A shortcut, drawn as the keys to press.

use gpui_kit::{
    component::{ActiveTheme, h_flex},
    prelude::*,
    *,
};
use wenter_core::shortcut::Shortcut;

use crate::theme::{self, TypeScale, scaled};

pub fn key_caps(shortcut: Shortcut, cx: &App) -> impl IntoElement {
    let (radius, palette) = (cx.theme().radius, theme::palette(cx));
    let keys = shortcut.to_string();
    h_flex().gap_1().children(keys.split('+').map(|key| {
        div()
            .flex()
            .items_center()
            .justify_center()
            .h(scaled(22.))
            .min_w(scaled(22.))
            .px(scaled(6.))
            .rounded(radius)
            .border_1()
            .border_color(palette.control_stroke)
            .bg(palette.card)
            .type_caption()
            .child(key.to_owned())
    }))
}
