use wenter_core::{
    config::Preset,
    cycle::Cycle,
    geometry::{Extent, Insets, Rect},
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
    let size = work.extent().scale(Preset::new(90, 90));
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

#[test]
fn repeating_steps_through_presets_and_loops() {
    let (window, place) = (7, rect(0, 0, 100, 100));
    let mut cycle = Cycle::default();
    let steps: Vec<_> = (0..4)
        .map(|_| {
            let next = cycle.next(window, place, 3);
            cycle.record(window, place, next);
            next
        })
        .collect();
    assert_eq!(steps, [0, 1, 2, 0]);
}

#[test]
fn moved_or_different_windows_start_over() {
    let mut cycle = Cycle::default();
    cycle.record(7, rect(0, 0, 100, 100), 0);
    assert_eq!(cycle.next(7, rect(2, 0, 98, 100), 3), 1, "within tolerance");
    assert_eq!(cycle.next(7, rect(3, 0, 103, 100), 3), 0, "moved");
    assert_eq!(cycle.next(8, rect(0, 0, 100, 100), 3), 0, "other window");
    cycle.record(7, rect(0, 0, 100, 100), 2);
    assert_eq!(cycle.next(7, rect(0, 0, 100, 100), 1), 0, "fewer presets");
    cycle.record(7, rect(0, 0, 100, 100), 0);
    cycle.reset();
    assert_eq!(cycle.next(7, rect(0, 0, 100, 100), 3), 0, "reset");
}
