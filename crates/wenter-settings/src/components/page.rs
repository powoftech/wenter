//! What every page has: the layer it lies on, a title, and sections that
//! scroll.

use gpui_kit::{
    component::{ActiveTheme, Icon as Drawing, scroll::ScrollableElement, v_flex},
    prelude::*,
    *,
};

use super::icons::Icon;
use crate::theme::{self, TypeScale, scaled};

/// Wider than this, a control is too far from what it is for.
const MAX_WIDTH: f32 = 1000.;

/// The raised surface that pages lie on.
pub fn content_layer(cx: &App) -> Div {
    let (theme, palette) = (cx.theme(), theme::palette(cx));
    v_flex()
        .flex_1()
        .min_w_0()
        .h_full()
        .overflow_hidden()
        .rounded_tl(theme.radius_lg)
        .border_t_1()
        .border_l_1()
        .border_color(palette.card_stroke)
        .bg(palette.layer)
}

/// A titled page that scrolls when it has to.
#[derive(IntoElement)]
pub struct Page {
    title: &'static str,
    sections: Vec<AnyElement>,
}

impl Page {
    pub fn new(title: &'static str) -> Self {
        Self {
            title,
            sections: Vec::new(),
        }
    }
}

impl ParentElement for Page {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.sections.extend(elements);
    }
}

impl RenderOnce for Page {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let column = || v_flex().w_full().max_w(scaled(MAX_WIDTH));
        v_flex()
            .size_full()
            .child(
                div().flex_shrink_0().px_6().pt_5().pb_3().child(
                    column()
                        .id("title")
                        .role(Role::Heading)
                        .aria_label(self.title)
                        .type_title()
                        .child(self.title),
                ),
            )
            .child(
                div().flex_1().min_h_0().child(
                    v_flex()
                        .id("sections")
                        .size_full()
                        .px_6()
                        .pb_6()
                        .child(column().gap_6().children(self.sections))
                        .overflow_y_scrollbar(),
                ),
            )
    }
}

/// Settings that belong together, with a heading if they need one.
#[derive(IntoElement)]
pub struct Section {
    heading: Option<(&'static str, Option<&'static str>)>,
    cards: Vec<AnyElement>,
}

impl Section {
    pub fn new() -> Self {
        Self {
            heading: None,
            cards: Vec::new(),
        }
    }

    pub fn titled(title: &'static str, detail: Option<&'static str>) -> Self {
        Self {
            heading: Some((title, detail)),
            cards: Vec::new(),
        }
    }
}

impl ParentElement for Section {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.cards.extend(elements);
    }
}

impl RenderOnce for Section {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let heading = self.heading.map(|(title, detail)| {
            v_flex()
                .id(title)
                .role(Role::Heading)
                .aria_label(title)
                .when_some(detail, |this, detail| this.aria_description(detail))
                .pb_1()
                .child(div().type_body_strong().child(title))
                .children(detail.map(|detail| {
                    div()
                        .type_caption()
                        .text_color(cx.theme().muted_foreground)
                        .child(detail)
                }))
        });
        v_flex()
            .w_full()
            .gap_1()
            .children(heading)
            .children(self.cards)
    }
}

/// Says why there is nothing to show, and what to do about it.
pub fn empty_message(
    icon: Icon,
    title: &'static str,
    detail: &'static str,
    cx: &App,
) -> impl IntoElement {
    v_flex()
        .id("empty")
        .role(Role::Group)
        .aria_label(title)
        .aria_description(detail)
        .py_8()
        .gap_2()
        .items_center()
        .text_center()
        .text_color(cx.theme().muted_foreground)
        .child(Drawing::new(icon).size(scaled(32.)))
        .child(
            div()
                .type_body_strong()
                .text_color(cx.theme().foreground)
                .child(title),
        )
        .child(div().type_caption().max_w(scaled(420.)).child(detail))
}
