//! What Wenter may do with the windows of each app.

use std::fmt;

use serde::{Deserialize, Serialize};

use super::Config;

pub const MAX_APPS: usize = 100;
/// The longest file name Windows allows.
const MAX_NAME: usize = 255;

/// The file name of a program, such as `chrome.exe`. Like Windows, it ignores
/// upper and lower case.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppName(String);

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AppRule {
    pub name: AppName,
    /// Center its new windows, when that is turned on.
    #[serde(default)]
    pub new_windows: bool,
    /// React to key taps and shortcuts while it is in front.
    #[serde(default = "yes")]
    pub triggers: bool,
}

impl AppName {
    pub fn new(name: &str) -> Self {
        Self(name.trim().to_owned())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    fn is_file_name(&self) -> bool {
        !self.0.is_empty()
            && self.0.chars().count() <= MAX_NAME
            && !self
                .0
                .contains(|c: char| c.is_control() || r#"\/:*?"<>|"#.contains(c))
    }
}

impl PartialEq for AppName {
    fn eq(&self, other: &Self) -> bool {
        let lower = |name: &Self| name.0.to_lowercase();
        lower(self) == lower(other)
    }
}

impl Eq for AppName {}

impl fmt::Display for AppName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl AppRule {
    /// Most apps are added to stop them from moving by themselves.
    pub fn new(name: AppName) -> Self {
        Self {
            name,
            new_windows: false,
            triggers: true,
        }
    }
}

impl Config {
    pub fn app(&self, name: &AppName) -> Option<&AppRule> {
        self.apps.iter().find(|rule| rule.name == *name)
    }

    pub fn app_mut(&mut self, name: &AppName) -> Option<&mut AppRule> {
        self.apps.iter_mut().find(|rule| rule.name == *name)
    }
}

/// Drops names that can't match and keeps the first of each.
pub(super) fn normalize(apps: &mut Vec<AppRule>) {
    let mut kept: Vec<AppRule> = Vec::new();
    for mut rule in apps.drain(..) {
        rule.name = AppName::new(rule.name.as_str());
        if kept.len() < MAX_APPS
            && rule.name.is_file_name()
            && kept.iter().all(|other| other.name != rule.name)
        {
            kept.push(rule);
        }
    }
    *apps = kept;
}

fn yes() -> bool {
    true
}
