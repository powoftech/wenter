use std::rc::Rc;

use gpui_kit::component::{
    Disableable,
    menu::{DropdownMenu, PopupMenuItem},
};
use gpui_kit::{prelude::*, *};

use super::popup_button::{keyed_focus, popup_button};

pub type OnChoose<T> = Rc<dyn Fn(T, &mut Window, &mut App)>;

/// A drop-down that picks one of a few options.
#[derive(IntoElement)]
pub struct Choice<T: Copy + PartialEq + 'static> {
    /// What a screen reader calls it.
    pub title: SharedString,
    pub options: Vec<(T, &'static str)>,
    pub current: T,
    pub disabled: bool,
    pub on_choose: OnChoose<T>,
}

impl<T: Copy + PartialEq + 'static> RenderOnce for Choice<T> {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            title,
            options,
            current,
            disabled,
            on_choose,
        } = self;
        let label = options
            .iter()
            .find(|(option, _)| *option == current)
            .map_or("", |(_, label)| *label);
        popup_button("choice", &keyed_focus("choice", window, cx))
            .label(label)
            .accessibility_label(format!("{title}: {label}"))
            .dropdown_caret(true)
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
