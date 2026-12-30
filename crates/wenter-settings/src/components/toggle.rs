//! Windows' switch: an outline while it is off, and filled with the accent
//! color while it is on. GPUI Kit's own is filled both ways.

use std::rc::Rc;

use gpui_kit::{
    base::{Switch, SwitchThumb, SwitchTrack, spring},
    component::{ActiveTheme, StyledExt, ThemeStyled},
    prelude::*,
    *,
};

use super::{popup_button::keyed_focus, press::on_accessible_press};
use crate::{
    store::Store,
    theme::{self, TypeScale, scaled},
};

const WIDTH: f32 = 40.;
const HEIGHT: f32 = 20.;
const THUMB: f32 = 12.;
/// Under the pointer.
const THUMB_HOVER: f32 = 14.;
const GROUP: &str = "toggle";

type OnChange = Rc<dyn Fn(bool, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct Toggle {
    /// What a screen reader calls it.
    name: SharedString,
    checked: bool,
    disabled: bool,
    on_change: OnChange,
}

impl Toggle {
    pub fn new(
        name: impl Into<SharedString>,
        checked: bool,
        on_change: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            name: name.into(),
            checked,
            disabled: false,
            on_change: Rc::new(on_change),
        }
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl RenderOnce for Toggle {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let focus = keyed_focus("toggle", window, cx);
        let shows_focus = focus.is_focused(window) && window.last_input_was_keyboard();
        let text = Store::text(cx);
        let state = if self.checked { text.on } else { text.off };
        let rem = window.rem_size();
        let travel = scaled(WIDTH - HEIGHT).to_pixels(rem);
        let left = spring(
            "toggle-thumb",
            if self.checked { travel } else { Pixels::ZERO },
            cx.theme().motion_tokens().spring_move,
            window,
            cx,
        );
        let (theme, palette) = (cx.theme(), theme::palette(cx));
        let (fill, edge, thumb) = if self.checked {
            (theme.primary, theme.primary, theme.primary_foreground)
        } else {
            (
                palette.switch_off,
                palette.strong_stroke,
                theme.muted_foreground,
            )
        };
        let on_change = self.on_change;
        let disabled = self.disabled;
        let (checked, on_press) = (self.checked, on_change.clone());
        let toggle = Switch::new("toggle")
            .checked(self.checked)
            .disabled(disabled)
            .accessibility_label(self.name)
            .track_focus(&focus)
            .on_change(move |checked, _, window, cx| on_change(checked, window, cx))
            .group(GROUP)
            .h_flex()
            .gap_3()
            .type_body()
            .when(disabled, |this| this.opacity(0.5))
            .child(state)
            .child(
                SwitchTrack::new("track")
                    .checked(self.checked)
                    .disabled(disabled)
                    .relative()
                    .flex_shrink_0()
                    .w(scaled(WIDTH))
                    .h(scaled(HEIGHT))
                    .rounded_full()
                    .border_1()
                    .border_color(edge)
                    .bg(fill)
                    .when(shows_focus, |this| this.focus_ring_style(window, cx))
                    // The thumb grows around its own center.
                    .child(
                        SwitchThumb::new(self.checked)
                            .absolute()
                            .top(px(-1.))
                            .left(left - px(1.))
                            .size(scaled(HEIGHT))
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(div().size(scaled(THUMB)).rounded_full().bg(thumb).when(
                                !disabled,
                                |this| {
                                    this.group_hover(GROUP, |style| style.size(scaled(THUMB_HOVER)))
                                },
                            )),
                    ),
            );
        on_accessible_press(toggle, move |window, cx| {
            if !disabled {
                on_press(!checked, window, cx);
            }
        })
    }
}
