use std::ops::RangeInclusive;

use gpui_kit::component::{
    ActiveTheme, Icon as Drawing,
    input::{Input, InputEvent, InputState},
};
use gpui_kit::{prelude::*, *};

use super::icons::Icon;
use crate::{
    store::Store,
    theme::{self, scaled},
};

/// A whole number with buttons to step it, framed like Windows' text boxes.
///
/// GPUI Kit's own `NumberInput` leaves the part that takes focus without a
/// name, so a screen reader would only say "edit".
#[derive(IntoElement)]
pub struct NumberField {
    state: Entity<InputState>,
    name: SharedString,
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
            disabled: false,
        }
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
        let (hover, hover_text, pressed) = (
            theme.accent,
            theme.accent_foreground,
            theme.secondary_active,
        );
        let step_button = move |button: base::Button, name: &'static str, icon: Icon| {
            button
                .accessibility_label(name)
                .flex()
                .items_center()
                .justify_center()
                .w(scaled(28.))
                .hover(move |style| style.bg(hover).text_color(hover_text))
                .active(move |style| style.bg(pressed))
                .child(Drawing::new(icon).size(scaled(10.)))
        };
        let content = base::NumberInput::new(&self.state)
            .accessibility_label(self.name.clone())
            .disabled(self.disabled)
            .size_full()
            .controls_right()
            .decrement_button(move |button| step_button(button, text.decrease, Icon::ChevronDown))
            .input(
                Input::new(&self.state)
                    .aria_label(self.name)
                    .appearance(false)
                    .disabled(self.disabled)
                    .h_full()
                    .gap_0(),
            )
            .increment_button(move |button| step_button(button, text.increase, Icon::ChevronUp));
        field_frame(focused, self.disabled, cx)
            .w(scaled(104.))
            .child(content)
    }
}

/// The edges of a text box. The line below it shows where to type, and turns
/// into a thicker one in the accent color while it has focus.
fn field_frame(focused: bool, disabled: bool, cx: &App) -> Div {
    let (theme, palette) = (cx.theme(), theme::palette(cx));
    let (line, height) = if focused {
        (theme.primary, px(2.))
    } else {
        (palette.strong_stroke, px(1.))
    };
    div()
        .relative()
        .h_8()
        .rounded(theme.radius)
        .overflow_hidden()
        .border_1()
        .border_color(palette.control_stroke)
        .bg(if focused { palette.field } else { theme.button })
        .when(disabled, |this| this.opacity(0.5))
        .child(
            div()
                .absolute()
                .bottom_0()
                .left_0()
                .right_0()
                .h(height)
                .bg(line),
        )
}
