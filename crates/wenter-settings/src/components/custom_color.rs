use gpui_kit::component::{
    ActiveTheme, Sizable, h_flex,
    input::{Input, InputEvent, InputState},
    label::Label,
    live_region::LiveRegion,
    popover::Popover,
    slider::{Slider, SliderEvent, SliderState},
    v_flex,
};
use gpui_kit::{prelude::*, *};
use wenter_core::config::{AccentChoice, Rgb};

use super::popup_button::{keyed_focus, popup_button};
use crate::{store::Store, theme};

/// How many flat pieces a slider's track is painted with.
const TRACK_STEPS: u8 = 64;

/// A button that opens an editor for any accent color.
pub struct CustomColor {
    /// Made on opening, so it starts from the color in use.
    editor: Option<Entity<ColorEditor>>,
    /// Where focus goes on opening, so the editor's name is read.
    focus: FocusHandle,
}

impl CustomColor {
    pub fn new(cx: &mut Context<Self>) -> Self {
        Self {
            editor: None,
            focus: cx.focus_handle(),
        }
    }

    fn set_open(&mut self, open: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.editor = open.then(|| cx.new(|cx| ColorEditor::new(window, cx)));
        cx.notify();
    }
}

impl Render for CustomColor {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let text = &Store::text(cx).appearance;
        let this = cx.weak_entity();
        Popover::new("custom-color")
            .anchor(Anchor::TopRight)
            .open(self.editor.is_some())
            .track_focus(&self.focus)
            .on_open_change(move |open, window, cx| {
                let _ = this.update(cx, |this, cx| this.set_open(*open, window, cx));
            })
            .trigger(
                popup_button(
                    "custom-color-button",
                    &keyed_focus("custom-color-button", window, cx),
                )
                .label(text.custom)
                .accessibility_label(text.custom_button),
            )
            .children(self.editor.clone().map(|editor| {
                div()
                    .id("editor")
                    .role(Role::Group)
                    .aria_label(text.custom_button)
                    .track_focus(&self.focus)
                    .child(editor)
            }))
    }
}

/// Hue, saturation and lightness sliders, and the color's code.
struct ColorEditor {
    /// Kept apart from the color, because gray has no hue to go back to.
    parts: Hsla,
    sliders: [Entity<SliderState>; 3],
    code: Entity<InputState>,
    code_is_wrong: bool,
    _subscriptions: Vec<Subscription>,
}

/// What each slider changes, in order.
#[derive(Clone, Copy)]
enum Part {
    Hue,
    Saturation,
    Lightness,
}

impl Part {
    const ALL: [Self; 3] = [Self::Hue, Self::Saturation, Self::Lightness];

    fn of(self, color: &mut Hsla) -> &mut f32 {
        match self {
            Self::Hue => &mut color.h,
            Self::Saturation => &mut color.s,
            Self::Lightness => &mut color.l,
        }
    }

    /// The end of the slider, in degrees or percent.
    fn max(self) -> f32 {
        match self {
            Self::Hue => 360.,
            Self::Saturation | Self::Lightness => 100.,
        }
    }

    fn value(self, mut color: Hsla) -> f32 {
        (*self.of(&mut color) * self.max()).round()
    }

    fn with(self, mut color: Hsla, value: f32) -> Hsla {
        *self.of(&mut color) = value / self.max();
        color
    }
}

impl ColorEditor {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let parts = theme::current_accent(cx);
        let sliders = Part::ALL.map(|part| {
            cx.new(|_| {
                SliderState::new()
                    .max(part.max())
                    .default_value(part.value(parts))
            })
        });
        let code = cx
            .new(|cx| InputState::new(window, cx).default_value(theme::to_rgb(parts).to_string()));
        let mut subscriptions = vec![cx.subscribe_in(&code, window, Self::on_code_event)];
        for (part, slider) in Part::ALL.into_iter().zip(&sliders) {
            subscriptions.push(cx.subscribe_in(slider, window, {
                move |this, _, event: &SliderEvent, window, cx| {
                    this.on_slider_event(part, event, window, cx);
                }
            }));
        }
        Self {
            parts,
            sliders,
            code,
            code_is_wrong: false,
            _subscriptions: subscriptions,
        }
    }

    fn color(&self) -> Rgb {
        theme::to_rgb(self.parts)
    }

    fn on_slider_event(
        &mut self,
        part: Part,
        event: &SliderEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match event {
            SliderEvent::Change(value) => {
                self.parts = part.with(self.parts, value.end());
                self.code_is_wrong = false;
                let color = self.color();
                self.code.update(cx, |code, cx| {
                    code.set_value(color.to_string(), window, cx);
                });
                Store::preview_accent(AccentChoice::Custom(color), cx);
            }
            SliderEvent::Release(_) => self.save(cx),
        }
        cx.notify();
    }

    fn on_code_event(
        &mut self,
        code: &Entity<InputState>,
        event: &InputEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let color = code.read(cx).value().parse::<Rgb>();
        match (event, color) {
            (InputEvent::Change, Ok(color)) => {
                self.code_is_wrong = false;
                if color != self.color() {
                    self.parts = theme::to_hsla(color);
                    for (part, slider) in Part::ALL.into_iter().zip(&self.sliders) {
                        let value = part.value(self.parts);
                        slider.update(cx, |slider, cx| slider.set_value(value, window, cx));
                    }
                    self.save(cx);
                }
            }
            // It is wrong until the last character is typed.
            (InputEvent::Change, Err(_)) => self.code_is_wrong = false,
            (InputEvent::PressEnter { .. } | InputEvent::Blur, Err(_)) => {
                self.code_is_wrong = true;
            }
            _ => return,
        }
        cx.notify();
    }

    fn save(&self, cx: &mut Context<Self>) {
        let accent = AccentChoice::Custom(self.color());
        Store::edit(cx, |config| config.appearance.accent = accent);
    }
}

impl Render for ColorEditor {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let text = &Store::text(cx).appearance;
        let theme = cx.theme();
        let secondary = theme.muted_foreground;
        let shade = theme::accent_shade(self.color(), cx);
        let is_adjusted = theme::to_rgb(shade) != self.color();
        let sliders = Part::ALL
            .into_iter()
            .zip(&self.sliders)
            .map(|(part, state)| {
                let name = match part {
                    Part::Hue => text.hue,
                    Part::Saturation => text.saturation,
                    Part::Lightness => text.lightness,
                };
                let track = (0..TRACK_STEPS).map(|step| {
                    let share = f32::from(step) / f32::from(TRACK_STEPS - 1);
                    let color = part.with(self.parts, share * part.max());
                    div().flex_1().h_full().bg(color)
                });
                v_flex()
                    .child(
                        h_flex().justify_between().child(name).child(
                            div()
                                .text_color(secondary)
                                .child(part.value(self.parts).to_string()),
                        ),
                    )
                    .child(
                        h_flex()
                            .relative()
                            .h_6()
                            .child(
                                h_flex()
                                    .absolute()
                                    .left_0()
                                    .right_0()
                                    .h_2()
                                    .rounded(theme.radius)
                                    .overflow_hidden()
                                    .children(track),
                            )
                            .child(
                                Slider::new(state)
                                    .accessibility_label(name)
                                    .bg(theme.transparent)
                                    .text_color(theme.foreground),
                            ),
                    )
            });
        v_flex()
            .w_64()
            .gap_3()
            .text_sm()
            .children(sliders)
            .child(
                h_flex().justify_between().gap_3().child(text.code).child(
                    h_flex()
                        .gap_2()
                        .child(div().size_6().rounded(theme.radius).bg(shade))
                        .child(
                            div()
                                .w_24()
                                .child(Input::new(&self.code).aria_label(text.code).small()),
                        ),
                ),
            )
            .when(self.code_is_wrong, |this| {
                this.child(
                    LiveRegion::new("code-error", text.code_error)
                        .assertive()
                        .text_color(theme.danger),
                )
            })
            .when(is_adjusted && !self.code_is_wrong, |this| {
                this.child(Label::new(text.adjusted).text_color(secondary))
            })
    }
}
