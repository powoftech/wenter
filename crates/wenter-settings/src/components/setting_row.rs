//! One setting: what it is, and the control that changes it.

use std::rc::Rc;

use gpui_kit::{
    component::{
        ActiveTheme, Icon as Drawing, h_flex, label::Label, live_region::LiveRegion, v_flex,
    },
    prelude::*,
    *,
};

use super::icons::Icon;
use crate::theme::{TypeScale, scaled};

const ICON_SIZE: f32 = 20.;
/// How far an icon and the gap after it move the text.
pub(super) const TEXT_INDENT: f32 = ICON_SIZE + 16.;

type OnPress = Rc<dyn Fn(&mut Window, &mut App)>;

/// Goes into a [`Card`](super::card::Card) or an
/// [`Expander`](super::expander::Expander).
#[derive(IntoElement)]
pub struct SettingRow {
    id: ElementId,
    icon: Option<AnyElement>,
    title: SharedString,
    detail: Option<SharedString>,
    control: Option<AnyElement>,
    below: Option<AnyElement>,
    error: Option<SharedString>,
    on_press: Option<OnPress>,
}

impl SettingRow {
    pub fn new(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            icon: None,
            title: title.into(),
            detail: None,
            control: None,
            below: None,
            error: None,
            on_press: None,
        }
    }

    pub fn icon(self, icon: Icon) -> Self {
        self.picture(Drawing::new(icon).size(scaled(ICON_SIZE)))
    }

    /// Anything as large as an icon.
    pub fn picture(mut self, picture: impl IntoElement) -> Self {
        self.icon = Some(picture.into_any_element());
        self
    }

    pub fn detail(mut self, detail: impl Into<SharedString>) -> Self {
        self.detail = Some(detail.into());
        self
    }

    pub fn control(mut self, control: impl IntoElement) -> Self {
        self.control = Some(control.into_any_element());
        self
    }

    /// For a control that needs the whole width.
    pub fn below(mut self, control: impl IntoElement) -> Self {
        self.below = Some(control.into_any_element());
        self
    }

    /// Says what is wrong with this setting.
    pub fn error(mut self, error: Option<impl Into<SharedString>>) -> Self {
        self.error = error.map(Into::into);
        self
    }

    /// Makes the text react to the mouse. The keyboard and screen readers need
    /// a control that does the same.
    pub(super) fn on_press(mut self, on_press: OnPress) -> Self {
        self.on_press = Some(on_press);
        self
    }

    pub(super) fn title(&self) -> SharedString {
        self.title.clone()
    }

    /// Adds something after the control.
    pub(super) fn trailing(mut self, trailing: impl IntoElement) -> Self {
        let control = h_flex().gap_3().children(self.control).child(trailing);
        self.control = Some(control.into_any_element());
        self
    }
}

impl RenderOnce for SettingRow {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let texts = v_flex()
            .flex_1()
            .min_w_0()
            .child(Label::new(self.title.clone()).type_body())
            .when_some(self.detail.clone(), |this, detail| {
                this.child(
                    Label::new(detail)
                        .type_caption()
                        .text_color(theme.muted_foreground),
                )
            })
            .when_some(self.error, |this, error| {
                this.child(
                    LiveRegion::new("error", error)
                        .assertive()
                        .type_caption()
                        .text_color(theme.danger),
                )
            });
        // The text of a wide control lines up with the title.
        let indent = self.icon.as_ref().map(|_| scaled(TEXT_INDENT));
        let what = h_flex()
            .id("what")
            .flex_1()
            .min_w_0()
            .gap_4()
            .children(self.icon.map(|icon| div().flex_shrink_0().child(icon)))
            .child(texts)
            .when_some(self.on_press, |this, on_press| {
                this.on_click(move |_, window, cx| on_press(window, cx))
            });
        v_flex()
            .id(self.id)
            .role(Role::Group)
            .aria_label(self.title)
            .when_some(self.detail, |this, detail| this.aria_description(detail))
            .w_full()
            .justify_center()
            .px_4()
            .py_3()
            .gap_3()
            .child(
                h_flex().w_full().gap_4().child(what).children(
                    self.control
                        .map(|control| div().flex_shrink_0().child(control)),
                ),
            )
            .children(self.below.map(|control| {
                div()
                    .when_some(indent, |this, indent| this.pl(indent))
                    .child(control)
            }))
    }
}
