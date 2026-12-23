//! What both parts of Wenter ask Windows: which windows, apps and monitors
//! there are, and whether the settings file changed.

mod app;
mod folder_watch;
mod monitor;
mod target;
mod text_scale;

pub use app::open_apps;
pub use folder_watch::{FolderWatch, Wake};
pub use monitor::Monitor;
pub use target::Target;
pub use text_scale::text_scale;
