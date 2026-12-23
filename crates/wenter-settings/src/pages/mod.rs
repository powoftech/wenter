pub mod appearance;
pub mod general;
pub mod size;
pub mod triggers;

use gpui_kit::App;
use std::rc::Rc;

use gpui_kit::assets::IconName;
use gpui_kit::component::switch::Switch;
use wenter_core::{config::Config, text::Text};

use crate::{
    components::{choice::Choice, setting_row::SettingRow},
    store::Store,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PageId {
    Triggers,
    Size,
    Appearance,
    General,
}

impl PageId {
    pub const ALL: [Self; 4] = [Self::Triggers, Self::Size, Self::Appearance, Self::General];

    pub fn title(self, text: &'static Text) -> &'static str {
        match self {
            Self::Triggers => text.triggers.title,
            Self::Size => text.size.title,
            Self::Appearance => text.appearance.title,
            Self::General => text.general.title,
        }
    }

    pub fn icon(self) -> IconName {
        match self {
            Self::Triggers => IconName::Keyboard,
            Self::Size => IconName::Maximize,
            Self::Appearance => IconName::Palette,
            Self::General => IconName::Settings,
        }
    }
}

/// A switch bound to one yes-or-no setting.
fn switch(
    title: &'static str,
    detail: Option<&'static str>,
    get: fn(&Config) -> bool,
    set: fn(&mut Config, bool),
    cx: &App,
) -> SettingRow {
    let control = Switch::new("switch")
        .accessibility_label(title)
        .checked(get(Store::config(cx)))
        .on_click(move |on, _, cx| Store::edit(cx, |config| set(config, *on)));
    SettingRow::new(title, detail, control)
}

/// A drop-down bound to one setting.
fn choice<T: Copy + PartialEq + 'static>(
    title: &'static str,
    options: Vec<(T, &'static str)>,
    disabled: bool,
    get: fn(&Config) -> T,
    set: fn(&mut Config, T),
    cx: &App,
) -> SettingRow {
    let control = Choice {
        title,
        options,
        current: get(Store::config(cx)),
        disabled,
        on_choose: Rc::new(move |option, cx| Store::edit(cx, |config| set(config, option))),
    };
    SettingRow::new(title, None, control)
}
