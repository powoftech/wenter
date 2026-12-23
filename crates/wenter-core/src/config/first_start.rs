//! Remembers whether settings were ever opened, next to the settings file but
//! not in it, so restoring the defaults doesn't count as a first start.

use std::{
    fs, io,
    path::{Path, PathBuf},
};

use super::Config;

/// Whether starting Wenter opens settings too.
pub fn opens_settings_at_start(config_path: &Path, config: &Config) -> bool {
    config.general.open_settings_on_start || !marker(config_path).exists()
}

/// Call once settings are open.
pub fn remember_start(config_path: &Path) -> io::Result<()> {
    let marker = marker(config_path);
    if let Some(folder) = marker.parent() {
        fs::create_dir_all(folder)?;
    }
    fs::write(marker, "")
}

fn marker(config_path: &Path) -> PathBuf {
    config_path.with_file_name("opened")
}
