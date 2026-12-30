//! The window: a title bar, the navigation pane and the page it selects.

use gpui_kit::component::{ActiveTheme, h_flex, v_flex};
use gpui_kit::{prelude::*, *};
use wenter_core::{config::SidebarState, text::Text};

use crate::{
    agent_status::AgentStatus,
    components::{
        navigation::Navigation, page::content_layer, status_banner::StatusBanner,
        title_bar::TitleBar,
    },
    pages::{
        PageId, apps::AppsPage, automatic::AutomaticPage, general::GeneralPage, size::SizePage,
        triggers::TriggersPage,
    },
    store::{Problem, Store},
    theme::{self, TypeScale, scaled},
};

/// Narrower windows start with the navigation pane reduced to icons.
const NARROW: f32 = 1000.;

/// Opens a page from the keyboard.
#[derive(Clone, PartialEq, Action)]
#[action(namespace = wenter, no_json)]
struct ShowPage(PageId);

/// For each page, in order.
const PAGE_KEYS: [&str; PageId::ALL.len()] = ["ctrl-1", "ctrl-2", "ctrl-3", "ctrl-4", "ctrl-5"];

pub fn bind_keys(cx: &mut App) {
    let pages = PAGE_KEYS.into_iter().zip(PageId::ALL);
    cx.bind_keys(pages.map(|(keys, page)| KeyBinding::new(keys, ShowPage(page), None)));
}

pub struct SettingsRoot {
    page: PageId,
    triggers: Entity<TriggersPage>,
    size: Entity<SizePage>,
    automatic: Entity<AutomaticPage>,
    apps: Entity<AppsPage>,
    general: Entity<GeneralPage>,
    agent: Entity<AgentStatus>,
    /// What this view shows of the store.
    shown: Shown,
    /// Whether the navigation pane was opened in a narrow window.
    narrow_navigation_open: bool,
    /// Has focus when nothing else does, so that shortcuts work.
    focus: FocusHandle,
    _subscriptions: [Subscription; 5],
}

/// Everything else belongs to a page, which follows the store by itself.
#[derive(Clone)]
struct Shown {
    text: &'static Text,
    sidebar: SidebarState,
    problem: Option<Problem>,
}

impl Shown {
    fn current(cx: &App) -> Self {
        Self {
            text: Store::text(cx),
            sidebar: Store::config(cx).appearance.sidebar,
            problem: Store::global(cx).read(cx).problem().cloned(),
        }
    }

    fn is_same(&self, other: &Self) -> bool {
        std::ptr::eq(self.text, other.text)
            && self.sidebar == other.sidebar
            && self.problem == other.problem
    }
}

impl SettingsRoot {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        theme::apply_to_window(window, cx);
        let focus = cx.focus_handle();
        focus.focus(window, cx);
        let agent = cx.new(AgentStatus::new);
        Self {
            page: PageId::Triggers,
            triggers: cx.new(|cx| TriggersPage::new(window, cx)),
            size: cx.new(|cx| SizePage::new(window, cx)),
            automatic: cx.new(AutomaticPage::new),
            apps: cx.new(|cx| AppsPage::new(window, cx)),
            general: cx.new(GeneralPage::new),
            shown: Shown::current(cx),
            narrow_navigation_open: false,
            _subscriptions: [
                cx.observe(&Store::global(cx), Self::on_store_changed),
                window.observe_window_appearance(|_, cx| theme::apply_soon(cx)),
                cx.observe(&agent, Self::on_agent_changed),
                cx.observe_window_activation(window, Self::on_activation),
                // Shortcuts would stop working once a focused control is gone.
                cx.on_focus_lost(window, |this, window, cx| this.focus.focus(window, cx)),
            ],
            agent,
            focus,
        }
    }

    fn on_store_changed(&mut self, _: Entity<Store>, cx: &mut Context<Self>) {
        let shown = Shown::current(cx);
        if !shown.is_same(&self.shown) {
            self.shown = shown;
            cx.notify();
        }
    }

    fn on_agent_changed(&mut self, agent: Entity<AgentStatus>, cx: &mut Context<Self>) {
        if agent.read(cx).is_running() {
            Store::global(cx).update(cx, Store::agent_started);
        }
        cx.notify();
    }

    fn on_activation(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let active = window.is_window_active();
        self.agent
            .update(cx, |agent, cx| agent.set_watched(active, cx));
        if active {
            // Windows' settings may have changed meanwhile without an event.
            cx.defer(theme::reload);
        }
        // The title bar is dimmed in the background.
        cx.notify();
    }

    fn show(&mut self, page: PageId, window: &mut Window, cx: &mut Context<Self>) {
        if self.page != page {
            self.page = page;
            // The focused control may be on the page that just closed.
            if !window.last_input_was_keyboard() {
                self.focus.focus(window, cx);
            }
            cx.notify();
        }
    }

    fn is_narrow(window: &Window) -> bool {
        window.viewport_size().width < scaled(NARROW).to_pixels(window.rem_size())
    }

    fn is_navigation_open(&self, window: &Window, cx: &App) -> bool {
        if Self::is_narrow(window) {
            self.narrow_navigation_open
        } else {
            Store::config(cx).appearance.sidebar == SidebarState::Expanded
        }
    }

    fn toggle_navigation(&mut self, window: &Window, cx: &mut Context<Self>) {
        let open = !self.is_navigation_open(window, cx);
        if Self::is_narrow(window) {
            self.narrow_navigation_open = open;
            cx.notify();
        } else {
            Store::edit(cx, |config| {
                config.appearance.sidebar = if open {
                    SidebarState::Expanded
                } else {
                    SidebarState::Collapsed
                };
            });
        }
    }

    fn page(&self) -> AnyElement {
        match self.page {
            PageId::Triggers => self.triggers.clone().into_any_element(),
            PageId::Size => self.size.clone().into_any_element(),
            PageId::Automatic => self.automatic.clone().into_any_element(),
            PageId::Apps => self.apps.clone().into_any_element(),
            PageId::General => self.general.clone().into_any_element(),
        }
    }
}

impl Render for SettingsRoot {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let is_open = self.is_navigation_open(window, cx);
        let (root, root_too) = (cx.weak_entity(), cx.weak_entity());
        let title_bar = TitleBar::new(&self.shown.text.window, is_open, move |window, cx| {
            let _ = root.update(cx, |root, cx| root.toggle_navigation(window, cx));
        });
        let navigation = Navigation::new(self.page, is_open, move |page, window, cx| {
            let _ = root_too.update(cx, |root, cx| root.show(page, window, cx));
        });
        v_flex()
            .size_full()
            .type_body()
            .text_color(cx.theme().foreground)
            .track_focus(&self.focus)
            .on_action(cx.listener(|this, ShowPage(page): &ShowPage, window, cx| {
                this.show(*page, window, cx);
            }))
            .child(title_bar)
            .child(
                h_flex()
                    .flex_1()
                    .min_h_0()
                    .items_stretch()
                    .child(navigation)
                    .child(
                        content_layer(cx)
                            .child(StatusBanner {
                                agent_running: self.agent.read(cx).is_running(),
                            })
                            .child(div().flex_1().min_h_0().child(self.page())),
                    ),
            )
    }
}

#[cfg(test)]
mod tests;
