use gpui_kit::component::{ActiveTheme, button::Button, label::Label};
use gpui_kit::{prelude::*, *};
use wenter_core::text::{AppearanceText, GeneralText, Language, LanguageChoice};

use super::{choice, toggle};
use crate::{
    components::{
        card::Card,
        icons::Icon,
        page::{Page, Section},
        press::Press,
        restore_button::RestoreButton,
        setting_row::SettingRow,
        theme_picker::ThemePicker,
    },
    store::Store,
    theme::{self, TypeScale},
};

/// Wenter itself: how it looks, when it starts, and its settings file.
pub struct GeneralPage {
    _on_store_change: Subscription,
}

impl GeneralPage {
    pub fn new(cx: &mut Context<Self>) -> Self {
        Self {
            _on_store_change: cx.observe(&Store::global(cx), |_, _, cx| cx.notify()),
        }
    }
}

impl Render for GeneralPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let text = Store::text(cx);
        Page::new(text.general.title)
            .child(appearance(&text.appearance, cx))
            .child(start(&text.general, cx))
            .child(about(&text.general, cx))
    }
}

fn appearance(text: &'static AppearanceText, cx: &App) -> Section {
    Section::titled(text.title, None)
        .when(theme::is_contrast(cx), |section| {
            section.child(Card(
                SettingRow::new("contrast", text.contrast_theme)
                    .icon(Icon::Accessibility)
                    .detail(text.contrast_theme_detail),
            ))
        })
        .child(Card(
            SettingRow::new("mode", text.mode)
                .icon(Icon::DarkTheme)
                .detail(text.mode_detail)
                .below(ThemePicker(text)),
        ))
}

fn start(text: &'static GeneralText, cx: &App) -> Section {
    let language_name = |choice| match choice {
        LanguageChoice::System => text.language_system,
        LanguageChoice::English => Language::English.name(),
        LanguageChoice::Vietnamese => Language::Vietnamese.name(),
    };
    let start_at_login = toggle(
        text.start_at_login,
        |config| config.general.start_at_login,
        |config, on| config.general.start_at_login = on,
        cx,
    );
    let open_settings = toggle(
        text.open_settings_on_start,
        |config| config.general.open_settings_on_start,
        |config, on| config.general.open_settings_on_start = on,
        cx,
    );
    let language = choice(
        text.language,
        LanguageChoice::ALL
            .map(|choice| (choice, language_name(choice)))
            .to_vec(),
        |config| config.general.language,
        |config, language| config.general.language = language,
        cx,
    );
    Section::titled(text.start, None)
        .child(Card(
            SettingRow::new("start-at-login", text.start_at_login)
                .icon(Icon::Power)
                .detail(text.start_at_login_detail)
                .control(start_at_login),
        ))
        .child(Card(
            SettingRow::new("open-settings", text.open_settings_on_start)
                .icon(Icon::Open)
                .detail(text.open_settings_on_start_detail)
                .control(open_settings),
        ))
        .child(Card(
            SettingRow::new("language", text.language)
                .icon(Icon::Language)
                .control(language),
        ))
}

fn about(text: &'static GeneralText, cx: &App) -> Section {
    let version = Label::new(env!("CARGO_PKG_VERSION"))
        .type_body()
        .text_color(cx.theme().muted_foreground);
    let open_file = Button::new("open-file")
        .label(text.open_file)
        .accessibility_label(text.open_file_button)
        .on_press(|_, _, cx| {
            Store::global(cx).update(cx, |store, cx| store.open_file(cx));
        });
    Section::titled(text.about, None)
        .child(Card(
            SettingRow::new("file", text.file)
                .icon(Icon::File)
                .detail(text.file_detail)
                .control(open_file),
        ))
        .child(Card(
            SettingRow::new("restore", text.restore)
                .icon(Icon::Reset)
                .detail(text.restore_detail)
                .control(RestoreButton(text)),
        ))
        .child(Card(
            SettingRow::new("version", text.version)
                .icon(Icon::Info)
                .detail(text.icons)
                .control(version),
        ))
}
