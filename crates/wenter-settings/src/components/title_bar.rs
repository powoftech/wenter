//! The window's title bar: the navigation button, the app's name, and the
//! buttons Windows expects. It handles those itself, with Snap layouts.

use std::rc::Rc;

use gpui_kit::{
    base::TestSupportExt,
    component::{ActiveTheme, h_flex, tooltip::Tooltip},
    prelude::*,
    *,
};
use wenter_core::{names::WINDOW_TITLE, text::WindowText};

use super::{
    icons::{Icon, LOGO},
    subtle_button::subtle_button,
};
use crate::{
    store::Store,
    theme::{self, TypeScale, scaled},
};

// Windows doesn't enlarge title bars along with text.
const HEIGHT: Pixels = px(48.);
const CAPTION_WIDTH: Pixels = px(46.);
/// Only on Windows 11, like the shapes of these buttons.
const CAPTION_FONT: &str = "Segoe Fluent Icons";
const CAPTION_GLYPH: Pixels = px(10.);

type OnToggle = Rc<dyn Fn(&mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct TitleBar {
    text: &'static WindowText,
    navigation_open: bool,
    toggle_navigation: OnToggle,
}

impl TitleBar {
    pub fn new(
        text: &'static WindowText,
        navigation_open: bool,
        toggle_navigation: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            text,
            navigation_open,
            toggle_navigation: Rc::new(toggle_navigation),
        }
    }

    fn navigation_button(&self, cx: &App) -> impl IntoElement + use<> {
        let name = if self.navigation_open {
            self.text.collapse_sidebar
        } else {
            self.text.expand_sidebar
        };
        let toggle = self.toggle_navigation.clone();
        subtle_button("toggle-navigation", Icon::Menu, name, cx)
            .ml_1()
            .w(px(40.))
            .h(px(36.))
            .tooltip(move |window, cx| Tooltip::new(name).build(window, cx))
            .on_click(move |_, window, cx| toggle(window, cx))
    }
}

impl RenderOnce for TitleBar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let text = self.text;
        let (middle, middle_name) = if window.is_maximized() {
            ("\u{e923}", text.restore)
        } else {
            ("\u{e922}", text.maximize)
        };
        let foreground = if window.is_window_active() {
            cx.theme().foreground
        } else {
            cx.theme().muted_foreground
        };
        h_flex()
            .id("title-bar")
            .flex_shrink_0()
            .h(HEIGHT)
            .w_full()
            .text_color(foreground)
            .child(self.navigation_button(cx))
            .child(
                h_flex()
                    .id("title-bar-drag")
                    .window_control_area(WindowControlArea::Drag)
                    .h_full()
                    .flex_1()
                    .min_w_0()
                    .pl_3()
                    .gap_3()
                    .child(img(LOGO).size(scaled(16.)).flex_shrink_0())
                    .child(div().type_caption().child(WINDOW_TITLE)),
            )
            .child(caption_button(
                "minimize",
                text.minimize,
                "\u{e921}",
                WindowControlArea::Min,
                cx,
            ))
            .child(caption_button(
                "maximize",
                middle_name,
                middle,
                WindowControlArea::Max,
                cx,
            ))
            .child(caption_button(
                "close",
                text.close,
                "\u{e8bb}",
                WindowControlArea::Close,
                cx,
            ))
    }
}

/// Windows acts on these by itself, from the area each one covers. Screen
/// readers press them instead.
fn caption_button(
    id: &'static str,
    name: &'static str,
    glyph: &'static str,
    area: WindowControlArea,
    cx: &App,
) -> impl IntoElement {
    let theme = cx.theme();
    let (hover, hover_text) = if area == WindowControlArea::Close {
        theme::close_button_hover(cx)
    } else {
        (theme.accent, theme.accent_foreground)
    };
    div()
        .id(id)
        .role(Role::Button)
        .aria_label(name)
        .test_support()
        .window_control_area(area)
        .flex()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .w(CAPTION_WIDTH)
        .h_full()
        .font_family(CAPTION_FONT)
        .text_size(CAPTION_GLYPH)
        .hover(move |style| style.bg(hover).text_color(hover_text))
        .active(move |style| style.bg(hover.opacity(0.8)).text_color(hover_text))
        .on_click(move |event, window, cx| {
            // Windows has dealt with the mouse by now.
            let ClickEvent::Keyboard(_) = event else {
                return;
            };
            match area {
                WindowControlArea::Min => window.minimize_window(),
                WindowControlArea::Max => window.zoom_window(),
                WindowControlArea::Close => {
                    Store::save_now(cx);
                    window.remove_window();
                }
                WindowControlArea::Drag => {}
            }
        })
        .child(glyph)
}
