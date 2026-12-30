//! What Wenter may do with the windows of each app.

use std::fmt;

use serde::{Deserialize, Serialize};

use super::{
    AppLocation, Config,
    size::{self, Preset, Size},
};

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
    /// Center its windows when they stop being maximized, when that is turned on.
    #[serde(default)]
    pub restored_windows: bool,
    /// React to key taps and shortcuts while it is in front.
    #[serde(default = "yes")]
    pub triggers: bool,
    #[serde(default)]
    pub size: AppSize,
    /// Its own sizes, kept while another choice is in use.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub presets: Vec<Preset>,
    /// Where to find its name and icon. Rules apply without it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub location: Option<AppLocation>,
}

/// Which sizes the windows of an app get.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AppSize {
    /// The same as all other apps.
    #[default]
    Shared,
    /// Whatever they have.
    Keep,
    Own,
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
    pub fn new(name: AppName, location: Option<AppLocation>) -> Self {
        Self {
            name,
            new_windows: false,
            restored_windows: false,
            triggers: true,
            size: AppSize::default(),
            presets: Vec::new(),
            location,
        }
    }
}

impl Config {
    pub fn app(&self, name: &AppName) -> Option<&AppRule> {
        self.apps.iter().find(|rule| rule.name == *name)
    }

    /// What to do with the size of a window, given the rule for its app.
    pub fn size_for(&self, rule: Option<&AppRule>) -> Size {
        let shared = self.size.clone();
        let Some(rule) = rule else {
            return shared;
        };
        match rule.size {
            AppSize::Shared => shared,
            AppSize::Keep => Size {
                resize: false,
                ..shared
            },
            AppSize::Own => Size {
                resize: true,
                presets: rule.presets.clone(),
                ..shared
            },
        }
    }

    pub fn app_mut(&mut self, name: &AppName) -> Option<&mut AppRule> {
        self.apps.iter_mut().find(|rule| rule.name == *name)
    }
}

/// Drops names that can't match, keeps the first of each, and fixes the rest.
pub(super) fn normalize(apps: &mut Vec<AppRule>) {
    let mut kept: Vec<AppRule> = Vec::new();
    for mut rule in apps.drain(..) {
        rule.name = AppName::new(rule.name.as_str());
        rule.location = rule.location.filter(AppLocation::is_valid);
        if rule.size == AppSize::Own || !rule.presets.is_empty() {
            size::normalize(&mut rule.presets);
        }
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
