//! Cards, as in Windows Settings.

use gpui_kit::{component::ActiveTheme, prelude::*, *};

use super::setting_row::SettingRow;
use crate::theme::{self, scaled};

/// The least height of a card, so that those with one line match the others.
pub const MIN_HEIGHT: f32 = 68.;

/// What cards look like, whatever is on them.
pub fn surface(cx: &App) -> Div {
    let palette = theme::palette(cx);
    div()
        .w_full()
        .bg(palette.card)
        .border_1()
        .border_color(palette.card_stroke)
        .rounded(cx.theme().radius)
}

/// A setting on a card of its own.
#[derive(IntoElement)]
pub struct Card(pub SettingRow);

impl RenderOnce for Card {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        surface(cx)
            .flex()
            .items_center()
            .min_h(scaled(MIN_HEIGHT))
            .child(self.0)
    }
}
