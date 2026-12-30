//! A card that opens to show the settings that belong to it.

use std::rc::Rc;

use gpui_kit::{
    component::{collapsible::Collapsible, v_flex},
    prelude::*,
    *,
};

use super::{
    card::{MIN_HEIGHT, surface},
    icons::Icon,
    setting_row::{SettingRow, TEXT_INDENT},
    subtle_button::subtle_button,
};
use crate::{
    store::Store,
    theme::{self, scaled},
};

type OnToggle = Rc<dyn Fn(&mut Window, &mut App)>;

/// Opens or closes an expander whose state is a field of the view around it.
pub fn flip<T: 'static>(
    is_open: fn(&mut T) -> &mut bool,
    cx: &Context<T>,
) -> impl Fn(&mut Window, &mut App) + 'static {
    let view = cx.weak_entity();
    move |_, cx| {
        let _ = view.update(cx, |view, cx| {
            let is_open = is_open(view);
            *is_open = !*is_open;
            cx.notify();
        });
    }
}

#[derive(IntoElement)]
pub struct Expander {
    id: ElementId,
    header: SettingRow,
    is_open: bool,
    on_toggle: OnToggle,
    rows: Vec<AnyElement>,
}

impl Expander {
    pub fn new(
        id: impl Into<ElementId>,
        header: SettingRow,
        is_open: bool,
        on_toggle: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            header,
            is_open,
            on_toggle: Rc::new(on_toggle),
            rows: Vec::new(),
        }
    }
}

impl ParentElement for Expander {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.rows.extend(elements);
    }
}

impl RenderOnce for Expander {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let text = &Store::text(cx).window;
        let stroke = theme::palette(cx).card_stroke;
        let title = self.header.title();
        let (expand, collapse) = (AccessibleAction::Expand, AccessibleAction::Collapse);
        let (icon, name, change, unchanged) = if self.is_open {
            let name = (text.hide_more)(&title);
            (Icon::ChevronUp, name, collapse, expand)
        } else {
            let name = (text.show_more)(&title);
            (Icon::ChevronDown, name, expand, collapse)
        };
        let (toggle, toggle_too) = (self.on_toggle.clone(), self.on_toggle.clone());
        let chevron = subtle_button("expand", icon, name, cx)
            .aria_expanded(self.is_open)
            .on_click(move |_, window, cx| toggle(window, cx))
            // Windows offers screen readers these instead of a press.
            .on_a11y_action(change, move |_, window, cx| toggle_too(window, cx))
            .on_a11y_action(unchanged, |_, _, _| {});
        let header = self.header.on_press(self.on_toggle).trailing(chevron);
        surface(cx).id(self.id.clone()).child(
            Collapsible::new()
                .motion_id((self.id, "body"))
                .open(self.is_open)
                .w_full()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .min_h(scaled(MIN_HEIGHT))
                        .child(header),
                )
                .content(v_flex().w_full().children(self.rows.into_iter().map(|row| {
                    div()
                        .w_full()
                        .border_t_1()
                        .border_color(stroke)
                        // In line with the title above.
                        .pl(scaled(TEXT_INDENT))
                        .child(row)
                }))),
        )
    }
}
