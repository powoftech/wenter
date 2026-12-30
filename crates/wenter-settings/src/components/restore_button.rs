use gpui_kit::component::{
    ActiveTheme, WindowExt,
    button::{Button, ButtonVariant},
    label::Label,
};
use gpui_kit::{prelude::*, *};
use wenter_core::text::GeneralText;

use super::press::Press;
use crate::{store::Store, theme};

const DIALOG_WIDTH: Pixels = px(448.);

/// Resets every setting, after asking.
#[derive(IntoElement)]
pub struct RestoreButton(pub &'static GeneralText);

impl RenderOnce for RestoreButton {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let text = self.0;
        Button::new("restore-defaults")
            .label(text.restore_button)
            .accessibility_label(text.restore)
            .on_press(move |_, window, cx| ask(text, window, cx))
    }
}

fn ask(text: &'static GeneralText, window: &mut Window, cx: &mut App) {
    window.open_alert_dialog(cx, move |alert, _, cx| {
        alert
            // The window background is transparent, and dialogs use it too.
            .bg(cx.theme().popover)
            .width(DIALOG_WIDTH * theme::text_scale(cx))
            .title(text.restore_question)
            // Plain text would be missing from the accessibility tree.
            .description(Label::new(text.restore_warning))
            .show_cancel(true)
            .cancel_text(text.restore_cancel)
            .ok_text(text.restore_confirm)
            .ok_variant(ButtonVariant::Danger)
            .centered()
            .on_ok(|_, _, cx| {
                Store::restore_defaults(cx);
                true
            })
    });
}
