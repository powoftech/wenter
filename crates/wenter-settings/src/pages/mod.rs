pub mod appearance;
pub mod apps;
pub mod automatic;
pub mod general;
pub mod size;
pub mod triggers;

use gpui_kit::{App, SharedString};
use std::rc::Rc;

use gpui_kit::assets::IconName;
use gpui_kit::component::{Disableable, switch::Switch};
use wenter_core::{config::Config, text::Text};

use crate::{
    components::{choice::Choice, setting_row::SettingRow},
    store::Store,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PageId {
    Triggers,
    Size,
    Automatic,
    Apps,
    Appearance,
    General,
}

impl PageId {
    pub const ALL: [Self; 6] = [
        Self::Triggers,
        Self::Size,
        Self::Automatic,
        Self::Apps,
        Self::Appearance,
        Self::General,
    ];

    pub fn title(self, text: &'static Text) -> &'static str {
        match self {
            Self::Triggers => text.triggers.title,
            Self::Size => text.size.title,
            Self::Automatic => text.automatic.title,
            Self::Apps => text.apps.title,
            Self::Appearance => text.appearance.title,
            Self::General => text.general.title,
        }
    }

    pub fn icon(self) -> IconName {
        match self {
            Self::Triggers => IconName::Keyboard,
            Self::Size => IconName::Maximize,
            Self::Automatic => IconName::AppWindow,
            Self::Apps => IconName::LayoutGrid,
            Self::Appearance => IconName::Palette,
            Self::General => IconName::Settings,
        }
    }
}

/// A switch bound to one yes-or-no setting.
fn switch(
    title: &'static str,
    detail: Option<&'static str>,
    disabled: bool,
    get: fn(&Config) -> bool,
    set: fn(&mut Config, bool),
    cx: &App,
) -> SettingRow {
    named_switch(title, title, detail, disabled, get, set, cx)
}

/// A switch that a screen reader calls `name`, for titles that repeat.
fn named_switch(
    name: impl Into<SharedString>,
    title: &'static str,
    detail: Option<&'static str>,
    disabled: bool,
    get: impl Fn(&Config) -> bool,
    set: impl Fn(&mut Config, bool) + 'static,
    cx: &App,
) -> SettingRow {
    SettingRow::new(
        title,
        detail,
        bare_switch(name, get, set, cx).disabled(disabled),
    )
}

/// A switch bound to one yes-or-no setting, without its row.
fn bare_switch(
    name: impl Into<SharedString>,
    get: impl Fn(&Config) -> bool,
    set: impl Fn(&mut Config, bool) + 'static,
    cx: &App,
) -> Switch {
    Switch::new("switch")
        .accessibility_label(name)
        .checked(get(Store::config(cx)))
        .on_click(move |on, _, cx| Store::edit(cx, |config| set(config, *on)))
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
    named_choice(title, title, options, disabled, get, set, cx)
}

/// A drop-down that a screen reader calls `name`, for titles that repeat.
fn named_choice<T: Copy + PartialEq + 'static>(
    name: impl Into<SharedString>,
    title: &'static str,
    options: Vec<(T, &'static str)>,
    disabled: bool,
    get: fn(&Config) -> T,
    set: fn(&mut Config, T),
    cx: &App,
) -> SettingRow {
    let control = Choice {
        title: name.into(),
        options,
        current: get(Store::config(cx)),
        disabled,
        on_choose: Rc::new(move |option, _, cx| Store::edit(cx, |config| set(config, option))),
    };
    SettingRow::new(title, None, control)
}
