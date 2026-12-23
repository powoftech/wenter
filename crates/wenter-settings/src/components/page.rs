use gpui_kit::component::{
    group_box::{GroupBox, GroupBoxVariants},
    scroll::ScrollableElement,
    v_flex,
};
use gpui_kit::{prelude::*, *};

use crate::theme;

/// A titled page of settings that scrolls when it has to.
#[derive(IntoElement)]
pub struct Page {
    title: &'static str,
    groups: Vec<Group>,
}

/// Settings that belong together.
pub struct Group(Vec<AnyElement>);

impl Page {
    pub fn new(title: &'static str) -> Self {
        Self {
            title,
            groups: Vec::new(),
        }
    }

    pub fn group(mut self, group: Group) -> Self {
        self.groups.push(group);
        self
    }
}

impl Group {
    pub fn new() -> Self {
        Self(Vec::new())
    }

    pub fn row(mut self, row: impl IntoElement) -> Self {
        self.0.push(row.into_any_element());
        self
    }
}

impl RenderOnce for Page {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let variant = theme::group_variant(cx);
        let groups = self.groups.into_iter().enumerate().map(|(index, group)| {
            let rows = group.0.into_iter().enumerate();
            div().flex_none().child(
                GroupBox::new()
                    .id(("group", index))
                    .with_variant(variant)
                    .children(rows.map(|(index, row)| div().id(("item", index)).child(row))),
            )
        });
        v_flex()
            // Each page scrolls on its own.
            .id(self.title)
            .size_full()
            .child(
                div()
                    .id("title")
                    .role(Role::Heading)
                    .aria_label(self.title)
                    .px_4()
                    .pt_3()
                    .text_2xl()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(self.title),
            )
            .child(
                v_flex()
                    .id("groups")
                    .flex_1()
                    .min_h_0()
                    .p_4()
                    .gap_4()
                    .children(groups)
                    .overflow_y_scrollbar(),
            )
    }
}
