use gpui_kit::component::{
    ActiveTheme, Icon, IconName, Sizable, StyledExt, button::Button, h_flex,
    live_region::LiveRegion,
};
use gpui_kit::{prelude::*, *};

use crate::store::{Problem, Store};

/// Appears only when something needs attention.
#[derive(IntoElement)]
pub struct StatusBanner {
    pub agent_running: bool,
}

struct Notice {
    title: &'static str,
    detail: SharedString,
    can_start: bool,
}

impl Notice {
    fn current(store: &Store, agent_running: bool) -> Option<Self> {
        let text = store.text;
        let banner = &text.banner;
        let notice = |title, detail: SharedString| Self {
            title,
            detail,
            can_start: false,
        };
        match store.problem() {
            Some(Problem::Unreadable) => {
                Some(notice(banner.unreadable, banner.unreadable_detail.into()))
            }
            Some(Problem::NotReloaded) => {
                Some(notice(banner.unreadable, banner.not_reloaded_detail.into()))
            }
            Some(Problem::NotSaved(reason)) => Some(notice(banner.not_saved, reason.clone())),
            Some(Problem::AgentNotStarted) => {
                Some(notice(banner.not_started, text.reinstall.into()))
            }
            None if !agent_running => Some(Self {
                can_start: true,
                ..notice(banner.not_running, banner.not_running_detail.into())
            }),
            None => None,
        }
    }
}

impl RenderOnce for StatusBanner {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let store = Store::global(cx).read(cx);
        let start = store.text.banner.start;
        let notice = Notice::current(store, self.agent_running);
        div().when_some(notice, |this, notice| {
            this.px_4().pb_3().child(
                h_flex()
                    .gap_3()
                    .px_4()
                    .py_3()
                    .rounded(cx.theme().radius)
                    .border_1()
                    .border_color(cx.theme().border)
                    .bg(cx.theme().group_box)
                    .child(Icon::new(IconName::TriangleAlert).text_color(cx.theme().warning))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .text_sm()
                            .child(LiveRegion::new("notice-title", notice.title).font_semibold())
                            .child(
                                LiveRegion::new("notice-detail", notice.detail)
                                    .text_color(cx.theme().muted_foreground),
                            ),
                    )
                    .when(notice.can_start, |this| {
                        this.child(Button::new("start-agent").label(start).small().on_click(
                            |_, _, cx| {
                                Store::global(cx).update(cx, |store, cx| store.start_agent(cx));
                            },
                        ))
                    }),
            )
        })
    }
}
