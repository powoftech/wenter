//! Opens the window where it was closed.

use gpui_kit::*;
use wenter_core::window_place::{self, WindowPlace};

use crate::store::Store;

const DEFAULT_SIZE: Size<Pixels> = size(px(1080.), px(760.));
pub const MIN_SIZE: Size<Pixels> = size(px(720.), px(520.));
/// The most of the screen that the default size may take.
const MAX_SHARE: f32 = 0.9;
/// How much of the title bar has to be on a screen to drag the window by.
const REACHABLE: Size<Pixels> = size(px(120.), px(24.));

/// The last place, or the middle of the screen if that is out of reach.
pub fn restore(cx: &App) -> WindowBounds {
    let screens: Vec<_> = cx.displays().iter().map(|screen| screen.bounds()).collect();
    match window_place::load() {
        Some(place) if is_reachable(&place, &screens) => {
            let bounds = bounds(&place);
            if place.maximized {
                WindowBounds::Maximized(bounds)
            } else {
                WindowBounds::Windowed(bounds)
            }
        }
        _ => WindowBounds::centered(None, default_size(cx), cx),
    }
}

fn default_size(cx: &App) -> Size<Pixels> {
    cx.primary_display().map_or(DEFAULT_SIZE, |display| {
        DEFAULT_SIZE
            .min(&display.bounds().size.map(|side| side * MAX_SHARE))
            .max(&MIN_SIZE)
    })
}

/// Remembers the place, and writes the settings that aren't saved yet, when
/// the window closes.
pub fn save_on_close(window: &Window, cx: &App) {
    window.on_window_should_close(cx, |window, cx| {
        Store::save_now(cx);
        // Without it, the window opens in the middle again.
        let _ = window_place::save(&place(window.window_bounds()));
        true
    });
}

fn place(bounds: WindowBounds) -> WindowPlace {
    let maximized = matches!(bounds, WindowBounds::Maximized(_));
    let bounds = bounds.get_bounds();
    let round = |value: Pixels| f32::from(value).round() as i32;
    WindowPlace {
        x: round(bounds.origin.x),
        y: round(bounds.origin.y),
        width: round(bounds.size.width),
        height: round(bounds.size.height),
        maximized,
    }
}

fn bounds(place: &WindowPlace) -> Bounds<Pixels> {
    Bounds {
        origin: point(px(place.x as f32), px(place.y as f32)),
        size: size(px(place.width as f32), px(place.height as f32)).max(&MIN_SIZE),
    }
}

fn is_reachable(place: &WindowPlace, screens: &[Bounds<Pixels>]) -> bool {
    let window = bounds(place);
    let title_bar = Bounds {
        origin: window.origin,
        size: size(window.size.width, REACHABLE.height),
    };
    screens.iter().any(|screen| {
        let shown = screen.intersect(&title_bar).size;
        shown.width >= REACHABLE.width && shown.height >= REACHABLE.height
    })
}

#[cfg(test)]
mod tests {
    // GPUI has a test attribute too, for tests with a window.
    use core::prelude::v1::test;

    use super::*;

    const HOME: WindowPlace = WindowPlace {
        x: 100,
        y: 50,
        width: 900,
        height: 700,
        maximized: false,
    };

    #[test]
    fn places_survive_a_restart() {
        assert_eq!(place(WindowBounds::Windowed(bounds(&HOME))), HOME);
        let maximized = WindowPlace {
            maximized: true,
            ..HOME
        };
        let restored = WindowBounds::Maximized(bounds(&maximized));
        assert_eq!(place(restored), maximized);
    }

    #[test]
    fn a_window_has_to_be_within_reach() {
        let screens = [Bounds {
            origin: Point::default(),
            size: size(px(1920.), px(1080.)),
        }];
        let at = |x, y| is_reachable(&WindowPlace { x, y, ..HOME }, &screens);
        assert!(at(100, 50) && at(-700, 0) && at(1700, 900));
        // On a screen that is gone, too far aside, and above the screen.
        assert!(!at(2500, 50) && !at(-850, 0) && !at(100, -100));
        assert!(!is_reachable(&HOME, &[]));
    }
}
