use gpui_kit::component::{Theme, h_flex, v_flex};
use gpui_kit::{prelude::*, *};
use wenter_core::text::Text;

use crate::{
    agent_status::AgentStatus,
    components::{
        accent_picker::AccentPicker,
        navigation::Navigation,
        preset_list::{PresetList, SizesOf},
        status_banner::StatusBanner,
        window_bar::WindowBar,
    },
    pages::{self, PageId, apps::AppsPage, triggers::TriggersPage},
    store::{Replaced, Store},
    theme, window_size,
};

pub struct SettingsRoot {
    page: PageId,
    triggers: TriggersPage,
    presets: Entity<PresetList>,
    apps: Entity<AppsPage>,
    accent: Entity<AccentPicker>,
    agent: Entity<AgentStatus>,
    /// The language on display.
    text: &'static Text,
    /// The size the window was last given.
    size: Size<Pixels>,
    _subscriptions: [Subscription; 6],
}

impl SettingsRoot {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        theme::apply_to_window(window, cx);
        window.on_window_should_close(cx, |_, cx| {
            Store::save_now(cx);
            true
        });
        let agent = cx.new(AgentStatus::new);
        Self {
            page: PageId::Triggers,
            triggers: TriggersPage::new(window, cx),
            presets: cx.new(|cx| PresetList::new(SizesOf::AllApps, window, cx)),
            apps: cx.new(AppsPage::new),
            accent: cx.new(|cx| AccentPicker::new(window, cx)),
            text: Store::text(cx),
            size: window_size::current(cx),
            _subscriptions: [
                cx.observe(&Store::global(cx), Self::on_store_changed),
                cx.subscribe_in(&Store::global(cx), window, Self::on_replaced),
                cx.observe_global_in::<Theme>(window, Self::on_theme_changed),
                window.observe_window_appearance(|_, cx| theme::apply_soon(cx)),
                cx.observe(&agent, Self::on_agent_changed),
                cx.observe_window_activation(window, Self::on_activation),
            ],
            agent,
        }
    }

    fn on_store_changed(&mut self, _: Entity<Store>, cx: &mut Context<Self>) {
        self.text = Store::text(cx);
        cx.notify();
    }

    fn on_agent_changed(&mut self, agent: Entity<AgentStatus>, cx: &mut Context<Self>) {
        if agent.read(cx).is_running() {
            Store::global(cx).update(cx, Store::agent_started);
        }
        cx.notify();
    }

    /// Windows' settings may have changed meanwhile without an event.
    fn on_activation(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let active = window.is_window_active();
        self.agent
            .update(cx, |agent, cx| agent.set_watched(active, cx));
        if active {
            cx.defer(theme::reload);
        }
    }

    /// These hold what was typed into them, so they start again.
    fn on_replaced(
        &mut self,
        _: &Entity<Store>,
        _: &Replaced,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.triggers = TriggersPage::new(window, cx);
        self.presets = cx.new(|cx| PresetList::new(SizesOf::AllApps, window, cx));
        self.accent = cx.new(|cx| AccentPicker::new(window, cx));
        cx.notify();
    }

    /// Larger text needs a larger window, and the user can't resize it.
    fn on_theme_changed(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let size = window_size::current(cx);
        if size != self.size {
            self.size = size;
            window.resize(size);
        }
    }

    fn render_page(&self, cx: &App) -> AnyElement {
        let page = match self.page {
            // It keeps track of which apps are open.
            PageId::Apps => return self.apps.clone().into_any_element(),
            PageId::Triggers => self.triggers.render(&self.text.triggers, cx),
            PageId::Size => pages::size::page(&self.text.size, &self.presets, cx),
            PageId::Automatic => pages::automatic::page(&self.text.automatic, cx),
            PageId::Appearance => pages::appearance::page(&self.text.appearance, &self.accent, cx),
            PageId::General => pages::general::page(&self.text.general, cx),
        };
        page.into_any_element()
    }
}

impl Render for SettingsRoot {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let root = cx.weak_entity();
        let navigation = Navigation::new(self.page, move |page, cx| {
            let _ = root.update(cx, |root, cx| {
                root.page = page;
                cx.notify();
            });
        });
        v_flex()
            .size_full()
            .child(WindowBar)
            .child(StatusBanner {
                agent_running: self.agent.read(cx).is_running(),
            })
            .child(
                h_flex()
                    .flex_1()
                    .min_h_0()
                    .items_stretch()
                    .child(navigation)
                    .child(div().flex_1().min_w_0().child(self.render_page(cx))),
            )
    }
}

#[cfg(test)]
mod tests;
