use gpui_kit::component::{
    ActiveTheme, Disableable, Selectable, button::Button, live_region::LiveRegion, v_flex,
};
use gpui_kit::{prelude::*, *};
use wenter_core::shortcut::{Modifiers, Shortcut, ShortcutError};

use crate::store::Store;

/// Shows the shortcut. Click it, then press the new one. Escape cancels, and
/// Tab moves on as usual.
pub struct ShortcutRecorder {
    /// The button's focus, so recording never leaves the user somewhere else.
    focus: FocusHandle,
    recording: bool,
    error: Option<ShortcutError>,
    _on_blur: Subscription,
}

impl ShortcutRecorder {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus = cx.focus_handle();
        Self {
            _on_blur: cx.on_blur(&focus, window, |this, _, cx| this.stop(cx)),
            focus,
            recording: false,
            error: None,
        }
    }

    fn start(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.recording = true;
        self.error = None;
        window.focus(&self.focus, cx);
        cx.notify();
    }

    fn stop(&mut self, cx: &mut Context<Self>) {
        self.recording = false;
        self.error = None;
        cx.notify();
    }

    fn on_key_down(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        if !self.recording {
            return;
        }
        // Otherwise Enter and Space would press the button again.
        cx.stop_propagation();
        window.prevent_default();
        let keystroke = &event.keystroke;
        match keystroke.key.as_str() {
            "escape" => return self.stop(cx),
            "tab" if !keystroke.modifiers.control && !keystroke.modifiers.alt => {
                self.stop(cx);
                if keystroke.modifiers.shift {
                    window.focus_prev(cx);
                } else {
                    window.focus_next(cx);
                }
                return;
            }
            _ => {}
        }
        match to_shortcut(keystroke) {
            Ok(shortcut) => {
                Store::edit(cx, |config| config.shortcut.keys = shortcut);
                self.stop(cx);
            }
            Err(error) => {
                self.error = Some(error);
                cx.notify();
            }
        }
    }
}

fn to_shortcut(keystroke: &Keystroke) -> Result<Shortcut, ShortcutError> {
    let held = keystroke.modifiers;
    let modifiers = Modifiers {
        ctrl: held.control,
        alt: held.alt,
        shift: held.shift,
        win: held.platform,
    };
    Shortcut::new(modifiers, keystroke.key.parse()?)
}

impl Render for ShortcutRecorder {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let text = &Store::text(cx).triggers;
        let shortcut = &Store::config(cx).shortcut;
        let (label, name) = if self.recording {
            (text.recording.to_owned(), text.recording.to_owned())
        } else {
            let keys = shortcut.keys;
            (keys.to_string(), (text.shortcut_button)(keys))
        };
        v_flex()
            .items_end()
            .gap_1()
            .capture_key_down(
                cx.listener(|this, event, window, cx| this.on_key_down(event, window, cx)),
            )
            .child(
                Button::new("record-shortcut")
                    .track_focus(&self.focus)
                    .label(label)
                    .accessibility_label(name)
                    .selected(self.recording)
                    .disabled(!shortcut.enabled)
                    .on_click(cx.listener(|this, _, window, cx| this.start(window, cx))),
            )
            .when_some(self.error.as_ref(), |this, error| {
                this.child(
                    LiveRegion::new("shortcut-error", (text.shortcut_error)(error))
                        .assertive()
                        .text_sm()
                        .text_color(cx.theme().danger),
                )
            })
    }
}

#[cfg(test)]
mod tests {
    use gpui_kit::Keystroke;
    use wenter_core::shortcut::{Shortcut, ShortcutError};

    use super::to_shortcut;

    #[test]
    fn converts_keystrokes() {
        let convert = |text: &'static str| to_shortcut(&Keystroke::parse(text).unwrap());
        assert_eq!(convert("ctrl-alt-c").unwrap(), Shortcut::default());
        assert_eq!(
            convert("ctrl-shift-f5").unwrap().to_string(),
            "Ctrl+Shift+F5"
        );
        assert_eq!(convert("shift-c"), Err(ShortcutError::MissingModifier));
        assert!(matches!(
            convert("ctrl-space"),
            Err(ShortcutError::UnsupportedKey(_))
        ));
    }
}
