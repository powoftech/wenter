use gpui_kit::component::{
    ActiveTheme, Icon, IconName, Sizable, TITLE_BAR_HEIGHT, TitleBar, h_flex,
};
use gpui_kit::{prelude::*, *};

use wenter_core::names::WINDOW_TITLE;

use crate::{store::Store, theme};

/// The title bar of a window that can't be maximized. GPUI Kit's own always
/// has a Maximize button.
#[derive(IntoElement)]
pub struct WindowBar;

impl RenderOnce for WindowBar {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let text = Store::text(cx);
        let subtle = (cx.theme().secondary_hover, cx.theme().secondary_foreground);
        h_flex()
            .flex_none()
            .child(
                div().flex_1().child(
                    TitleBar::new()
                        .window_controls(false)
                        .child(div().text_sm().child(WINDOW_TITLE)),
                ),
            )
            .child(
                window_button(
                    "minimize",
                    text.window.minimize,
                    IconName::WindowMinimize,
                    WindowControlArea::Min,
                    subtle,
                )
                .on_click(|_, window, _| window.minimize_window()),
            )
            .child(
                window_button(
                    "close",
                    text.window.close,
                    IconName::WindowClose,
                    WindowControlArea::Close,
                    theme::close_button_hover(cx),
                )
                .on_click(|_, window, _| window.remove_window()),
            )
    }
}

fn window_button(
    id: &'static str,
    name: &'static str,
    icon: IconName,
    area: WindowControlArea,
    (hover, hover_text): (Hsla, Hsla),
) -> Stateful<Div> {
    div()
        .id(id)
        .role(Role::Button)
        .aria_label(name)
        .window_control_area(area)
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .w(px(46.))
        .h(TITLE_BAR_HEIGHT)
        .hover(move |style| style.bg(hover).text_color(hover_text))
        .active(move |style| style.bg(hover.opacity(0.8)).text_color(hover_text))
        .child(Icon::new(icon).small())
}
