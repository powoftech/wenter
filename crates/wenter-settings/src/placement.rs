//! Opens the window where it was closed, or in the center when new windows
//! are centered. The agent then finds it in place, so nobody sees it jump.

use gpui_kit::*;
use wenter_core::{
    config::{self, AppName, Occasion},
    geometry::{Extent, Rect},
    window_place::{self, WindowPlace},
};
use wenter_process::Program;
use wenter_windows::Monitor;

use crate::store::Store;

const DEFAULT_SIZE: Size<Pixels> = size(px(1080.), px(760.));
pub const MIN_SIZE: Size<Pixels> = size(px(720.), px(520.));
/// The most of the screen that the default size may take.
const MAX_SHARE: f32 = 0.9;
/// How much of the title bar has to be on a screen to drag the window by.
const REACHABLE: Size<Pixels> = size(px(120.), px(24.));

/// Where to open the window. GPUI ignores a place on another display than the
/// one it is given.
pub fn restore(cx: &App) -> (Option<DisplayId>, WindowBounds) {
    let screens: Vec<_> = cx
        .displays()
        .iter()
        .filter_map(|display| Screen::new(display.as_ref()))
        .collect();
    let place = window_place::load();
    let Some(screen) = Screen::choose(&screens, place.as_ref()) else {
        return (None, WindowBounds::centered(None, DEFAULT_SIZE, cx));
    };
    (
        Some(screen.id),
        screen.open(place.as_ref(), size_when_centered(cx).as_ref()),
    )
}

/// `None` when new windows aren't centered, or not those of this app.
fn size_when_centered(cx: &App) -> Option<config::Size> {
    let config = Store::config(cx);
    let rule = config.app(&AppName::new(Program::Settings.file_name()));
    config.automatic_size(Occasion::Opened, rule)
}

/// A display, in GPUI's pixels and in real ones.
struct Screen {
    id: DisplayId,
    /// What `WindowPlace` calls it.
    name: Option<String>,
    bounds: Bounds<Pixels>,
    monitor: Monitor,
}

impl Screen {
    fn new(display: &dyn PlatformDisplay) -> Option<Self> {
        Some(Self {
            id: display.id(),
            name: name(display),
            bounds: display.bounds(),
            monitor: Monitor::from_id(display.id().into())?,
        })
    }

    /// The one the window was on, or else the main one.
    fn choose<'a>(screens: &'a [Self], place: Option<&WindowPlace>) -> Option<&'a Self> {
        let last = place.and_then(|place| {
            let named = |screen: &&Self| place.screen.is_some() && screen.name == place.screen;
            let reachable = |screen: &&Self| screen.reaches(place);
            let mut screens = screens.iter();
            screens
                .clone()
                .find(named)
                .or_else(|| screens.find(reachable))
        });
        let is_main = |screen: &&Self| {
            let Rect { left, top, .. } = screen.monitor.full;
            (left, top) == (0, 0)
        };
        last.or_else(|| screens.iter().find(is_main))
            .or(screens.first())
    }

    /// The place to open at. With `centered`, that is the center.
    fn open(&self, place: Option<&WindowPlace>, centered: Option<&config::Size>) -> WindowBounds {
        let place = place.filter(|place| self.reaches(place));
        let last = place.map(bounds);
        if let Some(bounds) = last
            && place.is_some_and(|place| place.maximized)
        {
            return WindowBounds::Maximized(bounds);
        }
        let last_size = last.map_or_else(|| self.default_size(), |last| last.size);
        WindowBounds::Windowed(match (centered, last) {
            (Some(size), _) => {
                let first = size.first_extent(self.monitor.work.extent());
                self.center(first.unwrap_or_else(|| self.real(last_size)))
            }
            (None, Some(last)) => last,
            (None, None) => self.center(self.real(last_size)),
        })
    }

    /// Counts in real pixels, as the agent does, to end up at the same place.
    fn center(&self, extent: Extent) -> Bounds<Pixels> {
        let smallest = self.real(MIN_SIZE);
        let rect = self.monitor.work.center(Extent {
            width: extent.width.max(smallest.width),
            height: extent.height.max(smallest.height),
        });
        let logical = |length: i32| px(length as f32 / self.scale());
        let Extent { width, height } = rect.extent();
        Bounds {
            origin: point(logical(rect.left), logical(rect.top)),
            size: size(logical(width), logical(height)),
        }
    }

    fn default_size(&self) -> Size<Pixels> {
        DEFAULT_SIZE
            .min(&self.bounds.size.map(|side| side * MAX_SHARE))
            .max(&MIN_SIZE)
    }

    fn real(&self, size: Size<Pixels>) -> Extent {
        let real = |length: Pixels| (f32::from(length) * self.scale()).round() as i32;
        Extent {
            width: real(size.width),
            height: real(size.height),
        }
    }

    fn scale(&self) -> f32 {
        self.monitor.full.extent().width as f32 / f32::from(self.bounds.size.width)
    }

    fn reaches(&self, place: &WindowPlace) -> bool {
        let window = bounds(place);
        let title_bar = Bounds {
            origin: window.origin,
            size: size(window.size.width, REACHABLE.height),
        };
        let shown = self.bounds.intersect(&title_bar).size;
        shown.width >= REACHABLE.width && shown.height >= REACHABLE.height
    }
}

fn name(display: &dyn PlatformDisplay) -> Option<String> {
    display.uuid().ok().map(|uuid| uuid.to_string())
}

/// Remembers the place, and writes the settings that aren't saved yet, when
/// the window closes.
pub fn save_on_close(window: &Window, cx: &App) {
    window.on_window_should_close(cx, |window, cx| {
        Store::save_now(cx);
        let screen = window
            .display(cx)
            .and_then(|display| name(display.as_ref()));
        // Without it, the window opens in the middle again.
        let _ = window_place::save(&place(window.window_bounds(), screen));
        true
    });
}

fn place(bounds: WindowBounds, screen: Option<String>) -> WindowPlace {
    let maximized = matches!(bounds, WindowBounds::Maximized(_));
    let bounds = bounds.get_bounds();
    let round = |value: Pixels| f32::from(value).round() as i32;
    WindowPlace {
        x: round(bounds.origin.x),
        y: round(bounds.origin.y),
        width: round(bounds.size.width),
        height: round(bounds.size.height),
        maximized,
        screen,
    }
}

fn bounds(place: &WindowPlace) -> Bounds<Pixels> {
    Bounds {
        origin: point(px(place.x as f32), px(place.y as f32)),
        size: size(px(place.width as f32), px(place.height as f32)).max(&MIN_SIZE),
    }
}

#[cfg(test)]
mod tests {
    // GPUI has a test attribute too, for tests with a window.
    use core::prelude::v1::test;

    use wenter_core::config::Preset;

    use super::*;

    const HOME: WindowPlace = WindowPlace {
        x: 100,
        y: 50,
        width: 900,
        height: 700,
        maximized: false,
        screen: None,
    };

    /// With a taskbar of 40 pixels at the bottom.
    fn screen(name: &str, left: i32, (width, height): (i32, i32), scale: f32) -> Screen {
        let full = Rect {
            left,
            top: 0,
            right: left + width,
            bottom: height,
        };
        let logical = |length: i32| px(length as f32 / scale);
        Screen {
            id: DisplayId::new(1),
            name: Some(name.to_owned()),
            bounds: Bounds {
                origin: point(logical(left), px(0.)),
                size: size(logical(width), logical(height)),
            },
            monitor: Monitor {
                full,
                work: Rect {
                    bottom: height - 40,
                    ..full
                },
            },
        }
    }

    fn full_hd() -> Screen {
        screen("main", 0, (1920, 1080), 1.)
    }

    fn sized(preset: Preset) -> config::Size {
        config::Size {
            presets: vec![preset],
            ..Default::default()
        }
    }

    fn windowed(x: f32, y: f32, width: f32, height: f32) -> WindowBounds {
        WindowBounds::Windowed(Bounds {
            origin: point(px(x), px(y)),
            size: size(px(width), px(height)),
        })
    }

    #[test]
    fn places_survive_a_restart() {
        let maximized = WindowPlace {
            maximized: true,
            screen: Some("main".to_owned()),
            ..HOME
        };
        for old in [HOME, maximized] {
            // Whoever maximized the window gets that back, centered or not.
            let centered = sized(Preset::percent(50, 50));
            let centered = old.maximized.then_some(&centered);
            let opened = full_hd().open(Some(&old), centered);
            assert_eq!(place(opened, old.screen.clone()), old);
        }
    }

    #[test]
    fn it_opens_in_the_center_at_the_chosen_size() {
        let half = sized(Preset::percent(50, 50));
        let keep = config::Size {
            resize: false,
            ..half.clone()
        };
        let open = |place, size| full_hd().open(place, Some(size));
        for place in [None, Some(&HOME)] {
            assert_eq!(open(place, &half), windowed(480., 260., 960., 520.));
        }
        assert_eq!(open(Some(&HOME), &keep), windowed(510., 170., 900., 700.));
        assert_eq!(open(None, &keep), windowed(420., 140., 1080., 760.));
        assert_eq!(full_hd().open(None, None), open(None, &keep));
        // Never smaller than GPUI lets it be.
        let small = sized(Preset::pixels(200, 200));
        assert_eq!(open(None, &small), windowed(600., 260., 720., 520.));
    }

    #[test]
    fn the_center_is_exact_on_a_scaled_screen() {
        let screen = screen("scaled", 1920, (2880, 1800), 1.5);
        let size = sized(Preset::percent(75, 75));
        let bounds = screen.open(None, Some(&size)).get_bounds();
        let work = screen.monitor.work;
        let expected = work.center(size.first_extent(work.extent()).unwrap());
        // As GPUI turns them into real pixels.
        let real = |length: Pixels| (f32::from(length) * 1.5).round() as i32;
        assert_eq!(
            (real(bounds.origin.x), real(bounds.origin.y)),
            (expected.left, expected.top)
        );
        assert_eq!(screen.real(bounds.size), expected.extent());
    }

    #[test]
    fn it_returns_to_the_screen_it_was_on() {
        // Both have a place at 1000, 50 when counted in GPUI's pixels.
        let screens = [full_hd(), screen("second", 1920, (3840, 2160), 2.)];
        let choose = |x, name: Option<&str>| {
            let place = WindowPlace {
                x,
                screen: name.map(str::to_owned),
                ..HOME
            };
            Screen::choose(&screens, Some(&place)).unwrap().name.clone()
        };
        assert_eq!(choose(1000, Some("second")).as_deref(), Some("second"));
        assert_eq!(choose(1000, Some("main")).as_deref(), Some("main"));
        // Without a known name, the place decides.
        for name in [None, Some("gone")] {
            assert_eq!(choose(2500, name).as_deref(), Some("second"));
            assert_eq!(choose(9000, name).as_deref(), Some("main"));
        }
        let first = Screen::choose(&screens, None).unwrap();
        assert_eq!(first.name.as_deref(), Some("main"));
        assert!(Screen::choose(&[], Some(&HOME)).is_none());
    }

    #[test]
    fn a_window_has_to_be_within_reach() {
        let at = |x, y| full_hd().reaches(&WindowPlace { x, y, ..HOME });
        assert!(at(100, 50) && at(-700, 0) && at(1700, 900));
        // On a screen that is gone, too far aside, and above the screen.
        assert!(!at(2500, 50) && !at(-850, 0) && !at(100, -100));
    }
}
