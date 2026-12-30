//! The pane that switches between pages, wide or reduced to icons.

use std::rc::Rc;

use gpui_kit::{
    component::{ActiveTheme, Icon as Drawing, tooltip::Tooltip, v_flex},
    prelude::*,
    *,
};

use super::press::Press;
use crate::{
    pages::PageId,
    store::Store,
    theme::{TypeScale, scaled},
};

const OPEN_WIDTH: f32 = 240.;
const CLOSED_WIDTH: f32 = 48.;

type OnSelect = Rc<dyn Fn(PageId, &mut Window, &mut App)>;

#[derive(IntoElement)]
pub struct Navigation {
    selected: PageId,
    open: bool,
    on_select: OnSelect,
}

impl Navigation {
    pub fn new(
        selected: PageId,
        open: bool,
        on_select: impl Fn(PageId, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            selected,
            open,
            on_select: Rc::new(on_select),
        }
    }

    fn item(&self, page: PageId, cx: &App) -> impl IntoElement + use<> {
        let theme = cx.theme();
        let name = page.title(Store::text(cx));
        let active = page == self.selected;
        let on_select = self.on_select.clone();
        let (hover, hover_text, pressed) = (
            theme.accent,
            theme.accent_foreground,
            theme.secondary_active,
        );
        let focus = theme.ring;
        base::Button::new(("page", page as usize))
            .role(Role::Tab)
            .accessibility_label(name)
            .aria_selected(active)
            .relative()
            .flex()
            .items_center()
            .h(scaled(36.))
            .w_full()
            .px(scaled(11.))
            .gap(scaled(14.))
            .type_body()
            .rounded(theme.radius)
            .border_1()
            .border_color(theme.transparent)
            .focus_visible(move |style| style.border_color(focus))
            .when(active, |this| {
                this.bg(theme.sidebar_accent)
                    .text_color(theme.sidebar_accent_foreground)
            })
            .hover(move |style| style.bg(hover).text_color(hover_text))
            .active(move |style| style.bg(pressed))
            .on_press(move |_, window, cx| on_select(page, window, cx))
            // Marks the page that is open, as in Windows.
            .when(active, |this| {
                this.child(
                    div()
                        .absolute()
                        .left_0()
                        .top(scaled(9.))
                        .w(px(3.))
                        .h(scaled(16.))
                        .rounded_full()
                        .bg(theme.primary),
                )
            })
            .child(Drawing::new(page.icon(active)).size(scaled(16.)))
            .when(self.open, |this| {
                this.child(div().flex_1().min_w_0().truncate().child(name))
            })
            .when(!self.open, |this| {
                this.tooltip(move |window, cx| Tooltip::new(name).build(window, cx))
            })
    }
}

impl RenderOnce for Navigation {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let (footer, top): (Vec<_>, Vec<_>) =
            PageId::ALL.into_iter().partition(|page| page.is_footer());
        let group = |pages: Vec<PageId>| {
            v_flex()
                .gap_1()
                .children(pages.into_iter().map(|page| self.item(page, cx)))
        };
        let width = if self.open { OPEN_WIDTH } else { CLOSED_WIDTH };
        v_flex()
            .id("navigation")
            .role(Role::TabList)
            .aria_label(Store::text(cx).window.pages)
            .flex_shrink_0()
            .w(scaled(width))
            .h_full()
            .p_1()
            .justify_between()
            .child(group(top))
            .child(group(footer))
    }
}
