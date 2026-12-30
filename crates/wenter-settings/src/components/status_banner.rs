use gpui_kit::component::button::Button;
use gpui_kit::{prelude::*, *};

use super::{
    info_bar::{InfoBar, Severity},
    press::Press,
};
use crate::store::{Problem, Store};

/// Appears only when something needs attention.
#[derive(IntoElement)]
pub struct StatusBanner {
    pub agent_running: bool,
}

impl RenderOnce for StatusBanner {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let bar = current(Store::global(cx).read(cx), self.agent_running);
        div().children(bar.map(|bar| div().px_6().pt_4().child(bar)))
    }
}

fn current(store: &Store, agent_running: bool) -> Option<InfoBar> {
    let text = &store.text.banner;
    let bar = match store.problem() {
        Some(Problem::Unreadable) => {
            InfoBar::new(Severity::Error, text.unreadable, text.unreadable_detail)
        }
        Some(Problem::NotReloaded) => {
            InfoBar::new(Severity::Error, text.unreadable, text.not_reloaded_detail)
        }
        Some(Problem::NotSaved(reason)) => {
            InfoBar::new(Severity::Error, text.not_saved, reason.clone())
        }
        Some(Problem::AgentNotStarted) => {
            InfoBar::new(Severity::Error, text.not_started, store.text.reinstall)
        }
        None if !agent_running => {
            let start = Button::new("start-agent")
                .label(text.start)
                .on_press(|_, _, cx| {
                    Store::global(cx).update(cx, |store, cx| store.start_agent(cx));
                });
            InfoBar::new(Severity::Warning, text.not_running, text.not_running_detail).action(start)
        }
        None => return None,
    };
    Some(bar)
}
