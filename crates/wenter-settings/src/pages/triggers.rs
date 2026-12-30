use gpui_kit::component::{h_flex, input::InputState};
use gpui_kit::{prelude::*, *};
use wenter_core::{
    config::{Action, PRESSES, TIMEOUT_MS, TapKey},
    text::TriggersText,
};

use super::{choice, toggle};
use crate::{
    components::{
        card::Card,
        expander::{Expander, flip},
        icons::Icon,
        number_field::NumberField,
        page::{Page, Section},
        setting_row::SettingRow,
        shortcut_recorder::ShortcutRecorder,
    },
    store::{Replaced, Store},
};

const TIME_LIMIT_STEP: u32 = 50;

/// What centers a window.
pub struct TriggersPage {
    controls: Controls,
    taps_open: bool,
    _subscriptions: [Subscription; 2],
}

/// Those that keep what was typed into them. Made again when the settings are
/// replaced.
struct Controls {
    recorders: [Entity<ShortcutRecorder>; Action::ALL.len()],
    taps: Entity<InputState>,
    time_limit: Entity<InputState>,
    _subscriptions: Vec<Subscription>,
}

impl Controls {
    fn new(window: &mut Window, cx: &mut Context<TriggersPage>) -> Self {
        let tap = Store::config(cx).tap.clone();
        let (taps, on_taps) = NumberField::state(
            tap.presses.into(),
            u32::from(*PRESSES.start())..=u32::from(*PRESSES.end()),
            1,
            |presses, cx| Store::edit(cx, |config| config.tap.presses = presses as u8),
            window,
            cx,
        );
        let (time_limit, on_time_limit) = NumberField::state(
            tap.timeout_ms,
            TIMEOUT_MS,
            TIME_LIMIT_STEP,
            |limit, cx| Store::edit(cx, |config| config.tap.timeout_ms = limit),
            window,
            cx,
        );
        let recorders =
            Action::ALL.map(|action| cx.new(|cx| ShortcutRecorder::new(action, window, cx)));
        // This page shows what is wrong with their keys.
        let mut subscriptions = vec![on_taps, on_time_limit];
        subscriptions.extend(
            recorders
                .iter()
                .map(|recorder| cx.observe(recorder, |_, _, cx| cx.notify())),
        );
        Self {
            recorders,
            taps,
            time_limit,
            _subscriptions: subscriptions,
        }
    }
}

impl TriggersPage {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let store = Store::global(cx);
        Self {
            controls: Controls::new(window, cx),
            taps_open: true,
            _subscriptions: [
                cx.observe(&store, |_, _, cx| cx.notify()),
                cx.subscribe_in(&store, window, |this, _, _: &Replaced, window, cx| {
                    this.controls = Controls::new(window, cx);
                    cx.notify();
                }),
            ],
        }
    }

    fn key_taps(&self, text: &'static TriggersText, cx: &Context<Self>) -> impl IntoElement {
        let disabled = !Store::config(cx).tap.enabled;
        let on = toggle(
            text.key_taps,
            |config| config.tap.enabled,
            |config, on| config.tap.enabled = on,
            cx,
        );
        let key = choice(
            text.key,
            TapKey::ALL.map(|key| (key, (text.key_name)(key))).to_vec(),
            |config| config.tap.key,
            |config, key| config.tap.key = key,
            cx,
        );
        let number = |state, name| NumberField::new(state, name).disabled(disabled);
        let header = SettingRow::new("header", text.key_taps)
            .icon(Icon::Tap)
            .detail(text.key_taps_detail)
            .control(on);
        let flip = flip(|this: &mut Self| &mut this.taps_open, cx);
        Expander::new("key-taps", header, self.taps_open, flip)
            .child(SettingRow::new("key", text.key).control(key.disabled(disabled)))
            .child(
                SettingRow::new("taps", text.taps).control(number(&self.controls.taps, text.taps)),
            )
            .child(
                SettingRow::new("time-limit", text.time_limit)
                    .detail(text.time_limit_detail)
                    .control(number(&self.controls.time_limit, text.time_limit)),
            )
    }

    fn shortcut(&self, action: Action, text: &'static TriggersText, cx: &App) -> Card {
        let recorder = &self.controls.recorders[action as usize];
        let title = (text.action)(action);
        let on = toggle(
            title,
            move |config| config.trigger(action).enabled,
            move |config, on| config.trigger_mut(action).enabled = on,
            cx,
        );
        let icon = match action {
            Action::Center => Icon::Center,
            Action::Undo => Icon::Undo,
            Action::NextMonitor => Icon::NextMonitor,
        };
        Card(
            SettingRow::new(("shortcut", action as usize), title)
                .icon(icon)
                .detail((text.action_detail)(action))
                .error(recorder.read(cx).problem(cx))
                .control(h_flex().gap_4().child(recorder.clone()).child(on)),
        )
    }
}

impl Render for TriggersPage {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let text = &Store::text(cx).triggers;
        Page::new(text.title)
            .child(Section::new().child(self.key_taps(text, cx)))
            .child(
                Section::titled(text.shortcuts, Some(text.shortcuts_detail))
                    .children(Action::ALL.map(|action| self.shortcut(action, text, cx))),
            )
    }
}
