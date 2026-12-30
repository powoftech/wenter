//! Light, dark or the same as Windows, each as a small drawing of this window.

use gpui_kit::{
    component::{ActiveTheme, ThemeStyled, h_flex, v_flex},
    prelude::*,
    *,
};
use wenter_core::{config::ModeChoice, text::AppearanceText};

use super::{popup_button::keyed_focus, press::on_accessible_press};
use crate::{
    store::Store,
    theme::{self, Accent, TypeScale, scaled},
};

// The drawings are pictures, so they don't grow with the text.
const WIDTH: Pixels = px(136.);
const HEIGHT: Pixels = px(84.);
/// Corners of a drawing, inside the outline that marks the chosen one.
const RADIUS: Pixels = px(4.);

/// Colors of a drawing. They stay the same whichever theme is in use.
struct Colors {
    window: u32,
    page: u32,
    card: u32,
    shapes: u32,
}

const LIGHT: Colors = Colors {
    window: 0xE9ECF2,
    page: 0xF7F8FA,
    card: 0xFFFFFF,
    shapes: 0xC9CED8,
};
const DARK: Colors = Colors {
    window: 0x1C1C1E,
    page: 0x2A2A2D,
    card: 0x363639,
    shapes: 0x66666C,
};

#[derive(IntoElement)]
pub struct ThemePicker(pub &'static AppearanceText);

impl RenderOnce for ThemePicker {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let text = self.0;
        let current = Store::config(cx).appearance.mode;
        let count = ModeChoice::ALL.len();
        let accents = theme::accents(cx);
        let options = ModeChoice::ALL.map(|mode| {
            let index = mode as usize;
            let name = (text.mode_name)(mode);
            let checked = mode == current;
            let focus = keyed_focus(("theme-focus", index), window, cx);
            let shows_focus = focus.is_focused(window) && window.last_input_was_keyboard();
            let theme = cx.theme();
            let (hover, hover_text) = (theme.accent, theme.accent_foreground);
            let choose = move |cx: &mut App| {
                Store::edit(cx, |config| config.appearance.mode = mode);
            };
            let option = base::Radio::new(("theme", index))
                .accessibility_label(name)
                .set_position(index + 1, count)
                .track_focus(&focus)
                .checked(checked)
                .on_change(move |_, _, _, cx| choose(cx))
                .flex()
                .flex_col()
                .p_1()
                .gap_2()
                .rounded(theme.radius_lg)
                .border_1()
                .border_color(theme.transparent)
                .hover(move |style| style.bg(hover).text_color(hover_text))
                .child(
                    div()
                        .p(px(2.))
                        .border_2()
                        .rounded(theme.radius_lg)
                        .border_color(if checked {
                            theme.primary
                        } else {
                            theme.transparent
                        })
                        .child(picture(mode, accents)),
                )
                .child(
                    h_flex()
                        .px_1()
                        .pb_1()
                        .gap_2()
                        .type_body()
                        .child(dot(checked, cx))
                        .child(name),
                )
                .when(shows_focus, |this| this.focus_ring_style(window, cx));
            on_accessible_press(option, move |_, cx| choose(cx))
        });
        base::RadioGroup::new("themes")
            .axis(Axis::Horizontal)
            .aria_label(text.mode)
            .flex()
            .flex_wrap()
            .gap_3()
            .children(options)
    }
}

fn dot(checked: bool, cx: &App) -> Div {
    let theme = cx.theme();
    let circle = div().size(scaled(16.)).flex_shrink_0().rounded_full();
    if checked {
        circle
            .border(px(4.))
            .border_color(theme.primary)
            .bg(theme.primary_foreground)
    } else {
        circle.border_1().border_color(theme.muted_foreground)
    }
}

fn picture(mode: ModeChoice, accents: Accent) -> Div {
    let light = || drawing(&LIGHT, accents.on_light.into());
    let dark = || drawing(&DARK, accents.on_dark.into());
    match mode {
        ModeChoice::Light => light(),
        ModeChoice::Dark => dark(),
        // Windows decides, so half of each.
        ModeChoice::System => light().relative().child(
            div()
                .absolute()
                .top_0()
                .right_0()
                .w(WIDTH / 2.)
                .h_full()
                .overflow_hidden()
                .child(dark().absolute().top_0().right_0()),
        ),
    }
}

/// The navigation pane, and a page with a title and three cards.
fn drawing(colors: &Colors, accent: Hsla) -> Div {
    let shapes = rgb(colors.shapes);
    let line = |width: f32| {
        div()
            .w(px(width))
            .h(px(4.))
            .flex_shrink_0()
            .rounded_full()
            .bg(shapes)
    };
    let card = |on: bool| {
        h_flex()
            .h(px(12.))
            .px(px(5.))
            .justify_between()
            .rounded(px(2.))
            .bg(rgb(colors.card))
            .child(line(30.))
            .child(line(10.).when(on, |this| this.bg(accent)))
    };
    h_flex()
        .w(WIDTH)
        .h(HEIGHT)
        .items_stretch()
        .rounded(RADIUS)
        .bg(rgb(colors.window))
        .child(
            v_flex()
                .w(px(34.))
                .pt(px(16.))
                .px(px(7.))
                .gap(px(7.))
                .child(line(20.).bg(accent))
                .child(line(16.))
                .child(line(18.)),
        )
        .child(
            v_flex()
                .flex_1()
                .mt(px(8.))
                .p(px(9.))
                .gap(px(4.))
                .rounded_tl(RADIUS)
                .rounded_br(RADIUS)
                .bg(rgb(colors.page))
                .child(line(38.).mb(px(3.)))
                .children([true, false, true].map(card)),
        )
}
