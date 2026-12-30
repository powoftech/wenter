use std::rc::Rc;

use gpui_kit::component::{
    Disableable,
    menu::{DropdownMenu, PopupMenuItem},
};
use gpui_kit::{prelude::*, *};

use super::popup_button::{keyed_focus, popup_button};
use crate::theme::scaled;

pub type OnChoose<T> = Rc<dyn Fn(T, &mut Window, &mut App)>;

/// So that short options don't make tiny buttons.
const MIN_WIDTH: f32 = 120.;

/// A drop-down that picks one of a few options.
#[derive(IntoElement)]
pub struct Choice<T: Copy + PartialEq + 'static> {
    /// What a screen reader calls it.
    name: SharedString,
    options: Vec<(T, &'static str)>,
    current: T,
    disabled: bool,
    min_width: f32,
    on_choose: OnChoose<T>,
}

impl<T: Copy + PartialEq + 'static> Choice<T> {
    pub fn new(
        name: impl Into<SharedString>,
        options: Vec<(T, &'static str)>,
        current: T,
        on_choose: impl Fn(T, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            name: name.into(),
            options,
            current,
            disabled: false,
            min_width: MIN_WIDTH,
            on_choose: Rc::new(on_choose),
        }
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// In pixels at normal text size.
    pub fn min_width(mut self, min_width: f32) -> Self {
        self.min_width = min_width;
        self
    }
}

impl<T: Copy + PartialEq + 'static> RenderOnce for Choice<T> {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            name,
            options,
            current,
            disabled,
            min_width,
            on_choose,
        } = self;
        let label = options
            .iter()
            .find(|(option, _)| *option == current)
            .map_or("", |(_, label)| *label);
        popup_button("choice", &keyed_focus("choice", window, cx))
            .label(label)
            .accessibility_label(format!("{name}: {label}"))
            .dropdown_caret(true)
            .min_w(scaled(min_width))
            .disabled(disabled)
            .dropdown_menu_with_anchor(Anchor::TopRight, move |menu, _, _| {
                options.iter().fold(menu, |menu, &(option, label)| {
                    let on_choose = on_choose.clone();
                    menu.item(
                        PopupMenuItem::new(label)
                            .checked(option == current)
                            .on_click(move |_, window, cx| on_choose(option, window, cx)),
                    )
                })
            })
    }
}
