mod action;
mod appearance;
mod apps;
mod first_start;
mod model;
mod store;

pub use action::Action;
pub use appearance::{
    AccentChoice, AccentPreset, Appearance, ColorError, ModeChoice, Rgb, SidebarState,
};
pub use apps::{AppName, AppRule, MAX_APPS};
pub use first_start::{opens_settings_at_start, remember_start};
pub use model::{
    Config, General, MAX_PRESETS, NewWindowSize, NewWindows, PERCENT, PRESSES, Preset,
    ShortcutTrigger, Size, TIMEOUT_MS, Tap, TapKey,
};
pub use store::{StoreError, default_path, load, save};
