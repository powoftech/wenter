pub mod apps;
pub mod automatic;
pub mod general;
pub mod size;
pub mod triggers;

use gpui_kit::{App, SharedString};
use wenter_core::{config::Config, text::Text};

use crate::{
    components::{choice::Choice, icons::Icon, toggle::Toggle},
    store::Store,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PageId {
    Triggers,
    Size,
    Automatic,
    Apps,
    General,
}

impl PageId {
    pub const ALL: [Self; 5] = [
        Self::Triggers,
        Self::Size,
        Self::Automatic,
        Self::Apps,
        Self::General,
    ];

    pub fn title(self, text: &'static Text) -> &'static str {
        match self {
            Self::Triggers => text.triggers.title,
            Self::Size => text.size.title,
            Self::Automatic => text.automatic.title,
            Self::Apps => text.apps.title,
            Self::General => text.general.title,
        }
    }

    /// Filled while its page is open.
    pub fn icon(self, active: bool) -> Icon {
        let (outline, filled) = match self {
            Self::Triggers => (Icon::Keyboard, Icon::KeyboardFilled),
            Self::Size => (Icon::Resize, Icon::ResizeFilled),
            Self::Automatic => (Icon::Wand, Icon::WandFilled),
            Self::Apps => (Icon::Apps, Icon::AppsFilled),
            Self::General => (Icon::Settings, Icon::SettingsFilled),
        };
        if active { filled } else { outline }
    }

    /// At the bottom, away from the others.
    pub fn is_footer(self) -> bool {
        self == Self::General
    }
}

/// A switch bound to one yes-or-no setting. A screen reader calls it `name`.
fn toggle(
    name: impl Into<SharedString>,
    get: impl Fn(&Config) -> bool,
    set: impl Fn(&mut Config, bool) + 'static,
    cx: &App,
) -> Toggle {
    Toggle::new(name, get(Store::config(cx)), move |on, _, cx| {
        Store::edit(cx, |config| set(config, on));
    })
}

/// A drop-down bound to one setting. A screen reader calls it `name`.
fn choice<T: Copy + PartialEq + 'static>(
    name: impl Into<SharedString>,
    options: Vec<(T, &'static str)>,
    get: fn(&Config) -> T,
    set: fn(&mut Config, T),
    cx: &App,
) -> Choice<T> {
    let current = get(Store::config(cx));
    Choice::new(name, options, current, move |option, _, cx| {
        Store::edit(cx, |config| set(config, option));
    })
}
