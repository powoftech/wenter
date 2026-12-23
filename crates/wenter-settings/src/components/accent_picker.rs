use gpui_kit::assets::IconName;
use gpui_kit::component::{ActiveTheme, Icon, Sizable, ThemeStyled, h_flex, tooltip::Tooltip};
use gpui_kit::{prelude::*, *};
use wenter_core::config::{AccentChoice, AccentPreset, Rgb};

use super::custom_color::CustomColor;
use crate::{store::Store, theme};

/// One row of colors to pick from, and a way to make another.
pub struct AccentPicker {
    /// Windows' color, the presets, and the custom color.
    focus: [FocusHandle; AccentPreset::ALL.len() + 2],
    custom: Entity<CustomColor>,
    /// Stays on offer after another color is picked.
    last_custom: Option<Rgb>,
    _on_store_change: Subscription,
}

impl AccentPicker {
    pub fn new(_: &mut Window, cx: &mut Context<Self>) -> Self {
        let mut picker = Self {
            focus: std::array::from_fn(|_| cx.focus_handle()),
            custom: cx.new(CustomColor::new),
            last_custom: None,
            _on_store_change: cx.observe(&Store::global(cx), |this, _, cx| {
                this.remember_custom(cx);
                cx.notify();
            }),
        };
        picker.remember_custom(cx);
        picker
    }

    fn remember_custom(&mut self, cx: &App) {
        if let AccentChoice::Custom(color) = Store::config(cx).appearance.accent {
            self.last_custom = Some(color);
        }
    }
}

impl Render for AccentPicker {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let text = &Store::text(cx).appearance;
        let current = Store::config(cx).appearance.accent;
        let mut options = vec![(
            AccentChoice::System,
            text.accent_system,
            theme::system_accent(cx),
        )];
        options.extend(AccentPreset::ALL.map(|preset| {
            let shade = theme::accent_shade(preset.color(), cx);
            (
                AccentChoice::Preset(preset),
                (text.accent_name)(preset),
                shade,
            )
        }));
        options.extend(self.last_custom.map(|color| {
            let shade = theme::accent_shade(color, cx);
            (AccentChoice::Custom(color), text.custom_button, shade)
        }));
        let count = options.len();
        let options = options.into_iter().zip(&self.focus).enumerate();
        h_flex()
            .flex_wrap()
            .gap_2()
            .child(
                base::RadioGroup::new("accents")
                    .axis(Axis::Horizontal)
                    .aria_label(text.accent)
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_1()
                    .children(options.map(|(index, ((accent, name, shade), focus))| {
                        Swatch {
                            accent,
                            name,
                            shade,
                            // Its color could be any of the others.
                            label: (accent == AccentChoice::System).then_some("Windows"),
                            checked: accent == current,
                        }
                        .render(index, count, focus, window, cx)
                    })),
            )
            .child(self.custom.clone())
    }
}

struct Swatch {
    accent: AccentChoice,
    name: &'static str,
    shade: Hsla,
    label: Option<&'static str>,
    checked: bool,
}

impl Swatch {
    fn render(
        self,
        index: usize,
        count: usize,
        focus: &FocusHandle,
        window: &Window,
        cx: &App,
    ) -> impl IntoElement + use<> {
        let Self {
            accent,
            name,
            shade,
            label,
            checked,
        } = self;
        let theme = cx.theme();
        let (edge, hover) = (theme.foreground, theme.input);
        base::Radio::new(("accent", index))
            .accessibility_label(name)
            .set_position(index + 1, count)
            .track_focus(focus)
            .checked(checked)
            .on_change(move |_, _, _, cx| {
                Store::edit(cx, |config| config.appearance.accent = accent);
            })
            .flex()
            .items_center()
            .gap_2()
            .p(px(3.))
            .rounded_full()
            .border_2()
            .border_color(if checked { edge } else { transparent_black() })
            .when(!checked, |this| {
                this.hover(move |style| style.border_color(hover))
            })
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_center()
                    .size_6()
                    .rounded_full()
                    .bg(shade)
                    .text_color(theme.primary_foreground)
                    .when(checked, |this| {
                        this.child(Icon::new(IconName::Check).small())
                    }),
            )
            .when_some(label, |this, label| {
                this.child(div().pr_2().text_sm().child(label))
            })
            .tooltip(move |window, cx| Tooltip::new(name).build(window, cx))
            .when(focus.is_focused(window), |this| {
                this.focus_ring_style(window, cx)
            })
    }
}
