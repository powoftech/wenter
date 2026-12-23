use gpui_kit::assets::IconName;
use gpui_kit::component::{
    Disableable, Icon, Sizable,
    button::{Button, ButtonVariants},
    menu::{DropdownMenu, PopupMenu, PopupMenuItem},
};
use gpui_kit::{prelude::*, *};
use wenter_core::{
    config::{AppName, AppRule, Config, MAX_APPS},
    text::AppsText,
};
use wenter_windows::open_apps;

use super::named_switch;
use crate::{
    components::{
        page::{Group, Page},
        popup_button::popup_button,
        setting_row::SettingRow,
    },
    store::Store,
};

/// The most of the list of open apps to show without scrolling.
const MENU_HEIGHT: Pixels = px(320.);

/// What Wenter does in each app.
pub struct AppsPage {
    /// The Add button's focus, which gets it back when an app is removed.
    add: FocusHandle,
}

impl AppsPage {
    pub fn new(cx: &mut App) -> Self {
        Self {
            add: cx.focus_handle(),
        }
    }

    pub fn render(&self, text: &'static AppsText, cx: &App) -> Page {
        let apps = &Store::config(cx).apps;
        let add = Group::new().row(SettingRow::new(
            text.intro,
            Some(text.intro_detail),
            self.add_button(text, apps.len() < MAX_APPS),
        ));
        apps.iter()
            .fold(Page::new(text.title).group(add), |page, rule| {
                page.group(self.app(text, rule, cx))
            })
    }

    fn app(&self, text: &'static AppsText, rule: &AppRule, cx: &App) -> Group {
        let name = &rule.name;
        Group::new()
            .row(SettingRow::new(
                name.to_string(),
                None,
                self.remove_button(text, name),
            ))
            .row(app_switch(
                name,
                text.new_windows,
                |rule| rule.new_windows,
                |rule, on| rule.new_windows = on,
                cx,
            ))
            .row(app_switch(
                name,
                text.triggers,
                |rule| rule.triggers,
                |rule, on| rule.triggers = on,
                cx,
            ))
    }

    fn remove_button(&self, text: &'static AppsText, name: &AppName) -> Button {
        let (add, removed) = (self.add.clone(), name.clone());
        Button::new("remove-app")
            .icon(Icon::new(IconName::Trash))
            .ghost()
            .small()
            .tooltip((text.remove)(name))
            .on_click(move |_, window, cx| {
                Store::edit(cx, |config| config.apps.retain(|rule| rule.name != removed));
                window.focus(&add, cx);
            })
    }

    fn add_button(&self, text: &'static AppsText, enabled: bool) -> impl IntoElement {
        popup_button("add-app", &self.add)
            .icon(Icon::new(IconName::Plus))
            .label(text.add)
            .dropdown_caret(true)
            .disabled(!enabled)
            .dropdown_menu_with_anchor(Anchor::TopRight, move |menu, _, cx| {
                // Looked up each time the menu opens.
                choices(menu, not_listed(open_apps(), Store::config(cx)), text)
            })
    }
}

fn not_listed(mut apps: Vec<AppName>, config: &Config) -> Vec<AppName> {
    apps.retain(|app| config.app(app).is_none());
    apps
}

fn choices(menu: PopupMenu, apps: Vec<AppName>, text: &'static AppsText) -> PopupMenu {
    if apps.is_empty() {
        return menu.item(PopupMenuItem::new(text.none_open).disabled(true));
    }
    let menu = menu.max_h(MENU_HEIGHT).scrollable(true);
    apps.into_iter().fold(menu, |menu, app| {
        let label = app.to_string();
        menu.item(PopupMenuItem::new(label).on_click(move |_, _, cx| add(app.clone(), cx)))
    })
}

fn add(app: AppName, cx: &mut App) {
    Store::edit(cx, |config| config.apps.push(AppRule::new(app)));
}

/// A switch bound to one yes-or-no setting of an app.
fn app_switch(
    name: &AppName,
    title: &'static str,
    get: fn(&AppRule) -> bool,
    set: fn(&mut AppRule, bool),
    cx: &App,
) -> SettingRow {
    let (shown, changed) = (name.clone(), name.clone());
    named_switch(
        format!("{name}: {title}"),
        title,
        None,
        false,
        move |config| config.app(&shown).is_some_and(get),
        move |config, on| {
            if let Some(rule) = config.app_mut(&changed) {
                set(rule, on);
            }
        },
        cx,
    )
}

#[cfg(test)]
mod tests {
    use wenter_core::config::{AppName, AppRule, Config};

    use super::not_listed;

    #[test]
    fn listed_apps_are_not_offered_again() {
        let mut config = Config::default();
        config.apps.push(AppRule::new(AppName::new("Chrome.exe")));
        let open = ["chrome.exe", "notepad.exe"].map(AppName::new).to_vec();
        assert_eq!(not_listed(open, &config), [AppName::new("notepad.exe")]);
    }
}
