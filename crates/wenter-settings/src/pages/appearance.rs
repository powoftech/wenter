use gpui_kit::prelude::*;
use gpui_kit::{App, Empty, Entity};
use wenter_core::{config::ModeChoice, text::AppearanceText};

use super::choice;
use crate::{
    components::{
        accent_picker::AccentPicker,
        page::{Group, Page},
        setting_row::SettingRow,
    },
    theme,
};

pub fn page(text: &'static AppearanceText, accent: &Entity<AccentPicker>, cx: &App) -> Page {
    Page::new(text.title)
        .when(theme::is_contrast(cx), |page| {
            page.group(Group::new().row(SettingRow::new(
                text.contrast_theme,
                Some(text.contrast_theme_detail),
                Empty,
            )))
        })
        .group(
            Group::new()
                .row(choice(
                    text.mode,
                    ModeChoice::ALL
                        .map(|mode| (mode, (text.mode_name)(mode)))
                        .to_vec(),
                    false,
                    |config| config.appearance.mode,
                    |config, mode| config.appearance.mode = mode,
                    cx,
                ))
                .row(
                    SettingRow::new(text.accent, Some(text.accent_detail), accent.clone())
                        .stacked(),
                ),
        )
}
