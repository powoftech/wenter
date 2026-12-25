mod action;
mod appearance;
mod apps;
mod automatic;
mod first_start;
mod location;
mod model;
mod size;
mod store;

pub use action::Action;
pub use appearance::{
    AccentChoice, AccentPreset, Appearance, ColorError, ModeChoice, Rgb, SidebarState,
};
pub use apps::{AppName, AppRule, AppSize, MAX_APPS};
pub use automatic::Occasion;
pub use first_start::{opens_settings_at_start, remember_start};
pub use location::AppLocation;
pub use model::{
    AutoSize, Config, General, NewWindows, PRESSES, RestoredWindows, ShortcutTrigger, TIMEOUT_MS,
    Tap, TapKey,
};
pub use size::{MAX_PRESETS, Preset, Size, Unit};
pub use store::{StoreError, default_path, load, save};
