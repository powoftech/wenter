mod appearance;
mod first_start;
mod model;
mod store;

pub use appearance::{
    AccentChoice, AccentPreset, Appearance, ColorError, ModeChoice, Rgb, SidebarState,
};
pub use first_start::{opens_settings_at_start, remember_start};
pub use model::{
    Config, General, MAX_PRESETS, PERCENT, PRESSES, Preset, ShortcutTrigger, Size, TIMEOUT_MS, Tap,
    TapKey,
};
pub use store::{StoreError, default_path, load, save};
