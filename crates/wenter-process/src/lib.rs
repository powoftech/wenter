//! How the two parts of Wenter find and start each other: the agent in the
//! notification area, and the settings window. Each is a program of its own.

pub mod agent;
pub mod exit;
mod lock;
mod program;
pub mod settings_window;

pub use lock::Lock;
pub use program::Program;
