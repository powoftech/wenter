use std::rc::Rc;

use gpui_kit::assets::IconName;
use gpui_kit::component::{
    ActiveTheme, Icon, Sizable, StyledExt,
    button::{Button, ButtonVariants},
    h_flex,
    label::Label,
    v_flex,
};
use gpui_kit::{prelude::*, *};
use wenter_core::{config::AppRule, text::AppsText};

use crate::catalog::Entry;

type OnClick = Rc<dyn Fn(&mut Window, &mut App)>;

/// The row that stands for an app: who it is, what is different about it, and
/// buttons to open its settings and to remove it.
#[derive(IntoElement)]
pub struct AppHeader {
    text: &'static AppsText,
    name: SharedString,
    detail: String,
    icon: Option<ImageSource>,
    is_open: bool,
    on_toggle: OnClick,
    on_remove: OnClick,
}

impl AppHeader {
    pub fn new(
        text: &'static AppsText,
        rule: &AppRule,
        entry: Entry,
        is_open: bool,
        on_toggle: impl Fn(&mut Window, &mut App) + 'static,
        on_remove: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        let file = rule.name.to_string();
        let changes = (text.changes)(rule);
        let (name, first) = match entry.name {
            Some(name) => (name, Some(file)),
            None => (file.into(), None),
        };
        Self {
            text,
            name,
            detail: first
                .into_iter()
                .chain(changes)
                .collect::<Vec<_>>()
                .join(" · "),
            icon: entry.icon.map(Into::into),
            is_open,
            on_toggle: Rc::new(on_toggle),
            on_remove: Rc::new(on_remove),
        }
    }
}

impl RenderOnce for AppHeader {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let secondary = cx.theme().muted_foreground;
        let icon = match self.icon {
            Some(icon) => img(icon).size_8().into_any_element(),
            None => Icon::new(IconName::AppWindow)
                .size_8()
                .text_color(secondary)
                .into_any_element(),
        };
        let (show, chevron) = if self.is_open {
            (self.text.hide_settings, IconName::ChevronUp)
        } else {
            (self.text.show_settings, IconName::ChevronDown)
        };
        let (toggle, toggle_too, remove) = (self.on_toggle.clone(), self.on_toggle, self.on_remove);
        let row = h_flex()
            .id("app")
            .role(Role::Group)
            .aria_label(self.name.clone())
            .w_full()
            .gap_3();
        row.child(
            // The button does the same for the keyboard and screen readers.
            h_flex()
                .id("app-name")
                .flex_1()
                .min_w_0()
                .gap_3()
                .on_click(move |_, window, cx| toggle(window, cx))
                .child(div().flex_none().child(icon))
                .child(
                    v_flex()
                        .flex_1()
                        .min_w_0()
                        .text_sm()
                        .child(Label::new(self.name.clone()).font_semibold())
                        .when(!self.detail.is_empty(), |this| {
                            this.child(Label::new(self.detail).text_color(secondary))
                        }),
                ),
        )
        .child(
            Button::new("remove-app")
                .icon(Icon::new(IconName::Trash))
                .ghost()
                .small()
                .tooltip((self.text.remove)(&self.name))
                .on_click(move |_, window, cx| remove(window, cx)),
        )
        .child(
            Button::new("toggle-app")
                .icon(Icon::new(chevron))
                .ghost()
                .small()
                .tooltip(show(&self.name))
                .on_click(move |_, window, cx| toggle_too(window, cx)),
        )
    }
}
