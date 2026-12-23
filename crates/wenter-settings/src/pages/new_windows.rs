use gpui_kit::App;
use wenter_core::{config::NewWindowSize, text::NewWindowsText};

use super::{choice, switch};
use crate::{
    components::page::{Group, Page},
    store::Store,
};

pub fn page(text: &'static NewWindowsText, cx: &App) -> Page {
    let disabled = !Store::config(cx).new_windows.enabled;
    Page::new(text.title).group(
        Group::new()
            .row(switch(
                text.center,
                Some(text.center_detail),
                false,
                |config| config.new_windows.enabled,
                |config, on| config.new_windows.enabled = on,
                cx,
            ))
            .row(choice(
                text.size,
                [NewWindowSize::Keep, NewWindowSize::First]
                    .map(|size| (size, (text.size_name)(size)))
                    .to_vec(),
                disabled,
                |config| config.new_windows.size,
                |config, size| config.new_windows.size = size,
                cx,
            ))
            .row(switch(
                text.dialogs,
                Some(text.dialogs_detail),
                disabled,
                |config| config.new_windows.dialogs,
                |config, on| config.new_windows.dialogs = on,
                cx,
            )),
    )
}
