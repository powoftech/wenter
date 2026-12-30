use gpui_kit::{prelude::*, *};
use wenter_core::{
    config::{AutoSize, Config},
    text::AutomaticText,
};

use super::{choice, toggle};
use crate::{
    components::{
        expander::{Expander, flip},
        icons::Icon,
        page::{Page, Section},
        setting_row::SettingRow,
    },
    store::Store,
};

/// Windows that are centered without a trigger.
pub struct AutomaticPage {
    new_open: bool,
    restored_open: bool,
    _on_store_change: Subscription,
}

impl AutomaticPage {
    pub fn new(cx: &mut Context<Self>) -> Self {
        Self {
            new_open: true,
            restored_open: true,
            _on_store_change: cx.observe(&Store::global(cx), |_, _, cx| cx.notify()),
        }
    }

    fn new_windows(&self, text: &'static AutomaticText, cx: &Context<Self>) -> impl IntoElement {
        let disabled = !Store::config(cx).new_windows.enabled;
        let on = toggle(
            text.new_windows,
            |config| config.new_windows.enabled,
            |config, on| config.new_windows.enabled = on,
            cx,
        );
        let dialogs = toggle(
            text.dialogs,
            |config| config.new_windows.dialogs,
            |config, on| config.new_windows.dialogs = on,
            cx,
        );
        let header = SettingRow::new("header", text.new_windows)
            .icon(Icon::WindowNew)
            .detail(text.new_windows_detail)
            .control(on);
        let flip = flip(|this: &mut Self| &mut this.new_open, cx);
        Expander::new("new-windows", header, self.new_open, flip)
            .child(size_row(
                text,
                text.new_windows,
                disabled,
                |config| config.new_windows.size,
                |config, size| config.new_windows.size = size,
                cx,
            ))
            .child(
                SettingRow::new("dialogs", text.dialogs)
                    .detail(text.dialogs_detail)
                    .control(dialogs.disabled(disabled)),
            )
    }

    fn restored_windows(
        &self,
        text: &'static AutomaticText,
        cx: &Context<Self>,
    ) -> impl IntoElement {
        let on = toggle(
            text.restored_windows,
            |config| config.restored_windows.enabled,
            |config, on| config.restored_windows.enabled = on,
            cx,
        );
        let header = SettingRow::new("header", text.restored_windows)
            .icon(Icon::WindowRestored)
            .detail(text.restored_windows_detail)
            .control(on);
        let flip = flip(|this: &mut Self| &mut this.restored_open, cx);
        Expander::new("restored-windows", header, self.restored_open, flip).child(size_row(
            text,
            text.restored_windows,
            !Store::config(cx).restored_windows.enabled,
            |config| config.restored_windows.size,
            |config, size| config.restored_windows.size = size,
            cx,
        ))
    }
}

impl Render for AutomaticPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let text = &Store::text(cx).automatic;
        Page::new(text.title).child(
            Section::new()
                .child(self.new_windows(text, cx))
                .child(self.restored_windows(text, cx)),
        )
    }
}

/// The size of the windows that `group` is about.
fn size_row(
    text: &'static AutomaticText,
    group: &'static str,
    disabled: bool,
    get: fn(&Config) -> AutoSize,
    set: fn(&mut Config, AutoSize),
    cx: &App,
) -> SettingRow {
    let size = choice(
        format!("{group}: {}", text.size),
        [AutoSize::Keep, AutoSize::First]
            .map(|size| (size, (text.size_name)(size)))
            .to_vec(),
        get,
        set,
        cx,
    );
    SettingRow::new("size", text.size).control(size.disabled(disabled))
}
