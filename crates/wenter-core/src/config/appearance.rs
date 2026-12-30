//! How Wenter looks. The colors on screen are worked out by the settings window.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Appearance {
    pub mode: ModeChoice,
    pub sidebar: SidebarState,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ModeChoice {
    /// Whatever Windows uses for apps.
    #[default]
    System,
    Light,
    Dark,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SidebarState {
    #[default]
    Expanded,
    /// Only icons.
    Collapsed,
}

impl ModeChoice {
    pub const ALL: [Self; 3] = [Self::System, Self::Light, Self::Dark];
}
