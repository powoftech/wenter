use gpui_kit::component::{ActiveTheme, StyledExt, h_flex, label::Label, v_flex};
use gpui_kit::{prelude::*, *};

/// A setting: what it is on the left, its control on the right or below.
///
/// GPUI Kit's own row leaves the description out of the accessibility tree.
#[derive(IntoElement)]
pub struct SettingRow {
    title: SharedString,
    detail: Option<&'static str>,
    control: AnyElement,
    stacked: bool,
    heading: bool,
}

impl SettingRow {
    pub fn new(
        title: impl Into<SharedString>,
        detail: Option<&'static str>,
        control: impl IntoElement,
    ) -> Self {
        Self {
            title: title.into(),
            detail,
            control: control.into_any_element(),
            stacked: false,
            heading: false,
        }
    }

    /// Stands out, for a row that names the ones below it.
    pub fn heading(mut self) -> Self {
        self.heading = true;
        self
    }

    /// Puts a wide control below the text.
    pub fn stacked(mut self) -> Self {
        self.stacked = true;
        self
    }
}

impl RenderOnce for SettingRow {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let texts = v_flex()
            .min_w_0()
            .text_sm()
            .child(Label::new(self.title.clone()).when(self.heading, |this| this.font_semibold()))
            .when_some(self.detail, |this, detail| {
                this.child(Label::new(detail).text_color(cx.theme().muted_foreground))
            });
        let row = if self.stacked {
            v_flex().child(texts).child(self.control)
        } else {
            h_flex()
                .justify_between()
                .child(texts.flex_1())
                .child(div().flex_shrink_0().child(self.control))
        };
        row.id("row")
            .role(Role::Group)
            .aria_label(self.title)
            .when_some(self.detail, |this, detail| this.aria_description(detail))
            .w_full()
            .gap_3()
    }
}
