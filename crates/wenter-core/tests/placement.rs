use wenter_core::{
    config::{Preset, Size, Unit},
    geometry::{Extent, Insets, Rect, next_monitor},
    history::{History, Placement},
    window_place::WindowPlace,
};

const fn rect(left: i32, top: i32, right: i32, bottom: i32) -> Rect {
    Rect {
        left,
        top,
        right,
        bottom,
    }
}

#[test]
fn scales_and_centers_in_the_work_area() {
    let work = rect(0, 0, 3840, 2088);
    let size = Preset::percent(90, 90).extent(work.extent());
    assert_eq!(
        size,
        Extent {
            width: 3456,
            height: 1879
        }
    );
    assert_eq!(work.center(size), rect(192, 104, 3648, 1983));
}

#[test]
fn handles_monitors_at_negative_coordinates_and_side_taskbars() {
    let work = rect(-1920, -200, -60, 880);
    let placed = work.center(Extent {
        width: 1000,
        height: 500,
    });
    assert_eq!(placed, rect(-1490, 90, -490, 590));
}

#[test]
fn oversized_windows_keep_their_title_bar_on_screen() {
    let work = rect(0, 40, 1000, 800);
    let placed = work.center(Extent {
        width: 1400,
        height: 900,
    });
    assert_eq!((placed.left, placed.top), (0, 40));
}

#[test]
fn invisible_borders_are_measured_and_added_back() {
    let outer = rect(100, 100, 900, 700);
    let visible = rect(111, 100, 889, 689);
    let insets = Insets::between(outer, visible);
    assert_eq!(visible.expand(insets), outer);
}

const HERE: Rect = rect(0, 0, 100, 100);

const fn at(rect: Rect) -> Placement {
    Placement {
        rect,
        maximized: false,
    }
}

#[test]
fn repeating_steps_through_presets_and_loops() {
    let mut history = History::default();
    let steps: Vec<_> = (0..4)
        .map(|_| {
            let next = history.next_preset(7, at(HERE), 3);
            history.record(7, at(HERE), HERE, Some(next));
            next
        })
        .collect();
    assert_eq!(steps, [0, 1, 2, 0]);
}

#[test]
fn moved_or_different_windows_start_over() {
    let mut history = History::default();
    history.record(7, at(HERE), HERE, Some(0));
    let next = |history: &History, rect, count| history.next_preset(7, at(rect), count);
    assert_eq!(next(&history, rect(2, 0, 98, 100), 3), 1, "tolerance");
    assert_eq!(next(&history, rect(3, 0, 103, 100), 3), 0, "moved");
    assert_eq!(history.next_preset(8, at(HERE), 3), 0, "other window");
    let maximized = Placement {
        rect: HERE,
        maximized: true,
    };
    assert_eq!(history.next_preset(7, maximized, 3), 0, "maximized");
    history.record(7, at(HERE), HERE, Some(2));
    assert_eq!(next(&history, HERE, 1), 0, "fewer presets");
    history.record(7, at(HERE), HERE, Some(0));
    history.restart_presets();
    assert_eq!(next(&history, HERE, 3), 0, "restarted");
}

#[test]
fn windows_keep_their_step_while_you_use_another() {
    let mut history = History::default();
    history.record(7, at(HERE), HERE, Some(0));
    history.record(8, at(HERE), HERE, Some(1));
    assert_eq!(history.next_preset(7, at(HERE), 3), 1);
    assert_eq!(history.next_preset(8, at(HERE), 3), 2);
}

#[test]
fn the_original_place_survives_every_step_until_someone_moves_the_window() {
    let (start, first, second) = (rect(5, 5, 50, 50), HERE, rect(10, 10, 90, 90));
    let maximized = Placement {
        rect: start,
        maximized: true,
    };
    let mut history = History::default();
    assert_eq!(history.original(7), None);
    history.record(7, maximized, first, Some(0));
    history.record(7, at(first), second, Some(1));
    history.restart_presets();
    history.record(7, at(second), first, Some(0));
    assert_eq!(history.original(7), Some(maximized));

    let moved = at(rect(300, 300, 400, 400));
    history.record(7, moved, first, Some(0));
    assert_eq!(history.original(7), Some(moved));
    history.forget(7);
    assert_eq!(history.original(7), None);
}

#[test]
fn only_recent_windows_are_remembered() {
    let mut history = History::default();
    for window in 0..100 {
        history.record(window, at(HERE), HERE, None);
    }
    let remembered = (0..100).filter(|window| history.original(*window).is_some());
    assert_eq!(
        remembered.collect::<Vec<_>>(),
        (68..100).collect::<Vec<_>>()
    );
}

#[test]
fn monitors_take_turns_from_left_to_right() {
    let [left, main, below] = [
        rect(-1920, 200, 0, 1280),
        rect(0, 0, 3840, 2160),
        rect(0, 2160, 1920, 3240),
    ];
    let monitors = [main, below, left];
    assert_eq!(next_monitor(&monitors, left), Some(0));
    assert_eq!(next_monitor(&monitors, main), Some(1));
    assert_eq!(next_monitor(&monitors, below), Some(2));
    assert_eq!(next_monitor(&[main], main), None);
    assert_eq!(next_monitor(&monitors, HERE), None, "unplugged meanwhile");
}

#[test]
fn windows_keep_their_share_of_another_monitor() {
    let extent = |width, height| Extent { width, height };
    let (small, large) = (extent(1920, 1040), extent(3840, 2080));
    assert_eq!(extent(960, 520).carry(small, large), extent(1920, 1040));
    assert_eq!(extent(3456, 1872).carry(large, small), extent(1728, 936));
    assert_eq!(extent(5000, 100).carry(large, small), extent(1920, 50));
}

#[test]
fn pixel_sizes_are_exact_but_never_larger_than_the_screen() {
    let extent = |width, height| Extent { width, height };
    let work = extent(1920, 1040);
    let hd = Preset::pixels(1280, 720);
    assert_eq!(hd.extent(work), extent(1280, 720));
    assert_eq!(Preset::pixels(3840, 720).extent(work), extent(1920, 720));
}

#[test]
fn the_first_size_counts_unless_windows_keep_theirs() {
    let work = rect(0, 0, 1920, 1040).extent();
    let mut size = Size {
        presets: vec![Preset::percent(50, 50), Preset::pixels(1280, 720)],
        ..Size::default()
    };
    assert_eq!(
        size.first_extent(work),
        Some(Preset::percent(50, 50).extent(work))
    );
    size.presets.remove(0);
    assert_eq!(
        size.first_extent(work),
        Some(Preset::pixels(1280, 720).extent(work))
    );
    size.resize = false;
    assert_eq!(size.first_extent(work), None);
}

#[test]
fn places_from_older_versions_still_load() {
    let old = "x = 1\ny = 2\nwidth = 900\nheight = 700\nmaximized = true\n";
    let mut place: WindowPlace = toml::from_str(old).unwrap();
    assert_eq!((place.x, place.maximized, &place.screen), (1, true, &None));
    place.screen = Some("main".to_owned());
    let saved = toml::to_string(&place).unwrap();
    assert_eq!(toml::from_str::<WindowPlace>(&saved).unwrap(), place);
}

#[test]
fn switching_units_keeps_the_size_about_the_same() {
    let work = Extent {
        width: 1920,
        height: 1040,
    };
    let half = Preset::percent(50, 100);
    let pixels = half.converted(Unit::Pixels, work);
    assert_eq!(pixels, Preset::pixels(960, 1040));
    assert_eq!(pixels.converted(Unit::Percent, work), half);
    assert_eq!(half.converted(Unit::Percent, work), half);
    let tiny = Preset::pixels(200, 200).converted(Unit::Percent, work);
    assert_eq!(tiny, Preset::percent(20, 20), "stays in range");
}
