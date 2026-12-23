//! Makes GPUI Kit look like Windows 11, including its accessibility settings.

mod accent;
mod palette;
mod system;
mod window_frame;

use std::time::Duration;

use gpui_kit::component::{ActiveTheme, Theme, ThemeMode, group_box::GroupBoxVariant};
use gpui_kit::*;

use wenter_core::config::{AccentChoice, ModeChoice, Rgb};

use crate::store::Store;
use accent::Accent;
pub use accent::{to_hsla, to_rgb};
use palette::Palette;
use system::SystemLook;

const FONT: &str = "Segoe UI Variable Text";
const FONT_SIZE: Pixels = px(16.);
/// GPUI only reports changes between light and dark.
const WATCH_INTERVAL: Duration = Duration::from_secs(2);

/// Everything the theme is made from.
#[derive(Clone, PartialEq)]
struct Look {
    system: SystemLook,
    mode: ModeChoice,
    accent: AccentChoice,
}

/// What the current theme was made from.
struct AppliedLook(Look);

impl Global for AppliedLook {}

impl Look {
    fn load(cx: &App) -> Self {
        Self::with(SystemLook::load(), cx)
    }

    fn with(system: SystemLook, cx: &App) -> Self {
        let wanted = Store::look(cx);
        Self {
            system,
            mode: wanted.mode,
            accent: wanted.accent,
        }
    }

    /// A contrast theme wins over what the user chose here.
    fn mode_and_palette(&self, cx: &App) -> (ThemeMode, Palette) {
        if let Some(colors) = self.system.contrast {
            let mode = if palette::luminance(colors.window) > 0.5 {
                ThemeMode::Light
            } else {
                ThemeMode::Dark
            };
            return (mode, Palette::contrast(colors));
        }
        let mode = match self.mode {
            ModeChoice::System => cx.window_appearance().into(),
            ModeChoice::Light => ThemeMode::Light,
            ModeChoice::Dark => ThemeMode::Dark,
        };
        let accent = match self.accent {
            AccentChoice::System => self.system.accent,
            AccentChoice::Preset(preset) => Accent::readable(preset.color()),
            AccentChoice::Custom(color) => Accent::readable(color),
        };
        (mode, Palette::new(mode.is_dark(), accent))
    }
}

/// Applies the look and keeps following Windows. The store comes first.
pub fn install(cx: &mut App) {
    apply(Look::load(cx), cx);
    cx.spawn(async move |cx| {
        loop {
            cx.background_executor().timer(WATCH_INTERVAL).await;
            cx.update(|cx| {
                let look = Look::load(cx);
                if cx.global::<AppliedLook>().0 != look {
                    apply(look, cx);
                }
            });
        }
    })
    .detach();
}

/// Applies the user's choices again if they changed.
pub fn refresh(cx: &mut App) {
    let Some(applied) = cx.try_global::<AppliedLook>() else {
        return;
    };
    let look = Look::with(applied.0.system.clone(), cx);
    if applied.0 != look {
        apply(look, cx);
    }
}

/// Reads everything again once Windows is done telling us about a change. GPUI
/// gives the window Windows' own mode right after its callback.
pub fn apply_soon(cx: &mut App) {
    cx.spawn(async move |cx| cx.update(|cx| apply(Look::load(cx), cx)))
        .detach();
}

fn apply(look: Look, cx: &mut App) {
    let (mode, palette) = look.mode_and_palette(cx);
    Theme::change(mode, None, cx);
    Theme::update(cx, |theme| {
        theme.font_family = FONT.into();
        theme.font_size = FONT_SIZE * look.system.text_scale;
        theme.radius = px(4.);
        theme.radius_lg = px(8.);
        theme.shadow = false;
        palette.apply(&mut theme.colors);
    });
    cx.set_reduce_motion(!look.system.animations);
    cx.set_global(AppliedLook(look));

    // A window that is being updated right now can't be reached until later.
    cx.defer(|cx| {
        for window in cx.windows() {
            let _ = window.update(cx, |_, window, cx| apply_to_window(window, cx));
        }
    });
}

/// The parts of the look that belong to the window and not the theme.
pub fn apply_to_window(window: &mut Window, cx: &App) {
    window_frame::set_dark(window, cx.theme().is_dark());
    window.set_background_appearance(window_background(cx));
}

/// The accent shade that `color` gives in the current mode.
pub fn accent_shade(color: Rgb, cx: &App) -> Hsla {
    Accent::readable(color).shade(cx.theme().is_dark()).into()
}

/// The accent shade that Windows' own color gives in the current mode.
pub fn system_accent(cx: &App) -> Hsla {
    cx.try_global::<AppliedLook>()
        .map_or_else(Accent::default, |look| look.0.system.accent)
        .shade(cx.theme().is_dark())
        .into()
}

/// The background and icon of the Close button under the pointer.
pub fn close_button_hover(cx: &App) -> (Hsla, Hsla) {
    if is_contrast(cx) {
        (cx.theme().primary, cx.theme().primary_foreground)
    } else {
        // The same red as in every Windows app.
        (rgb(0xC42B1C).into(), white())
    }
}

/// Mica, unless a contrast theme asks for solid colors.
pub fn window_background(cx: &App) -> WindowBackgroundAppearance {
    if is_contrast(cx) {
        WindowBackgroundAppearance::Opaque
    } else {
        WindowBackgroundAppearance::MicaBackdrop
    }
}

/// Groups need an outline in a contrast theme, where fills all look the same.
pub fn group_variant(cx: &App) -> GroupBoxVariant {
    if is_contrast(cx) {
        GroupBoxVariant::Outline
    } else {
        GroupBoxVariant::Fill
    }
}

/// Whether a Windows contrast theme decides the colors.
pub fn is_contrast(cx: &App) -> bool {
    cx.try_global::<AppliedLook>()
        .is_some_and(|look| look.0.system.contrast.is_some())
}

/// How much larger than normal the user wants text, starting from 1.
pub fn text_scale(cx: &App) -> f32 {
    Theme::global(cx).font_size / FONT_SIZE
}

/// The accent on display, as a color to start editing from.
pub fn current_accent(cx: &App) -> Hsla {
    match Store::look(cx).accent {
        AccentChoice::System => system_accent(cx),
        AccentChoice::Preset(preset) => to_hsla(preset.color()),
        AccentChoice::Custom(color) => to_hsla(color),
    }
}

#[cfg(test)]
mod tests {
    use gpui_kit::component::{Theme, ThemeMode};
    use gpui_kit::{TestAppContext, rgb};
    use wenter_core::config::{AccentChoice, ModeChoice, Rgb};

    use super::{
        Look,
        accent::Accent,
        system::{ContrastColors, SystemLook},
    };

    fn look(mode: ModeChoice, contrast: Option<ContrastColors>) -> Look {
        Look {
            system: SystemLook {
                accent: Accent::default(),
                contrast,
                text_scale: 1.,
                animations: true,
            },
            mode,
            accent: AccentChoice::Custom(Rgb([0x7A, 0x4F, 0xC0])),
        }
    }

    #[gpui_kit::test]
    fn the_chosen_mode_is_used(cx: &mut TestAppContext) {
        cx.update(|cx| {
            for (choice, mode) in [
                (ModeChoice::Light, ThemeMode::Light),
                (ModeChoice::Dark, ThemeMode::Dark),
                (ModeChoice::System, cx.window_appearance().into()),
            ] {
                assert_eq!(look(choice, None).mode_and_palette(cx).0, mode);
            }
        });
    }

    #[gpui_kit::test]
    fn a_contrast_theme_wins(cx: &mut TestAppContext) {
        let colors = ContrastColors {
            window: rgb(0xFFFAEF),
            window_text: rgb(0x3D3D3D),
            highlight: rgb(0x903909),
            highlight_text: rgb(0xFFF5E3),
            button: rgb(0xFFFAEF),
            button_text: rgb(0x202020),
        };
        cx.update(|cx| {
            let look = look(ModeChoice::Dark, Some(colors));
            let (mode, palette) = look.mode_and_palette(cx);
            assert_eq!(mode, ThemeMode::Light);
            let mut applied = Theme::default().colors;
            palette.apply(&mut applied);
            assert_eq!(applied.primary, colors.highlight.into());
        });
    }
}
