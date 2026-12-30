use gpui_kit::{Rgba, rgb};

/// The shades of Windows' accent color that its controls use in each mode.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Accent {
    pub on_dark: Rgba,
    pub on_light: Rgba,
}

impl Default for Accent {
    /// Windows' own blue.
    fn default() -> Self {
        Self {
            on_dark: rgb(0x4CC2FF),
            on_light: rgb(0x005FB8),
        }
    }
}
