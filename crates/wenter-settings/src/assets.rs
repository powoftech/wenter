use std::borrow::Cow;

use gpui_kit::assets::{Assets, icon_assets};
use gpui_kit::{AssetSource, Result, SharedString};

// Icons this app uses that the default bundle leaves out.
icon_assets!(
    ExtraIcons,
    [
        AppWindow,
        ChevronDown,
        ChevronUp,
        Keyboard,
        LayoutGrid,
        Palette,
        PanelLeftClose,
        PanelLeftOpen,
        Trash
    ]
);

/// The default component icons plus the app's own.
pub struct AppAssets;

impl AssetSource for AppAssets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        match ExtraIcons.load(path)? {
            Some(icon) => Ok(Some(icon)),
            None => Assets.load(path),
        }
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        let mut paths = Assets.list(path)?;
        paths.extend(ExtraIcons.list(path)?);
        Ok(paths)
    }
}
