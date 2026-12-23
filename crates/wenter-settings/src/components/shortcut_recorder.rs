use gpui_kit::component::{
    ActiveTheme, Disableable, Selectable, button::Button, live_region::LiveRegion, v_flex,
};
use gpui_kit::{prelude::*, *};
use wenter_core::{
    config::Action,
    shortcut::{Modifiers, Shortcut, ShortcutError},
    text::TriggersText,
};

use crate::store::Store;

/// Shows the shortcut of an action. Click it, then press the new one. Escape cancels, and
/// Tab moves on as usual.
pub struct ShortcutRecorder {
    action: Action,
    /// The button's focus, so recording never leaves the user somewhere else.
    focus: FocusHandle,
    recording: bool,
    error: Option<Refusal>,
    _on_blur: Subscription,
}

/// Why keys can't be used.
enum Refusal {
    Unusable(ShortcutError),
    /// Another action has them.
    Shared(Action),
}

impl Refusal {
    fn text(&self, text: &TriggersText) -> String {
        match self {
            Self::Unusable(error) => (text.shortcut_error)(error),
            Self::Shared(other) => (text.shortcut_shared)(*other),
        }
    }
}

impl ShortcutRecorder {
    pub fn new(action: Action, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus = cx.focus_handle();
        Self {
            action,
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
            Ok(shortcut) => self.choose(shortcut, cx),
            Err(error) => self.refuse(Refusal::Unusable(error), cx),
        }
    }

    fn choose(&mut self, shortcut: Shortcut, cx: &mut Context<Self>) {
        let mut wanted = Store::config(cx).clone();
        wanted.trigger_mut(self.action).keys = shortcut;
        if let Some(other) = wanted.shares_keys_with(self.action) {
            return self.refuse(Refusal::Shared(other), cx);
        }
        Store::edit(cx, |config| {
            config.trigger_mut(self.action).keys = shortcut;
        });
        self.stop(cx);
    }

    fn refuse(&mut self, refusal: Refusal, cx: &mut Context<Self>) {
        self.error = Some(refusal);
        cx.notify();
    }

    /// The file, or turning another action on, can still make two share keys.
    fn problem(&self, cx: &App) -> Option<String> {
        let (config, text) = (Store::config(cx), &Store::text(cx).triggers);
        let shared = || {
            let enabled = config.trigger(self.action).enabled && !self.recording;
            let other = config.shares_keys_with(self.action).filter(|_| enabled);
            other.map(|other| Refusal::Shared(other).text(text))
        };
        let refused = self.error.as_ref().map(|error| error.text(text));
        refused.or_else(shared)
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
        let problem = self.problem(cx);
        let shortcut = Store::config(cx).trigger(self.action);
        let (label, name) = if self.recording {
            (text.recording.to_owned(), text.recording.to_owned())
        } else {
            let keys = shortcut.keys;
            (keys.to_string(), (text.shortcut_button)(self.action, keys))
        };
        v_flex()
            .items_end()
            .gap_1()
            .capture_key_down(
                cx.listener(|this, event, window, cx| this.on_key_down(event, window, cx)),
            )
            .child(
                Button::new(("record-shortcut", self.action as usize))
                    .track_focus(&self.focus)
                    .label(label)
                    .accessibility_label(name)
                    .selected(self.recording)
                    .disabled(!shortcut.enabled)
                    .on_click(cx.listener(|this, _, window, cx| this.start(window, cx))),
            )
            .when_some(problem, |this, problem| {
                this.child(
                    LiveRegion::new("shortcut-error", problem)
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
