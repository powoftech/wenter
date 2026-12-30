use gpui_kit::{prelude::*, *};

use super::toggle;
use crate::{
    components::{
        card::Card,
        expander::{Expander, flip},
        icons::Icon,
        page::{Page, Section},
        preset_list::{PresetList, SizesOf},
        setting_row::SettingRow,
    },
    store::{Replaced, Store},
};

/// Which sizes windows get.
pub struct SizePage {
    presets: Entity<PresetList>,
    presets_open: bool,
    _subscriptions: [Subscription; 2],
}

impl SizePage {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let store = Store::global(cx);
        Self {
            presets: cx.new(|cx| PresetList::new(SizesOf::AllApps, window, cx)),
            presets_open: true,
            _subscriptions: [
                cx.observe(&store, |_, _, cx| cx.notify()),
                // It holds what was typed into it, so it starts again.
                cx.subscribe_in(&store, window, |this, _, _: &Replaced, window, cx| {
                    this.presets = cx.new(|cx| PresetList::new(SizesOf::AllApps, window, cx));
                    cx.notify();
                }),
            ],
        }
    }
}

impl Render for SizePage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let text = &Store::text(cx).size;
        let resize = toggle(
            text.resize,
            |config| config.size.resize,
            |config, on| config.size.resize = on,
            cx,
        );
        let fixed_size = toggle(
            text.fixed_size,
            |config| config.size.force_non_resizable,
            |config, on| config.size.force_non_resizable = on,
            cx,
        );
        let label = toggle(
            text.label,
            |config| config.size.show_label,
            |config, on| config.size.show_label = on,
            cx,
        );
        let presets = Expander::new(
            "presets",
            SettingRow::new("header", text.presets)
                .icon(Icon::Sizes)
                .detail(text.presets_detail),
            self.presets_open,
            flip(|this: &mut Self| &mut this.presets_open, cx),
        )
        .child(self.presets.clone());
        Page::new(text.title)
            .child(
                Section::new()
                    .child(Card(
                        SettingRow::new("resize", text.resize)
                            .icon(Icon::Resize)
                            .detail(text.resize_detail)
                            .control(resize),
                    ))
                    .child(presets),
            )
            .child(
                Section::new()
                    .child(Card(
                        SettingRow::new("fixed-size", text.fixed_size)
                            .icon(Icon::Lock)
                            .detail(text.fixed_size_detail)
                            .control(fixed_size),
                    ))
                    .child(Card(
                        SettingRow::new("label", text.label)
                            .icon(Icon::Label)
                            .detail(text.label_detail)
                            .control(label),
                    )),
            )
    }
}
