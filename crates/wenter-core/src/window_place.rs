//! Where the settings window was when it closed. This isn't a setting, so it
//! is kept apart from them, in a folder that the agent doesn't watch.

use std::{env, fs, io, path::PathBuf};

use serde::{Deserialize, Serialize};

use crate::names::APP_NAME;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WindowPlace {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
    /// The rest is where it returns to.
    pub maximized: bool,
    /// The monitor it was on. The numbers above count from another point on
    /// each one, so they can't always tell.
    #[serde(default)]
    pub screen: Option<String>,
}

/// `%LOCALAPPDATA%\wenter\window.toml`
fn path() -> Option<PathBuf> {
    let local_app_data = PathBuf::from(env::var_os("LOCALAPPDATA")?);
    Some(local_app_data.join(APP_NAME).join("window.toml"))
}

/// `None` when there is none, or it can't be read.
pub fn load() -> Option<WindowPlace> {
    toml::from_str(&fs::read_to_string(path()?).ok()?).ok()
}

pub fn save(place: &WindowPlace) -> io::Result<()> {
    let path = path().ok_or(io::ErrorKind::NotFound)?;
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    fs::write(path, toml::to_string(place).map_err(io::Error::other)?)
}
