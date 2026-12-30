//! A message across the window about something that needs attention.

use gpui_kit::{
    component::{ActiveTheme, Icon as Drawing, h_flex, live_region::LiveRegion, v_flex},
    prelude::*,
    *,
};

use super::icons::Icon;
use crate::theme::{TypeScale, scaled};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Severity {
    Warning,
    Error,
}

#[derive(IntoElement)]
pub struct InfoBar {
    severity: Severity,
    title: SharedString,
    detail: SharedString,
    action: Option<AnyElement>,
}

impl InfoBar {
    pub fn new(
        severity: Severity,
        title: impl Into<SharedString>,
        detail: impl Into<SharedString>,
    ) -> Self {
        Self {
            severity,
            title: title.into(),
            detail: detail.into(),
            action: None,
        }
    }

    pub fn action(mut self, action: impl IntoElement) -> Self {
        self.action = Some(action.into_any_element());
        self
    }
}

impl RenderOnce for InfoBar {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let (icon, color) = match self.severity {
            Severity::Warning => (Icon::Warning, theme.warning),
            Severity::Error => (Icon::Error, theme.danger),
        };
        h_flex()
            .flex_shrink_0()
            .min_h(scaled(48.))
            .px_4()
            .py_2()
            .gap_4()
            .border_1()
            .border_color(theme.border)
            .rounded(theme.radius)
            .bg(color.opacity(0.08))
            .child(
                Drawing::new(icon)
                    .size(scaled(16.))
                    .flex_shrink_0()
                    .text_color(color),
            )
            .child(
                v_flex()
                    .flex_1()
                    .min_w_0()
                    .child(LiveRegion::new("notice-title", self.title).type_body_strong())
                    .child(
                        LiveRegion::new("notice-detail", self.detail)
                            .type_caption()
                            .text_color(theme.muted_foreground),
                    ),
            )
            .children(self.action)
    }
}
