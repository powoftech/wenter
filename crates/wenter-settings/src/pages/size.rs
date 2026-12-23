use gpui_kit::{App, Entity};
use wenter_core::text::SizeText;

use super::switch;
use crate::components::{
    page::{Group, Page},
    preset_list::PresetList,
};

pub fn page(text: &'static SizeText, presets: &Entity<PresetList>, cx: &App) -> Page {
    Page::new(text.title)
        .group(
            Group::new()
                .row(switch(
                    text.resize,
                    Some(text.resize_detail),
                    false,
                    |config| config.size.resize,
                    |config, on| config.size.resize = on,
                    cx,
                ))
                .row(presets.clone()),
        )
        .group(
            Group::new()
                .row(switch(
                    text.fixed_size,
                    Some(text.fixed_size_detail),
                    false,
                    |config| config.size.force_non_resizable,
                    |config, on| config.size.force_non_resizable = on,
                    cx,
                ))
                .row(switch(
                    text.label,
                    Some(text.label_detail),
                    false,
                    |config| config.size.show_label,
                    |config, on| config.size.show_label = on,
                    cx,
                )),
        )
}
