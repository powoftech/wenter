use gpui_kit::component::{ActiveTheme, button::Button, label::Label};
use gpui_kit::{App, prelude::*};
use wenter_core::text::{GeneralText, Language, LanguageChoice};

use super::{choice, switch};
use crate::{
    components::{
        page::{Group, Page},
        restore_button::RestoreButton,
        setting_row::SettingRow,
    },
    store::Store,
};

pub fn page(text: &'static GeneralText, cx: &App) -> Page {
    let language_name = |choice| match choice {
        LanguageChoice::System => text.language_system,
        LanguageChoice::English => Language::English.name(),
        LanguageChoice::Vietnamese => Language::Vietnamese.name(),
    };
    Page::new(text.title)
        .group(
            Group::new()
                .row(switch(
                    text.start_at_login,
                    Some(text.start_at_login_detail),
                    false,
                    |config| config.general.start_at_login,
                    |config, on| config.general.start_at_login = on,
                    cx,
                ))
                .row(switch(
                    text.open_settings_on_start,
                    Some(text.open_settings_on_start_detail),
                    false,
                    |config| config.general.open_settings_on_start,
                    |config, on| config.general.open_settings_on_start = on,
                    cx,
                ))
                .row(choice(
                    text.language,
                    LanguageChoice::ALL
                        .map(|choice| (choice, language_name(choice)))
                        .to_vec(),
                    false,
                    |config| config.general.language,
                    |config, language| config.general.language = language,
                    cx,
                )),
        )
        .group(
            Group::new()
                .row(SettingRow::new(
                    text.version,
                    None,
                    Label::new(env!("CARGO_PKG_VERSION"))
                        .text_sm()
                        .text_color(cx.theme().muted_foreground),
                ))
                .row(SettingRow::new(
                    text.file,
                    Some(text.file_detail),
                    Button::new("open-file")
                        .label(text.open_file)
                        .accessibility_label(text.open_file_button)
                        .on_click(|_, _, cx| {
                            Store::global(cx).update(cx, |store, cx| store.open_file(cx));
                        }),
                ))
                .row(SettingRow::new(
                    text.restore,
                    Some(text.restore_detail),
                    RestoreButton(text),
                )),
        )
}
