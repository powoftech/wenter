use gpui_kit::App;
use wenter_core::{
    config::{AutoSize, Config},
    text::AutomaticText,
};

use super::{named_choice, switch};
use crate::{
    components::{
        page::{Group, Page},
        setting_row::SettingRow,
    },
    store::Store,
};

pub fn page(text: &'static AutomaticText, cx: &App) -> Page {
    Page::new(text.title)
        .group(new_windows(text, cx))
        .group(restored_windows(text, cx))
}

fn new_windows(text: &'static AutomaticText, cx: &App) -> Group {
    let disabled = !Store::config(cx).new_windows.enabled;
    Group::new()
        .row(switch(
            text.new_windows,
            Some(text.new_windows_detail),
            false,
            |config| config.new_windows.enabled,
            |config, on| config.new_windows.enabled = on,
            cx,
        ))
        .row(size_choice(
            text,
            text.new_windows,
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
        ))
}

fn restored_windows(text: &'static AutomaticText, cx: &App) -> Group {
    let disabled = !Store::config(cx).restored_windows.enabled;
    Group::new()
        .row(switch(
            text.restored_windows,
            Some(text.restored_windows_detail),
            false,
            |config| config.restored_windows.enabled,
            |config, on| config.restored_windows.enabled = on,
            cx,
        ))
        .row(size_choice(
            text,
            text.restored_windows,
            disabled,
            |config| config.restored_windows.size,
            |config, size| config.restored_windows.size = size,
            cx,
        ))
}

/// The size of the windows that `group` is about.
fn size_choice(
    text: &'static AutomaticText,
    group: &'static str,
    disabled: bool,
    get: fn(&Config) -> AutoSize,
    set: fn(&mut Config, AutoSize),
    cx: &App,
) -> SettingRow {
    named_choice(
        format!("{group}: {}", text.size),
        text.size,
        [AutoSize::Keep, AutoSize::First]
            .map(|size| (size, (text.size_name)(size)))
            .to_vec(),
        disabled,
        get,
        set,
        cx,
    )
}
