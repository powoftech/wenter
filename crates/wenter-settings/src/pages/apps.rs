use gpui_kit::{
    component::{
        Disableable, Icon as Drawing, Sizable,
        button::{Button, ButtonVariants},
        h_flex,
        menu::{DropdownMenu, PopupMenu, PopupMenuItem},
    },
    prelude::*,
    *,
};
use wenter_core::{
    config::{AppName, AppRule, AppSize, Config, MAX_APPS},
    text::AppsText,
};
use wenter_windows::OpenApp;

use super::toggle;
use crate::{
    catalog::{Catalog, Entry},
    components::{
        card::{Card, surface},
        choice::Choice,
        expander::Expander,
        icons::Icon,
        page::{Page, Section, empty_message},
        popup_button::popup_button,
        preset_list::{PresetList, SizesOf},
        press::Press,
        setting_row::SettingRow,
    },
    store::{Replaced, Store},
    theme::{TypeScale, scaled},
};

/// The most of the list of open apps to show without scrolling.
const MENU_HEIGHT: Pixels = px(320.);
const ICON_SIZE: f32 = 20.;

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
    _subscriptions: [Subscription; 3],
}

impl AppsPage {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let store = Store::global(cx);
        Self {
            add: cx.focus_handle(),
            catalog: None,
            open: Vec::new(),
            sizes: Vec::new(),
            _subscriptions: [
                cx.observe(&store, |_, _, cx| cx.notify()),
                // These hold what was typed into them, so they start again.
                cx.subscribe(&store, |this, _, _: &Replaced, cx| {
                    this.sizes.clear();
                    cx.notify();
                }),
                // Other apps may have opened or closed meanwhile.
                cx.observe_window_activation(window, |this, window, cx| {
                    if let Some(catalog) = &this.catalog
                        && window.is_window_active()
                    {
                        catalog.update(cx, Catalog::refresh);
                    }
                }),
            ],
        }
    }

    fn catalog(&mut self, cx: &mut Context<Self>) -> Entity<Catalog> {
        self.catalog
            .get_or_insert_with(|| {
                let catalog = cx.new(Catalog::new);
                cx.observe(&catalog, |_, _, cx| cx.notify()).detach();
                catalog
            })
            .clone()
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
    ) -> Expander {
        let name = &rule.name;
        let is_open = self.is_open(name);
        let entry = self.catalog(cx).read(cx).get(name);
        let (this, this_too) = (cx.weak_entity(), cx.weak_entity());
        let (toggled, removed) = (name.clone(), name.clone());
        let header = header(text, rule, entry, move |window, cx| {
            let _ = this_too.update(cx, |this, cx| this.remove(&removed, window, cx));
        });
        let expander = Expander::new(app_id(name), header, is_open, move |_, cx| {
            let _ = this.update(cx, |this, cx| this.toggle(&toggled, cx));
        });
        // Nobody sees the rest of a closed one, and there may be many.
        if !is_open {
            return expander;
        }
        expander
            .child(size_row(name, rule.size, text))
            .when(rule.size == AppSize::Own, |expander| {
                expander.child(self.sizes(name, window, cx))
            })
            .child(app_switch(
                "new-windows",
                name,
                text.new_windows,
                |rule| rule.new_windows,
                |rule, on| rule.new_windows = on,
                cx,
            ))
            .child(app_switch(
                "restored-windows",
                name,
                text.restored_windows,
                |rule| rule.restored_windows,
                |rule, on| rule.restored_windows = on,
                cx,
            ))
            .child(app_switch(
                "triggers",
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
            .icon(Drawing::new(Icon::Plus).size(scaled(16.)))
            .label(text.add)
            .dropdown_caret(true)
            .disabled(is_full);
        button.dropdown_menu_with_anchor(Anchor::TopRight, move |menu, _, cx| {
            let catalog = catalog.read(cx);
            let apps = not_listed(catalog.open_apps().to_vec(), Store::config(cx));
            let apps = apps
                .into_iter()
                .map(|app| (catalog.get(&app.name), app))
                .collect();
            choices(menu, apps, text, &this)
        })
    }
}

impl Render for AppsPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let text = &Store::text(cx).apps;
        let rules = Store::config(cx).apps.clone();
        let add = Card(
            SettingRow::new("add", text.intro)
                .icon(Icon::Apps)
                .detail(text.intro_detail)
                .control(self.add_button(text, cx)),
        );
        let apps: Vec<_> = rules
            .iter()
            .map(|rule| self.app(text, rule, window, cx))
            .collect();
        let empty = apps.is_empty().then(|| {
            surface(cx).child(empty_message(Icon::App, text.empty, text.empty_detail, cx))
        });
        Page::new(text.title)
            .child(Section::new().child(add))
            .child(Section::new().children(empty).children(apps))
    }
}

/// Windows ignores upper and lower case in file names.
fn app_id(name: &AppName) -> ElementId {
    ElementId::Name(name.as_str().to_lowercase().into())
}

fn app_icon(entry: &Entry) -> AnyElement {
    match entry.icon.clone() {
        Some(icon) => img(icon).size(scaled(ICON_SIZE)).into_any_element(),
        None => Drawing::new(Icon::App)
            .size(scaled(ICON_SIZE))
            .into_any_element(),
    }
}

/// Who the app is, what is different about it, and a button to remove it.
fn header(
    text: &'static AppsText,
    rule: &AppRule,
    entry: Entry,
    on_remove: impl Fn(&mut Window, &mut App) + 'static,
) -> SettingRow {
    let icon = app_icon(&entry);
    let file = rule.name.to_string();
    let (name, first) = match entry.name {
        Some(name) => (name, Some(file)),
        None => (file.into(), None),
    };
    let details: Vec<_> = first.into_iter().chain((text.changes)(rule)).collect();
    let remove = Button::new("remove-app")
        .icon(Drawing::new(Icon::Delete))
        .ghost()
        .small()
        .tooltip((text.remove)(&name))
        .on_press(move |_, window, cx| on_remove(window, cx));
    let row = SettingRow::new("header", name)
        .picture(icon)
        .control(remove);
    if details.is_empty() {
        row
    } else {
        row.detail(details.join(" · "))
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
    apps: Vec<(Entry, OpenApp)>,
    text: &'static AppsText,
    page: &WeakEntity<AppsPage>,
) -> PopupMenu {
    if apps.is_empty() {
        return menu.item(PopupMenuItem::new(text.none_open).disabled(true));
    }
    let mut apps: Vec<_> = apps
        .into_iter()
        .map(|(entry, app)| (label(entry.name.clone(), &app.name), entry, app))
        .collect();
    apps.sort_by_key(|(label, ..)| label.to_lowercase());
    let menu = menu.max_h(MENU_HEIGHT).scrollable(true);
    apps.into_iter().fold(menu, |menu, (label, entry, app)| {
        let page = page.clone();
        let shown = SharedString::from(label);
        let name = shown.clone();
        let item = PopupMenuItem::element(move |_, _| {
            h_flex()
                .gap_3()
                .type_body()
                .child(app_icon(&entry))
                .child(shown.clone())
        });
        menu.item(item.accessibility_label(name).on_click(move |_, _, cx| {
            let _ = page.update(cx, |page, cx| page.add(&app, cx));
        }))
    })
}

fn size_row(name: &AppName, current: AppSize, text: &'static AppsText) -> SettingRow {
    let app = name.clone();
    let size = Choice::new(
        format!("{name}: {}", text.size),
        [AppSize::Shared, AppSize::Keep, AppSize::Own]
            .map(|size| (size, (text.size_name)(size)))
            .to_vec(),
        current,
        move |size, _, cx| Store::edit(cx, |config| choose_size(config, &app, size)),
    );
    SettingRow::new("size", text.size).control(size)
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
    id: &'static str,
    name: &AppName,
    title: &'static str,
    get: fn(&AppRule) -> bool,
    set: fn(&mut AppRule, bool),
    cx: &App,
) -> SettingRow {
    let (shown, changed) = (name.clone(), name.clone());
    let on = toggle(
        format!("{name}: {title}"),
        move |config| config.app(&shown).is_some_and(get),
        move |config, on| {
            if let Some(rule) = config.app_mut(&changed) {
                set(rule, on);
            }
        },
        cx,
    );
    SettingRow::new(id, title).control(on)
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
