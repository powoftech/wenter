//! Fluent color values, mapped to GPUI Kit's roles. Translucent colors let the
//! Mica background show through.

use gpui_kit::component::ThemeColor;
use gpui_kit::{Hsla, Rgba, rgba, transparent_black};

use super::{accent::Accent, system::ContrastColors};

pub struct Palette {
    /// Transparent shows the window background.
    surface: Hsla,
    text: Hsla,
    text_secondary: Hsla,
    accent: Hsla,
    text_on_accent: Hsla,
    card: Hsla,
    stroke: Hsla,
    control: Hsla,
    control_text: Hsla,
    control_hover: Hsla,
    control_pressed: Hsla,
    control_stroke: Hsla,
    subtle_hover: Hsla,
    text_on_hover: Hsla,
    subtle_selected: Hsla,
    text_on_selected: Hsla,
    switch_track: Hsla,
    flyout: Hsla,
    danger: Hsla,
    text_on_danger: Hsla,
}

impl Palette {
    pub fn new(dark: bool, accent: Accent) -> Self {
        let color = |hex: u32| Hsla::from(rgba(hex));
        if dark {
            Self {
                surface: transparent_black(),
                text: color(0xFFFFFFFF),
                text_secondary: color(0xFFFFFFC5),
                accent: accent.on_dark.into(),
                text_on_accent: color(0x000000FF),
                card: color(0xFFFFFF0D),
                stroke: color(0xFFFFFF15),
                control: color(0xFFFFFF0F),
                control_text: color(0xFFFFFFFF),
                control_hover: color(0xFFFFFF15),
                control_pressed: color(0xFFFFFF08),
                control_stroke: color(0xFFFFFF8B),
                subtle_hover: color(0xFFFFFF0F),
                text_on_hover: color(0xFFFFFFFF),
                subtle_selected: color(0xFFFFFF14),
                text_on_selected: color(0xFFFFFFFF),
                switch_track: color(0xFFFFFF8B),
                flyout: color(0x2C2C2CFF),
                danger: color(0xFF99A4FF),
                text_on_danger: color(0x000000FF),
            }
        } else {
            Self {
                surface: transparent_black(),
                text: color(0x000000E4),
                text_secondary: color(0x0000009E),
                accent: accent.on_light.into(),
                text_on_accent: color(0xFFFFFFFF),
                card: color(0xFFFFFFB3),
                stroke: color(0x0000000F),
                control: color(0xFFFFFFB3),
                control_text: color(0x000000E4),
                control_hover: color(0xF9F9F980),
                control_pressed: color(0xF9F9F94D),
                control_stroke: color(0x00000080),
                subtle_hover: color(0x00000009),
                text_on_hover: color(0x000000E4),
                subtle_selected: color(0x0000000F),
                text_on_selected: color(0x000000E4),
                switch_track: color(0x00000080),
                flyout: color(0xF9F9F9FF),
                danger: color(0xC42B1CFF),
                text_on_danger: color(0xFFFFFFFF),
            }
        }
    }

    /// Only the colors of a contrast theme, all solid.
    pub fn contrast(system: ContrastColors) -> Self {
        let ContrastColors {
            window,
            window_text,
            highlight,
            highlight_text,
            button,
            button_text,
        } = system;
        Self {
            surface: window.into(),
            text: window_text.into(),
            text_secondary: window_text.into(),
            accent: highlight.into(),
            text_on_accent: highlight_text.into(),
            card: window.into(),
            stroke: window_text.into(),
            control: button.into(),
            control_text: button_text.into(),
            control_hover: button.into(),
            control_pressed: button.into(),
            control_stroke: button_text.into(),
            subtle_hover: highlight.into(),
            text_on_hover: highlight_text.into(),
            subtle_selected: highlight.into(),
            text_on_selected: highlight_text.into(),
            switch_track: window_text.into(),
            flyout: window.into(),
            danger: window_text.into(),
            text_on_danger: window.into(),
        }
    }

    pub fn apply(&self, colors: &mut ThemeColor) {
        let accent = self.accent;

        for surface in [
            &mut colors.background,
            &mut colors.title_bar,
            &mut colors.title_bar_border,
            &mut colors.sidebar,
            &mut colors.sidebar_border,
        ] {
            *surface = self.surface;
        }
        for text in [
            &mut colors.foreground,
            &mut colors.group_box_foreground,
            &mut colors.sidebar_foreground,
            &mut colors.popover_foreground,
        ] {
            *text = self.text;
        }
        for text in [
            &mut colors.secondary_foreground,
            &mut colors.button_foreground,
            &mut colors.button_secondary_foreground,
        ] {
            *text = self.control_text;
        }
        colors.accent_foreground = self.text_on_hover;
        colors.sidebar_accent_foreground = self.text_on_selected;
        colors.danger = self.danger;
        colors.button_danger = self.danger;
        colors.button_danger_hover = self.danger.opacity(0.9);
        colors.button_danger_active = self.danger.opacity(0.8);
        colors.button_danger_foreground = self.text_on_danger;
        colors.muted_foreground = self.text_secondary;

        colors.group_box = self.card;
        colors.border = self.stroke;
        colors.input = self.control_stroke;
        colors.popover = self.flyout;
        colors.accent = self.subtle_hover;
        colors.sidebar_accent = self.subtle_selected;
        colors.switch = self.switch_track;
        colors.switch_thumb = self.text_on_accent;

        for rest in [
            &mut colors.secondary,
            &mut colors.button,
            &mut colors.button_secondary,
        ] {
            *rest = self.control;
        }
        for hover in [
            &mut colors.secondary_hover,
            &mut colors.button_hover,
            &mut colors.button_secondary_hover,
        ] {
            *hover = self.control_hover;
        }
        for pressed in [
            &mut colors.secondary_active,
            &mut colors.button_active,
            &mut colors.button_secondary_active,
        ] {
            *pressed = self.control_pressed;
        }

        for fill in [
            &mut colors.primary,
            &mut colors.button_primary,
            &mut colors.ring,
            &mut colors.caret,
        ] {
            *fill = accent;
        }
        // Fluent dims the accent slightly instead of changing its hue.
        for hover in [&mut colors.primary_hover, &mut colors.button_primary_hover] {
            *hover = accent.opacity(0.9);
        }
        for pressed in [
            &mut colors.primary_active,
            &mut colors.button_primary_active,
        ] {
            *pressed = accent.opacity(0.8);
        }
        for text in [
            &mut colors.primary_foreground,
            &mut colors.button_primary_foreground,
        ] {
            *text = self.text_on_accent;
        }
        colors.selection = accent.opacity(0.4);
    }
}

/// Relative luminance as WCAG defines it, from 0 to 1.
pub fn luminance(color: Rgba) -> f32 {
    let linear = |channel: f32| {
        if channel <= 0.04045 {
            channel / 12.92
        } else {
            ((channel + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * linear(color.r) + 0.7152 * linear(color.g) + 0.0722 * linear(color.b)
}

/// How well two solid colors can be told apart, from 1 to 21.
pub fn contrast(a: Rgba, b: Rgba) -> f32 {
    let [a, b] = [luminance(a), luminance(b)];
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

#[cfg(test)]
mod tests {
    use gpui_kit::rgb;
    use wenter_core::config::{AccentPreset, Rgb};

    use super::*;

    const TEXT: f32 = 4.5;
    const CONTROL: f32 = 3.;

    /// Mica is close to these colors, whatever the wallpaper.
    const MICA_DARK: u32 = 0x202020;
    const MICA_LIGHT: u32 = 0xF3F3F3;

    fn over(top: Hsla, bottom: Rgba) -> Rgba {
        let top = Rgba::from(top);
        let mix = |top_channel: f32, below: f32| top_channel * top.a + below * (1. - top.a);
        Rgba {
            r: mix(top.r, bottom.r),
            g: mix(top.g, bottom.g),
            b: mix(top.b, bottom.b),
            a: 1.,
        }
    }

    fn check(name: &str, palette: &Palette, window: Rgba) {
        let window = over(palette.surface, window);
        let card = over(palette.card, window);
        let button = over(palette.control, card);
        let flyout = over(palette.flyout, window);
        let accent = over(palette.accent, card);
        let selected = over(palette.subtle_selected, window);
        let hovered = over(palette.subtle_hover, flyout);
        for (what, top, bottom, least) in [
            ("text", palette.text, card, TEXT),
            ("title", palette.text, window, TEXT),
            ("description", palette.text_secondary, card, TEXT),
            ("error", palette.danger, card, TEXT),
            (
                "danger button",
                palette.text_on_danger,
                palette.danger.into(),
                TEXT,
            ),
            ("button", palette.control_text, button, TEXT),
            ("menu", palette.text, flyout, TEXT),
            ("menu hover", palette.text_on_hover, hovered, TEXT),
            ("selected page", palette.text_on_selected, selected, TEXT),
            ("on accent", palette.text_on_accent, accent, TEXT),
            ("input edge", palette.control_stroke, card, CONTROL),
            ("switch off", palette.switch_track, card, CONTROL),
            ("focus ring", palette.accent, card, CONTROL),
        ] {
            let ratio = contrast(over(top, bottom), bottom);
            assert!(
                ratio >= least,
                "{name}: {what} is {ratio:.2}, needs {least}"
            );
        }
    }

    #[test]
    fn colors_are_readable() {
        let accent = Accent::default();
        check("dark", &Palette::new(true, accent), rgb(MICA_DARK));
        check("light", &Palette::new(false, accent), rgb(MICA_LIGHT));
    }

    #[test]
    fn any_accent_is_readable() {
        let difficult = [
            [0xFF, 0xFF, 0x00],
            [0xFF, 0xFF, 0xFF],
            [0x00, 0x00, 0x00],
            [0x00, 0x00, 0xFF],
        ];
        let colors = AccentPreset::ALL
            .map(AccentPreset::color)
            .into_iter()
            .chain(difficult.map(Rgb));
        for color in colors {
            let accent = Accent::readable(color);
            check(
                &format!("dark {color}"),
                &Palette::new(true, accent),
                rgb(MICA_DARK),
            );
            check(
                &format!("light {color}"),
                &Palette::new(false, accent),
                rgb(MICA_LIGHT),
            );
        }
    }

    #[test]
    fn contrast_themes_are_readable() {
        // Windows' own "Aquatic" and "Desert".
        let aquatic = ContrastColors {
            window: rgb(0x202020),
            window_text: rgb(0xFFFFFF),
            highlight: rgb(0x8EE3F0),
            highlight_text: rgb(0x263B50),
            button: rgb(0x202020),
            button_text: rgb(0xFFFFFF),
        };
        let desert = ContrastColors {
            window: rgb(0xFFFAEF),
            window_text: rgb(0x3D3D3D),
            highlight: rgb(0x903909),
            highlight_text: rgb(0xFFF5E3),
            button: rgb(0xFFFAEF),
            button_text: rgb(0x202020),
        };
        check("aquatic", &Palette::contrast(aquatic), rgb(0));
        check("desert", &Palette::contrast(desert), rgb(0));
    }
}
