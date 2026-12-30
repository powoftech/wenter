//! Follows the looks chosen in Windows Settings.

use gpui_kit::{App, Global};
use windows::{Foundation::TypedEventHandler, UI::ViewManagement::UISettings, core::Result};

/// Windows only reports changes for as long as this is kept.
struct Watch(#[allow(dead_code)] UISettings);

impl Global for Watch {}

/// Calls `changed` whenever colors, text size, animations or transparency
/// change. Contrast themes change the colors.
pub fn start(cx: &mut App, changed: impl Fn(&mut App) + 'static) {
    let (send, changes) = async_channel::bounded(1);
    let Ok(settings) = listen(send) else {
        return;
    };
    cx.set_global(Watch(settings));
    cx.spawn(async move |cx| {
        while changes.recv().await.is_ok() {
            cx.update(&changed);
        }
    })
    .detach();
}

fn listen(send: async_channel::Sender<()>) -> Result<UISettings> {
    let settings = UISettings::new()?;
    // Windows calls these on a thread of its own. A full channel means that
    // everything is about to be read again anyway.
    macro_rules! on {
        ($($event:ident)*) => {$(
            let sender = send.clone();
            settings.$event(&TypedEventHandler::new(move |_, _| {
                let _ = sender.try_send(());
                Ok(())
            }))?;
        )*};
    }
    on!(ColorValuesChanged TextScaleFactorChanged AnimationsEnabledChanged AdvancedEffectsEnabledChanged);
    Ok(settings)
}
