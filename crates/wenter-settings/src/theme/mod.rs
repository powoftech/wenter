//! Makes GPUI Kit look like Windows 11, including its accessibility settings.

mod accent;
mod palette;
mod system;
mod type_scale;
mod watch;
mod window_frame;

use gpui_kit::component::{ActiveTheme, Theme, ThemeMode};
use gpui_kit::*;
use wenter_core::config::ModeChoice;

use crate::store::Store;
pub use accent::Accent;
pub use palette::Palette;
use system::SystemLook;
pub use type_scale::{TypeScale, scaled};

const FONT: &str = "Segoe UI Variable Text";
/// What sizes in rems are based on. Most text is smaller than this.
const FONT_SIZE: Pixels = px(16.);

/// Everything the theme is made from.
#[derive(Clone, PartialEq)]
struct Look {
    system: SystemLook,
    mode: ModeChoice,
}

/// What the current theme was made from, and its colors.
struct AppliedLook {
    look: Look,
    palette: Palette,
}

impl Global for AppliedLook {}

impl Look {
    fn load(cx: &App) -> Self {
        Self::with(SystemLook::load(), cx)
    }

    fn with(system: SystemLook, cx: &App) -> Self {
        let mode = Store::config(cx).appearance.mode;
        Self { system, mode }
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
        (mode, Palette::new(mode.is_dark(), self.system.accent))
    }
}

/// Applies the look and keeps following Windows. The store comes first.
pub fn install(cx: &mut App) {
    apply(Look::load(cx), cx);
    watch::start(cx, reload);
}

/// Takes over what changed in Windows, if anything did.
pub fn reload(cx: &mut App) {
    let look = Look::load(cx);
    if cx.try_global::<AppliedLook>().map(|applied| &applied.look) != Some(&look) {
        apply(look, cx);
    }
}

/// Applies the user's choice again if it changed.
pub fn refresh(cx: &mut App) {
    let Some(applied) = cx.try_global::<AppliedLook>() else {
        return;
    };
    let look = Look::with(applied.look.system.clone(), cx);
    if applied.look != look {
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
        palette.apply(theme);
    });
    palette.clear_window(Theme::global_mut(cx));
    Theme::sync_base(cx);
    cx.set_reduce_motion(!look.system.animations);
    cx.set_global(AppliedLook { look, palette });

    // A window that is being updated right now can't be reached until later.
    cx.defer(|cx| {
        for window in cx.windows() {
            let _ = window.update(cx, |_, window, cx| {
                apply_to_window(window, cx);
                window.refresh();
            });
        }
    });
}

/// The parts of the look that belong to the window and not the theme.
pub fn apply_to_window(window: &mut Window, cx: &App) {
    window_frame::set_dark(window, cx.theme().is_dark());
    window.set_background_appearance(window_background(cx));
}

/// Mica, unless a contrast theme asks for solid colors.
pub fn window_background(cx: &App) -> WindowBackgroundAppearance {
    if is_contrast(cx) {
        WindowBackgroundAppearance::Opaque
    } else {
        WindowBackgroundAppearance::MicaBackdrop
    }
}

/// Windows' accent color as it looks in light and in dark mode.
pub fn accents(cx: &App) -> Accent {
    cx.try_global::<AppliedLook>()
        .map_or_else(Accent::default, |applied| applied.look.system.accent)
}

/// Colors that GPUI Kit's theme has no place for.
pub fn palette(cx: &App) -> Palette {
    cx.try_global::<AppliedLook>().map_or_else(
        || Palette::new(cx.theme().is_dark(), Default::default()),
        |applied| applied.palette,
    )
}

/// The background and symbol of the Close button, under the pointer.
pub fn close_button_hover(cx: &App) -> (Hsla, Hsla) {
    if is_contrast(cx) {
        (cx.theme().primary, cx.theme().primary_foreground)
    } else {
        // The same red as in every Windows app.
        (rgb(0xC42B1C).into(), white())
    }
}

/// Whether a Windows contrast theme decides the colors.
pub fn is_contrast(cx: &App) -> bool {
    cx.try_global::<AppliedLook>()
        .is_some_and(|applied| applied.look.system.contrast.is_some())
}

/// How much larger than normal the user wants text, starting from 1.
pub fn text_scale(cx: &App) -> f32 {
    cx.theme().font_size / FONT_SIZE
}

#[cfg(test)]
mod tests {
    use gpui_kit::component::{Theme, ThemeMode};
    use gpui_kit::{TestAppContext, rgb};
    use wenter_core::config::ModeChoice;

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
            let mut applied = Theme::default();
            palette.apply(&mut applied);
            assert_eq!(applied.colors.primary, colors.highlight.into());
        });
    }
}
