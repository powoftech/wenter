use wenter_core::{
    config::Tap,
    tap::{KeyEvent::*, TapDetector},
};

fn detector() -> TapDetector {
    TapDetector::new(&Tap::default())
}

fn tap(detector: &mut TapDetector, at: u64) -> bool {
    detector.on_key(TargetDown, at);
    detector.on_key(TargetUp, at + 50)
}

#[test]
fn three_quick_taps_trigger_once() {
    let mut d = detector();
    assert_eq!([0, 200, 400].map(|t| tap(&mut d, t)), [false, false, true]);
    assert!(!tap(&mut d, 600), "the count starts over after a trigger");
}

#[test]
fn timeout_runs_from_first_press_to_last_release() {
    let mut d = detector();
    assert_eq!([0, 500, 1000].map(|t| tap(&mut d, t)), [false, false, true]);
    let mut d = detector();
    assert_eq!([0, 500, 1001].map(|t| tap(&mut d, t)), [false; 3]);
    assert!(tap(&mut d, 1200), "a late start still counts recent taps");
}

#[test]
fn another_key_between_or_during_taps_resets() {
    let mut d = detector();
    tap(&mut d, 0);
    tap(&mut d, 100);
    d.on_key(OtherDown, 180);
    assert!(!tap(&mut d, 200));

    let mut d = detector();
    tap(&mut d, 0);
    tap(&mut d, 100);
    d.on_key(TargetDown, 200);
    d.on_key(OtherDown, 220);
    assert!(!d.on_key(TargetUp, 240));
}

#[test]
fn auto_repeat_and_long_holds_do_not_count() {
    let mut d = detector();
    for t in 0..10 {
        d.on_key(TargetDown, t * 30);
    }
    assert!(!d.on_key(TargetUp, 300), "a repeating key is one tap");

    let mut d = detector();
    tap(&mut d, 0);
    tap(&mut d, 100);
    d.on_key(TargetDown, 200);
    assert!(!d.on_key(TargetUp, 601));
}

#[test]
fn a_release_without_a_press_is_ignored() {
    let mut d = detector();
    assert!(!d.on_key(TargetUp, 0));
    assert_eq!([10, 200, 400].map(|t| tap(&mut d, t)), [false, false, true]);
}

#[test]
fn a_click_while_the_key_is_held_is_no_tap() {
    let mut d = detector();
    assert!(!d.is_pressing());
    for t in [0, 200, 400] {
        d.on_key(TargetDown, t);
        assert!(d.is_pressing());
        d.on_key(OtherDown, t + 20);
        assert!(!d.is_pressing(), "one click is enough");
        assert!(!d.on_key(TargetUp, t + 50));
    }
}
