use std::ops::RangeInclusive;

use gpui_kit::assets::IconName;
use gpui_kit::component::{
    ActiveTheme, Icon, Sizable, ThemeStyled,
    input::{Input, InputEvent, InputState},
};
use gpui_kit::{prelude::*, *};

use crate::store::Store;

/// A whole number with buttons to step it.
///
/// GPUI Kit's own `NumberInput` leaves the part that takes focus without a
/// name, so a screen reader would only say "edit".
#[derive(IntoElement)]
pub struct NumberField {
    state: Entity<InputState>,
    name: SharedString,
    suffix: Option<&'static str>,
    disabled: bool,
}

impl NumberField {
    /// Creates what the field edits. `on_change` only gets numbers in range.
    pub fn state(
        value: u32,
        range: RangeInclusive<u32>,
        step: u32,
        on_change: impl Fn(u32, &mut App) + 'static,
        window: &mut Window,
        cx: &mut App,
    ) -> (Entity<InputState>, Subscription) {
        let input = cx.new(|cx| {
            InputState::new(window, cx)
                .default_value(value.to_string())
                .step(f64::from(step))
                .min(f64::from(*range.start()))
                .max(f64::from(*range.end()))
        });
        let subscription = cx.subscribe(&input, move |input, event: &InputEvent, cx| {
            // Half-typed numbers are out of range. The input fixes them on blur.
            if let InputEvent::Change = event
                && let Ok(number) = input.read(cx).value().parse()
                && range.contains(&number)
            {
                on_change(number, cx);
            }
        });
        (input, subscription)
    }

    pub fn new(state: &Entity<InputState>, name: impl Into<SharedString>) -> Self {
        Self {
            state: state.clone(),
            name: name.into(),
            suffix: None,
            disabled: false,
        }
    }

    pub fn suffix(mut self, suffix: &'static str) -> Self {
        self.suffix = Some(suffix);
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl RenderOnce for NumberField {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let focused = !self.disabled && self.state.focus_handle(cx).is_focused(window);
        let text = Store::text(cx);
        let theme = cx.theme();
        let (color, hover, pressed) = (
            theme.secondary_foreground,
            theme.input.opacity(0.2),
            theme.input.opacity(0.4),
        );
        let step_button = move |button: base::Button, name: &'static str, icon: IconName| {
            button
                .accessibility_label(name)
                .flex()
                .items_center()
                .justify_center()
                .h_full()
                .min_w_8()
                .text_color(color)
                .hover(move |style| style.bg(hover))
                .active(move |style| style.bg(pressed))
                .child(Icon::new(icon).small())
        };
        let content = base::NumberInput::new(&self.state)
            .accessibility_label(self.name.clone())
            .disabled(self.disabled)
            .size_full()
            .decrement_button(move |button| step_button(button, text.decrease, IconName::Minus))
            .input(
                Input::new(&self.state)
                    .aria_label(self.name)
                    .appearance(false)
                    .disabled(self.disabled)
                    .h_full()
                    .gap_0()
                    .text_align(TextAlign::Center)
                    .when_some(self.suffix, |this, suffix| this.suffix(suffix)),
            )
            .increment_button(move |button| step_button(button, text.increase, IconName::Plus));
        div()
            .w_32()
            .h_8()
            .rounded(cx.theme().radius)
            .bg(cx.theme().secondary)
            .border_1()
            .border_color(if focused {
                cx.theme().ring
            } else {
                cx.theme().input
            })
            .when(self.disabled, |this| this.opacity(0.5))
            .child(content)
            .when(focused, |this| this.focus_ring_style(window, cx))
    }
}
