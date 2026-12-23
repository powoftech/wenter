use std::{
    env, fs, io,
    path::{Path, PathBuf},
};

use thiserror::Error;

use super::Config;
use crate::names::APP_NAME;

#[derive(Debug, Error)]
pub enum StoreError {
    #[error("could not access the settings file: {0}")]
    Io(#[from] io::Error),
    #[error("the settings file is not valid: {0}")]
    Parse(#[from] toml::de::Error),
    #[error("could not write the settings: {0}")]
    Serialize(#[from] toml::ser::Error),
}

/// `%APPDATA%\wenter\config.toml`
pub fn default_path() -> Option<PathBuf> {
    let app_data = PathBuf::from(env::var_os("APPDATA")?);
    Some(app_data.join(APP_NAME).join("config.toml"))
}

/// Reads the settings. A missing file means defaults; an unreadable one is an
/// error, so the caller can keep what it already has.
pub fn load(path: &Path) -> Result<Config, StoreError> {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Config::default()),
        Err(error) => return Err(error.into()),
    };
    // Notepad may add a byte-order mark, which TOML does not allow.
    let text = text.strip_prefix('\u{feff}').unwrap_or(&text);
    Ok(toml::from_str::<Config>(text)?.normalized())
}

/// Replaces the file in one step, so a reader never sees half of it.
pub fn save(path: &Path, config: &Config) -> Result<(), StoreError> {
    let text = toml::to_string(config)?;
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    let temporary = path.with_extension("toml.tmp");
    fs::write(&temporary, text)?;
    fs::rename(&temporary, path)?;
    Ok(())
}
