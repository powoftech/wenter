//! Everything Wenter says, in each language. A language that misses a
//! text does not compile.

mod en;
mod vi;

use serde::{Deserialize, Serialize};

use crate::{
    config::{Action, AppRule, AppSize, AutoSize, ModeChoice, StoreError, TapKey},
    shortcut::{Shortcut, ShortcutError},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Language {
    English,
    Vietnamese,
}

/// The language setting.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum LanguageChoice {
    /// Whatever Windows uses.
    #[default]
    #[serde(rename = "system")]
    System,
    #[serde(rename = "en")]
    English,
    #[serde(rename = "vi")]
    Vietnamese,
}

pub struct Text {
    /// What to do when a program file is missing or broken.
    pub reinstall: &'static str,
    /// Buttons that step a number.
    pub decrease: &'static str,
    pub increase: &'static str,
    /// Next to a switch.
    pub on: &'static str,
    pub off: &'static str,
    pub store_error: fn(&StoreError) -> String,
    pub tray: TrayText,
    pub notice: NoticeText,
    pub window: WindowText,
    pub banner: BannerText,
    pub triggers: TriggersText,
    pub size: SizeText,
    pub automatic: AutomaticText,
    pub apps: AppsText,
    pub appearance: AppearanceText,
    pub general: GeneralText,
}

/// The notification area icon and its menu. `&` marks the access key.
pub struct TrayText {
    pub tip: &'static str,
    pub tip_paused: &'static str,
    pub pause: &'static str,
    pub resume: &'static str,
    pub settings: &'static str,
    pub exit: &'static str,
}

/// Notifications from the background program.
pub struct NoticeText {
    pub administrator_window: &'static str,
    pub administrator_window_detail: &'static str,
    pub key_taps_failed: &'static str,
    pub shortcut_taken: fn(Shortcut) -> String,
    pub shortcut_taken_detail: &'static str,
    pub settings_not_opened: &'static str,
    pub settings_not_applied: &'static str,
}

/// Around the pages of the settings window.
pub struct WindowText {
    pub minimize: &'static str,
    pub maximize: &'static str,
    /// Undoes that.
    pub restore: &'static str,
    pub close: &'static str,
    /// What a screen reader calls the list of pages.
    pub pages: &'static str,
    pub collapse_sidebar: &'static str,
    pub expand_sidebar: &'static str,
    /// Buttons that open and close a card, given its title.
    pub show_more: fn(&str) -> String,
    pub hide_more: fn(&str) -> String,
}

pub struct BannerText {
    pub unreadable: &'static str,
    pub unreadable_detail: &'static str,
    /// Instead of that, when a mistake was made while settings are open.
    pub not_reloaded_detail: &'static str,
    pub not_saved: &'static str,
    pub not_started: &'static str,
    pub not_running: &'static str,
    pub not_running_detail: &'static str,
    pub start: &'static str,
}

pub struct TriggersText {
    pub title: &'static str,
    pub key_taps: &'static str,
    pub key_taps_detail: &'static str,
    pub key: &'static str,
    pub key_name: fn(TapKey) -> &'static str,
    pub taps: &'static str,
    pub time_limit: &'static str,
    pub time_limit_detail: &'static str,
    pub shortcuts: &'static str,
    pub shortcuts_detail: &'static str,
    pub action: fn(Action) -> &'static str,
    pub action_detail: fn(Action) -> &'static str,
    pub recording: &'static str,
    pub shortcut_error: fn(&ShortcutError) -> String,
    /// The action that already has the keys.
    pub shortcut_shared: fn(Action) -> String,
}

pub struct SizeText {
    pub title: &'static str,
    pub resize: &'static str,
    pub resize_detail: &'static str,
    pub fixed_size: &'static str,
    pub fixed_size_detail: &'static str,
    pub label: &'static str,
    pub label_detail: &'static str,
    pub presets: &'static str,
    pub presets_detail: &'static str,
    pub preset: fn(usize) -> String,
    pub preset_width: fn(usize) -> String,
    pub preset_height: fn(usize) -> String,
    pub preset_unit: fn(usize) -> String,
    pub add: &'static str,
    /// What a screen reader calls the menu of a size.
    pub options: fn(usize) -> String,
    pub move_up: &'static str,
    pub move_down: &'static str,
    pub remove: &'static str,
}

pub struct AutomaticText {
    pub title: &'static str,
    pub new_windows: &'static str,
    pub new_windows_detail: &'static str,
    pub restored_windows: &'static str,
    pub restored_windows_detail: &'static str,
    pub size: &'static str,
    pub size_name: fn(AutoSize) -> &'static str,
    pub dialogs: &'static str,
    pub dialogs_detail: &'static str,
}

pub struct AppsText {
    pub title: &'static str,
    pub intro: &'static str,
    pub intro_detail: &'static str,
    pub add: &'static str,
    /// Instead of the list of open apps.
    pub none_open: &'static str,
    /// Instead of the list of exceptions.
    pub empty: &'static str,
    pub empty_detail: &'static str,
    pub size: &'static str,
    pub size_name: fn(AppSize) -> &'static str,
    pub new_windows: &'static str,
    pub restored_windows: &'static str,
    pub triggers: &'static str,
    /// What is different about an app, in a few words each.
    pub changes: fn(&AppRule) -> Vec<String>,
    pub remove: fn(&str) -> String,
}

pub struct AppearanceText {
    pub title: &'static str,
    /// Shown while a contrast theme decides the colors.
    pub contrast_theme: &'static str,
    pub contrast_theme_detail: &'static str,
    pub mode: &'static str,
    pub mode_detail: &'static str,
    pub mode_name: fn(ModeChoice) -> &'static str,
}

pub struct GeneralText {
    pub title: &'static str,
    /// Heading of the settings about starting.
    pub start: &'static str,
    /// Heading of the settings file and version.
    pub about: &'static str,
    pub start_at_login: &'static str,
    pub start_at_login_detail: &'static str,
    pub open_settings_on_start: &'static str,
    pub open_settings_on_start_detail: &'static str,
    pub language: &'static str,
    pub language_system: &'static str,
    pub version: &'static str,
    pub icons: &'static str,
    pub file: &'static str,
    pub file_detail: &'static str,
    pub open_file: &'static str,
    /// What a screen reader calls that button.
    pub open_file_button: &'static str,
    pub restore: &'static str,
    pub restore_detail: &'static str,
    pub restore_button: &'static str,
    pub restore_question: &'static str,
    pub restore_warning: &'static str,
    pub restore_confirm: &'static str,
    pub restore_cancel: &'static str,
}

/// The sizes of an app, one after the other.
fn sizes(rule: &AppRule) -> String {
    let sizes: Vec<_> = rule.presets.iter().map(ToString::to_string).collect();
    sizes.join(", ")
}

impl Language {
    pub const ALL: [Self; 2] = [Self::English, Self::Vietnamese];

    /// Picks from a tag such as `vi-VN`. Unknown languages get English.
    pub fn from_tag(tag: &str) -> Self {
        let primary = tag.split(['-', '_']).next().unwrap_or_default();
        if primary.eq_ignore_ascii_case("vi") {
            Self::Vietnamese
        } else {
            Self::English
        }
    }

    pub fn tag(self) -> &'static str {
        match self {
            Self::English => "en",
            Self::Vietnamese => "vi",
        }
    }

    /// Written in the language itself, so its readers can find it.
    pub fn name(self) -> &'static str {
        match self {
            Self::English => "English",
            Self::Vietnamese => "Tiếng Việt",
        }
    }

    pub fn text(self) -> &'static Text {
        match self {
            Self::English => &en::TEXT,
            Self::Vietnamese => &vi::TEXT,
        }
    }
}

impl LanguageChoice {
    pub const ALL: [Self; 3] = [Self::System, Self::English, Self::Vietnamese];

    pub fn language(self) -> Language {
        match self {
            Self::System => Language::from_tag(&sys_locale::get_locale().unwrap_or_default()),
            Self::English => Language::English,
            Self::Vietnamese => Language::Vietnamese,
        }
    }
}
