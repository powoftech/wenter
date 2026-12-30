//! Microsoft's Fluent icons, for this app and for GPUI Kit's own controls.

use std::borrow::Cow;

use gpui_kit::{AssetSource, Result, SharedString, assets::Assets, component::IconNamed};

/// The app's own icon, as an image.
pub const LOGO: &str = "app/icon.svg";

macro_rules! icons {
    (app { $($name:ident => $file:literal,)* } toolkit { $($toolkit:literal,)* }) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub enum Icon { $($name,)* }

        impl IconNamed for Icon {
            fn path(self) -> SharedString {
                match self { $(Self::$name => concat!("fluent/", $file, ".svg"),)* }.into()
            }
        }

        fn fluent(name: &str) -> Option<&'static [u8]> {
            match name {
                $($file => Some(include_bytes!(concat!("../../assets/icons/", $file, ".svg"))),)*
                $($toolkit => Some(include_bytes!(concat!("../../assets/icons/", $toolkit, ".svg"))),)*
                _ => None,
            }
        }
    };
}

icons! {
    app {
        Accessibility => "accessibility",
        App => "app",
        Apps => "apps",
        AppsFilled => "apps-filled",
        ArrowDown => "arrow-down",
        ArrowUp => "arrow-up",
        Center => "center",
        ChevronDown => "chevron-down",
        ChevronUp => "chevron-up",
        DarkTheme => "dark-theme",
        Delete => "delete",
        Error => "circle-x",
        File => "file",
        Info => "info",
        Keyboard => "keyboard",
        KeyboardFilled => "keyboard-filled",
        Label => "label",
        Language => "language",
        Lock => "lock",
        Menu => "menu",
        More => "more",
        NextMonitor => "next-monitor",
        Open => "open",
        Plus => "plus",
        Power => "power",
        Reset => "reset",
        Resize => "resize",
        ResizeFilled => "resize-filled",
        Settings => "settings",
        SettingsFilled => "settings-filled",
        Sizes => "sizes",
        Tap => "tap",
        Undo => "undo",
        Wand => "wand",
        WandFilled => "wand-filled",
        Warning => "triangle-alert",
        WindowNew => "window-new",
        WindowRestored => "window-restored",
    }
    // Only drawn by the toolkit's own controls.
    toolkit {
        "check",
        "chevron-left",
        "chevron-right",
        "circle-check",
        "close",
    }
}

/// Serves the Fluent icons, also in place of those that GPUI Kit's controls
/// draw. The rest of the kit's icons stay as they are.
pub struct Icons;

impl AssetSource for Icons {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        if path == LOGO {
            // GPUI scales the large drawing down roughly, which loses its shape.
            let logo = include_bytes!("../../../../assets/icon/app-small.svg");
            return Ok(Some(Cow::Borrowed(logo)));
        }
        let name = path
            .strip_prefix("fluent/")
            .or_else(|| path.strip_prefix("icons/"))
            .and_then(|name| name.strip_suffix(".svg"));
        match name.and_then(fluent) {
            Some(icon) => Ok(Some(Cow::Borrowed(icon))),
            None => Assets.load(path),
        }
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        Assets.list(path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_toolkit_gets_the_same_icons() {
        let load = |path: &str| Icons.load(path).unwrap().unwrap();
        assert_eq!(
            load("icons/chevron-down.svg"),
            load(&Icon::ChevronDown.path())
        );
        assert!(!load("icons/check.svg").is_empty() && !load(LOGO).is_empty());
        assert!(!load("icons/search.svg").is_empty(), "others still work");
    }
}
