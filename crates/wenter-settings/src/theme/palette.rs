//! Fluent color values, mapped to GPUI Kit's roles. Translucent colors let the
//! Mica background show through.

use gpui_kit::component::{Theme, ThemeToken};
use gpui_kit::{Hsla, Rgba, rgba, transparent_black};

use super::{accent::Accent, system::ContrastColors};

/// Named as in WinUI, except where a comment says more.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Palette {
    /// The window. Transparent shows Mica.
    window: Hsla,
    /// The raised layer that holds a page.
    pub layer: Hsla,
    pub card: Hsla,
    pub card_stroke: Hsla,
    text: Hsla,
    text_secondary: Hsla,
    accent: Hsla,
    text_on_accent: Hsla,
    control: Hsla,
    control_text: Hsla,
    control_hover: Hsla,
    control_pressed: Hsla,
    /// Around buttons, which their text and shape make visible enough.
    pub control_stroke: Hsla,
    /// Where the edge alone shows what a control is: fields and switches.
    pub strong_stroke: Hsla,
    /// Behind text that is being edited.
    pub field: Hsla,
    subtle_hover: Hsla,
    subtle_pressed: Hsla,
    text_on_hover: Hsla,
    subtle_selected: Hsla,
    text_on_selected: Hsla,
    /// Inside a switch that is off.
    pub switch_off: Hsla,
    focus: Hsla,
    flyout: Hsla,
    danger: Hsla,
    text_on_danger: Hsla,
    success: Hsla,
    caution: Hsla,
    overlay: Hsla,
    scrollbar: Hsla,
}

impl Palette {
    pub fn new(dark: bool, accent: Accent) -> Self {
        let color = |hex: u32| Hsla::from(rgba(hex));
        if dark {
            Self {
                window: transparent_black(),
                layer: color(0x3A3A3A4C),
                card: color(0xFFFFFF0D),
                card_stroke: color(0x00000019),
                text: color(0xFFFFFFFF),
                text_secondary: color(0xFFFFFFC5),
                accent: accent.on_dark.into(),
                text_on_accent: color(0x000000FF),
                control: color(0xFFFFFF0F),
                control_text: color(0xFFFFFFFF),
                control_hover: color(0xFFFFFF15),
                control_pressed: color(0xFFFFFF08),
                control_stroke: color(0xFFFFFF18),
                strong_stroke: color(0xFFFFFF8B),
                field: color(0x1E1E1EB3),
                subtle_hover: color(0xFFFFFF0F),
                subtle_pressed: color(0xFFFFFF0A),
                text_on_hover: color(0xFFFFFFFF),
                subtle_selected: color(0xFFFFFF0F),
                text_on_selected: color(0xFFFFFFFF),
                switch_off: color(0x00000019),
                focus: color(0xFFFFFFFF),
                flyout: color(0x2C2C2CFF),
                danger: color(0xFF99A4FF),
                text_on_danger: color(0x000000FF),
                success: color(0x6CCB5FFF),
                caution: color(0xFCE100FF),
                overlay: color(0x0000004D),
                scrollbar: color(0xFFFFFF8B),
            }
        } else {
            Self {
                window: transparent_black(),
                layer: color(0xFFFFFF80),
                card: color(0xFFFFFFB3),
                card_stroke: color(0x0000000F),
                text: color(0x000000E4),
                text_secondary: color(0x0000009E),
                accent: accent.on_light.into(),
                text_on_accent: color(0xFFFFFFFF),
                control: color(0xFFFFFFB3),
                control_text: color(0x000000E4),
                control_hover: color(0xF9F9F980),
                control_pressed: color(0xF9F9F94D),
                control_stroke: color(0x0000001F),
                strong_stroke: color(0x00000080),
                field: color(0xFFFFFFFF),
                subtle_hover: color(0x0000000A),
                subtle_pressed: color(0x00000006),
                text_on_hover: color(0x000000E4),
                subtle_selected: color(0x0000000A),
                text_on_selected: color(0x000000E4),
                switch_off: color(0x00000006),
                focus: color(0x000000E4),
                flyout: color(0xF9F9F9FF),
                danger: color(0xC42B1CFF),
                text_on_danger: color(0xFFFFFFFF),
                success: color(0x0F7B0FFF),
                caution: color(0x9D5D00FF),
                overlay: color(0x0000004D),
                scrollbar: color(0x00000072),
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
        let (window, window_text) = (Hsla::from(window), Hsla::from(window_text));
        let (highlight, highlight_text) = (Hsla::from(highlight), Hsla::from(highlight_text));
        let (button, button_text) = (Hsla::from(button), Hsla::from(button_text));
        Self {
            window,
            layer: window,
            card: window,
            card_stroke: window_text,
            text: window_text,
            text_secondary: window_text,
            accent: highlight,
            text_on_accent: highlight_text,
            control: button,
            control_text: button_text,
            control_hover: button,
            control_pressed: button,
            control_stroke: button_text,
            strong_stroke: button_text,
            field: window,
            subtle_hover: highlight,
            subtle_pressed: highlight,
            text_on_hover: highlight_text,
            subtle_selected: highlight,
            text_on_selected: highlight_text,
            switch_off: window,
            focus: window_text,
            flyout: window,
            danger: window_text,
            text_on_danger: window,
            success: window_text,
            caution: window_text,
            overlay: window.opacity(0.6),
            scrollbar: window_text,
        }
    }

    /// Call inside `Theme::update`, and then [`Self::clear_window`].
    pub fn apply(&self, theme: &mut Theme) {
        let accent = self.accent;
        let none = transparent_black();
        let colors = &mut theme.colors;

        // Controls take this for theirs, so nothing may show through it.
        colors.background = self.flyout;
        colors.foreground = self.text;
        colors.muted = self.subtle_hover;
        colors.muted_foreground = self.text_secondary;
        colors.border = self.card_stroke;
        colors.input = self.control_stroke;
        colors.ring = self.focus;
        colors.caret = self.text;
        colors.selection = accent.opacity(0.4);
        colors.overlay = self.overlay;

        colors.group_box = self.card;
        colors.group_box_foreground = self.text;
        colors.popover = self.flyout;
        colors.popover_foreground = self.text;

        // Fluent dims the accent slightly instead of changing its hue.
        for (rest, hover, pressed, text) in [
            (
                &mut colors.primary,
                &mut colors.primary_hover,
                &mut colors.primary_active,
                &mut colors.primary_foreground,
            ),
            (
                &mut colors.button_primary,
                &mut colors.button_primary_hover,
                &mut colors.button_primary_active,
                &mut colors.button_primary_foreground,
            ),
        ] {
            *rest = accent;
            *hover = accent.opacity(0.9);
            *pressed = accent.opacity(0.8);
            *text = self.text_on_accent;
        }
        for (rest, hover, pressed, text) in [
            (
                &mut colors.button,
                &mut colors.button_hover,
                &mut colors.button_active,
                &mut colors.button_foreground,
            ),
            (
                &mut colors.button_secondary,
                &mut colors.button_secondary_hover,
                &mut colors.button_secondary_active,
                &mut colors.button_secondary_foreground,
            ),
        ] {
            *rest = self.control;
            *hover = self.control_hover;
            *pressed = self.control_pressed;
            *text = self.control_text;
        }
        for (rest, hover, pressed, text) in [
            (
                &mut colors.danger,
                &mut colors.danger_hover,
                &mut colors.danger_active,
                &mut colors.danger_foreground,
            ),
            (
                &mut colors.button_danger,
                &mut colors.button_danger_hover,
                &mut colors.button_danger_active,
                &mut colors.button_danger_foreground,
            ),
        ] {
            *rest = self.danger;
            *hover = self.danger.opacity(0.9);
            *pressed = self.danger.opacity(0.8);
            *text = self.text_on_danger;
        }
        // For what has no edge or fill until the pointer is on it.
        colors.secondary = self.control;
        colors.secondary_hover = self.subtle_hover;
        colors.secondary_active = self.subtle_pressed;
        colors.secondary_foreground = self.control_text;
        colors.accent = self.subtle_hover;
        colors.accent_foreground = self.text_on_hover;
        colors.sidebar_accent = self.subtle_selected;
        colors.sidebar_accent_foreground = self.text_on_selected;

        colors.success = self.success;
        colors.warning = self.caution;
        colors.info = accent;
        colors.scrollbar = none;
        colors.scrollbar_thumb = self.scrollbar;
        colors.scrollbar_thumb_hover = self.scrollbar;
    }

    /// Lets the window's own background show, but not that of controls, which
    /// comes from the same color.
    pub fn clear_window(&self, theme: &mut Theme) {
        theme.tokens.background = ThemeToken::new(self.window, self.window.into());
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

#[cfg(test)]
mod tests {
    use gpui_kit::rgb;

    use super::*;

    const TEXT: f32 = 4.5;
    const CONTROL: f32 = 3.;

    /// Mica is close to these colors, whatever the wallpaper.
    const MICA_DARK: u32 = 0x202020;
    const MICA_LIGHT: u32 = 0xF3F3F3;

    /// How well two solid colors can be told apart, from 1 to 21.
    fn contrast(a: Rgba, b: Rgba) -> f32 {
        let [a, b] = [luminance(a), luminance(b)];
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }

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

    fn check(name: &str, palette: &Palette, mica: Rgba) {
        let window = over(palette.window, mica);
        let layer = over(palette.layer, window);
        let card = over(palette.card, layer);
        let button = over(palette.control, card);
        let field = over(palette.field, card);
        let flyout = over(palette.flyout, window);
        let accent = over(palette.accent, card);
        let selected = over(palette.subtle_selected, window);
        let hovered = over(palette.subtle_hover, flyout);
        for (what, top, bottom, least) in [
            ("text", palette.text, card, TEXT),
            ("title", palette.text, layer, TEXT),
            ("page name", palette.text, window, TEXT),
            ("description", palette.text_secondary, card, TEXT),
            ("inactive title bar", palette.text_secondary, window, TEXT),
            ("error", palette.danger, card, TEXT),
            (
                "danger button",
                palette.text_on_danger,
                palette.danger.into(),
                TEXT,
            ),
            ("button", palette.control_text, button, TEXT),
            ("typed text", palette.text, field, TEXT),
            ("menu", palette.text, flyout, TEXT),
            ("menu hover", palette.text_on_hover, hovered, TEXT),
            ("selected page", palette.text_on_selected, selected, TEXT),
            ("on accent", palette.text_on_accent, accent, TEXT),
            ("field edge", palette.strong_stroke, card, CONTROL),
            ("switch off", palette.strong_stroke, card, CONTROL),
            ("focus", palette.focus, card, CONTROL),
            ("focus on the window", palette.focus, window, CONTROL),
            ("success", palette.success, card, CONTROL),
            ("warning", palette.caution, card, CONTROL),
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
