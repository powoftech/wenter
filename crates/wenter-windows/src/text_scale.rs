use std::ops::RangeInclusive;

use windows_registry::CURRENT_USER;

const KEY: &str = r"Software\Microsoft\Accessibility";
/// In percent.
const RANGE: RangeInclusive<u32> = 100..=225;

/// The text size chosen in Windows' accessibility settings. 1 is normal.
pub fn text_scale() -> f32 {
    let percent = CURRENT_USER
        .open(KEY)
        .and_then(|key| key.get_u32("TextScaleFactor"))
        .unwrap_or(*RANGE.start());
    percent.clamp(*RANGE.start(), *RANGE.end()) as f32 / 100.
}
