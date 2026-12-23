//! How the two parts of Wenter find and start each other. Both run from the
//! same file: the agent in the notification area, and the settings window.

pub mod agent;
pub mod exit;
mod lock;
pub mod settings_window;

pub use lock::Lock;
