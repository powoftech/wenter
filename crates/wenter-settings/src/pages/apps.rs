use std::rc::Rc;

use gpui_kit::assets::IconName;
use gpui_kit::component::{
    Disableable, Icon,
    button::Button,
    menu::{DropdownMenu, PopupMenu, PopupMenuItem},
};
use gpui_kit::{prelude::*, *};
use wenter_core::{
    config::{AppName, AppRule, AppSize, Config, MAX_APPS},
    text::AppsText,
};
use wenter_windows::{OpenApp, open_apps};

use super::named_switch;
use crate::{
    catalog::Catalog,
    components::{
        app_card::AppHeader,
        choice::Choice,
        page::{Group, Page},
        popup_button::popup_button,
        preset_list::{PresetList, SizesOf},
        setting_row::SettingRow,
    },
    store::{Replaced, Store},
};

/// The most of the list of open apps to show without scrolling.
const MENU_HEIGHT: Pixels = px(320.);

/// What Wenter does in each app.
pub struct AppsPage {
    /// The Add button's focus, which gets it back when an app is removed.
    add: FocusHandle,
    /// Made when the page is first shown.
    catalog: Option<Entity<Catalog>>,
    /// Apps whose settings are showing.
    open: Vec<AppName>,
    /// Editors for apps with their own sizes, made when they are first shown.
    sizes: Vec<(AppName, Entity<PresetList>)>,
    _on_replaced: Subscription,
}

impl AppsPage {
    pub fn new(cx: &mut Context<Self>) -> Self {
        Self {
            add: cx.focus_handle(),
            catalog: None,
            open: Vec::new(),
            sizes: Vec::new(),
            // These hold what was typed into them, so they start again.
            _on_replaced: cx.subscribe(&Store::global(cx), |this, _, _: &Replaced, cx| {
                this.sizes.clear();
                cx.notify();
            }),
        }
    }

    fn catalog(&mut self, cx: &mut Context<Self>) -> Entity<Catalog> {
        let make = || {
            let config = Store::config(cx).clone();
            cx.new(|cx| Catalog::load_all(&config, cx))
        };
        self.catalog.get_or_insert_with(make).clone()
    }

    fn is_open(&self, app: &AppName) -> bool {
        self.open.contains(app)
    }

    fn toggle(&mut self, app: &AppName, cx: &mut Context<Self>) {
        if self.is_open(app) {
            self.open.retain(|open| open != app);
        } else {
            self.open.push(app.clone());
        }
        cx.notify();
    }

    /// A new one shows its settings at once, since that is what comes next.
    fn add(&mut self, app: &OpenApp, cx: &mut Context<Self>) {
        self.catalog(cx)
            .update(cx, |catalog, cx| catalog.load_one(app, cx));
        let rule = AppRule::new(app.name.clone(), app.location.clone());
        Store::edit(cx, |config| config.apps.push(rule));
        self.open.push(app.name.clone());
        cx.notify();
    }

    fn remove(&mut self, app: &AppName, window: &mut Window, cx: &mut Context<Self>) {
        Store::edit(cx, |config| config.apps.retain(|rule| rule.name != *app));
        self.open.retain(|open| open != app);
        self.sizes.retain(|(name, _)| name != app);
        window.focus(&self.add, cx);
        cx.notify();
    }

    fn sizes(
        &mut self,
        app: &AppName,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Entity<PresetList> {
        if let Some((_, sizes)) = self.sizes.iter().find(|(name, _)| name == app) {
            return sizes.clone();
        }
        let sizes = cx.new(|cx| PresetList::new(SizesOf::App(app.clone()), window, cx));
        self.sizes.push((app.clone(), sizes.clone()));
        sizes
    }

    fn app(
        &mut self,
        text: &'static AppsText,
        rule: &AppRule,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Group {
        let name = &rule.name;
        let is_open = self.is_open(name);
        let (toggled, removed) = (name.clone(), name.clone());
        let (this, this_too) = (cx.weak_entity(), cx.weak_entity());
        let header = AppHeader::new(
            text,
            rule,
            self.catalog(cx).read(cx).get(name),
            is_open,
            move |_, cx| {
                let _ = this.update(cx, |this, cx| this.toggle(&toggled, cx));
            },
            move |window, cx| {
                let _ = this_too.update(cx, |this, cx| this.remove(&removed, window, cx));
            },
        );
        let group = Group::new().row(header);
        if !is_open {
            return group;
        }
        let group = group.row(size_choice(name, rule.size, text));
        let group = if rule.size == AppSize::Own {
            group.row(self.sizes(name, window, cx))
        } else {
            group
        };
        group
            .row(app_switch(
                name,
                text.new_windows,
                |rule| rule.new_windows,
                |rule, on| rule.new_windows = on,
                cx,
            ))
            .row(app_switch(
                name,
                text.restored_windows,
                |rule| rule.restored_windows,
                |rule, on| rule.restored_windows = on,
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

    fn add_button(
        &mut self,
        text: &'static AppsText,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let is_full = Store::config(cx).apps.len() >= MAX_APPS;
        let (this, catalog) = (cx.weak_entity(), self.catalog(cx));
        let button: Button = popup_button("add-app", &self.add)
            .icon(Icon::new(IconName::Plus))
            .label(text.add)
            .dropdown_caret(true)
            .disabled(is_full);
        button.dropdown_menu_with_anchor(Anchor::TopRight, move |menu, _, cx| {
            // Looked up each time the menu opens.
            let apps = not_listed(open_apps(), Store::config(cx));
            let catalog = catalog.read(cx);
            let named = apps
                .into_iter()
                .map(|app| (label(catalog.get(&app.name).name, &app.name), app))
                .collect();
            choices(menu, named, text, &this)
        })
    }
}

impl Render for AppsPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let text = &Store::text(cx).apps;
        let rules = Store::config(cx).apps.clone();
        let add = Group::new().row(SettingRow::new(
            text.intro,
            Some(text.intro_detail),
            self.add_button(text, cx),
        ));
        rules
            .iter()
            .fold(Page::new(text.title).group(add), |page, rule| {
                page.group(self.app(text, rule, window, cx))
            })
    }
}

fn not_listed(mut apps: Vec<OpenApp>, config: &Config) -> Vec<OpenApp> {
    apps.retain(|app| config.app(&app.name).is_none());
    apps
}

/// Tells apart apps that call themselves the same.
fn label(name: Option<SharedString>, file: &AppName) -> String {
    name.map_or_else(|| file.to_string(), |name| format!("{name} ({file})"))
}

fn choices(
    menu: PopupMenu,
    mut apps: Vec<(String, OpenApp)>,
    text: &'static AppsText,
    page: &WeakEntity<AppsPage>,
) -> PopupMenu {
    if apps.is_empty() {
        return menu.item(PopupMenuItem::new(text.none_open).disabled(true));
    }
    apps.sort_by_key(|(label, _)| label.to_lowercase());
    let menu = menu.max_h(MENU_HEIGHT).scrollable(true);
    apps.into_iter().fold(menu, |menu, (label, app)| {
        let page = page.clone();
        menu.item(PopupMenuItem::new(label).on_click(move |_, _, cx| {
            let _ = page.update(cx, |page, cx| page.add(&app, cx));
        }))
    })
}

fn size_choice(name: &AppName, current: AppSize, text: &'static AppsText) -> SettingRow {
    let app = name.clone();
    let control = Choice {
        title: format!("{name}: {}", text.size).into(),
        options: [AppSize::Shared, AppSize::Keep, AppSize::Own]
            .map(|size| (size, (text.size_name)(size)))
            .to_vec(),
        current,
        disabled: false,
        on_choose: Rc::new(move |size, _, cx| {
            Store::edit(cx, |config| choose_size(config, &app, size));
        }),
    };
    SettingRow::new(text.size, None, control)
}

/// Own sizes start as a copy of the ones the app had until now.
fn choose_size(config: &mut Config, app: &AppName, size: AppSize) {
    let shared = config.size.presets.clone();
    if let Some(rule) = config.app_mut(app) {
        rule.size = size;
        if size == AppSize::Own && rule.presets.is_empty() {
            rule.presets = shared;
        }
    }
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
    use wenter_core::config::{AppName, AppRule, AppSize, Config, Preset};
    use wenter_windows::OpenApp;

    use super::{choose_size, label, not_listed};

    #[test]
    fn listed_apps_are_not_offered_again() {
        let mut config = Config::default();
        config
            .apps
            .push(AppRule::new(AppName::new("Chrome.exe"), None));
        let open = ["chrome.exe", "notepad.exe"].map(|name| OpenApp {
            name: AppName::new(name),
            location: None,
        });
        let offered = not_listed(open.to_vec(), &config);
        assert_eq!(offered, [open[1].clone()]);
    }

    #[test]
    fn apps_are_offered_by_name_and_file() {
        let file = AppName::new("chrome.exe");
        assert_eq!(label(None, &file), "chrome.exe");
        let named = label(Some("Google Chrome".into()), &file);
        assert_eq!(named, "Google Chrome (chrome.exe)");
    }

    #[test]
    fn own_sizes_start_from_the_shared_ones_and_are_kept() {
        let app = AppName::new("a.exe");
        let mut config = Config::default();
        config.apps.push(AppRule::new(app.clone(), None));
        choose_size(&mut config, &app, AppSize::Own);
        assert_eq!(config.apps[0].presets, config.size.presets);
        config.apps[0].presets = vec![Preset::pixels(800, 600)];
        for size in [AppSize::Shared, AppSize::Own] {
            choose_size(&mut config, &app, size);
            assert_eq!(config.apps[0].presets, [Preset::pixels(800, 600)]);
        }
    }
}
