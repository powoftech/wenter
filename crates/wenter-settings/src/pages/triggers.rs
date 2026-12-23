use gpui_kit::component::{h_flex, input::InputState};
use gpui_kit::{prelude::*, *};
use wenter_core::{
    config::{Action, PRESSES, TIMEOUT_MS, TapKey},
    text::TriggersText,
};

use super::{bare_switch, choice, switch};
use crate::{
    components::{
        number_field::NumberField,
        page::{Group, Page},
        setting_row::SettingRow,
        shortcut_recorder::ShortcutRecorder,
    },
    store::Store,
};

const TIME_LIMIT_STEP: u32 = 50;

/// The controls on this page that keep their own state.
pub struct TriggersPage {
    recorders: [Entity<ShortcutRecorder>; Action::ALL.len()],
    taps: Entity<InputState>,
    time_limit: Entity<InputState>,
    _subscriptions: [Subscription; 2],
}

impl TriggersPage {
    pub fn new(window: &mut Window, cx: &mut App) -> Self {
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
        Self {
            recorders: Action::ALL
                .map(|action| cx.new(|cx| ShortcutRecorder::new(action, window, cx))),
            taps,
            time_limit,
            _subscriptions: [on_taps, on_time_limit],
        }
    }

    pub fn render(&self, text: &'static TriggersText, cx: &App) -> Page {
        Page::new(text.title)
            .group(self.key_taps(text, cx))
            .group(self.shortcuts(text, cx))
    }

    fn key_taps(&self, text: &'static TriggersText, cx: &App) -> Group {
        let disabled = !Store::config(cx).tap.enabled;
        Group::new()
            .row(switch(
                text.key_taps,
                Some(text.key_taps_detail),
                false,
                |config| config.tap.enabled,
                |config, on| config.tap.enabled = on,
                cx,
            ))
            .row(choice(
                text.key,
                TapKey::ALL.map(|key| (key, (text.key_name)(key))).to_vec(),
                disabled,
                |config| config.tap.key,
                |config, key| config.tap.key = key,
                cx,
            ))
            .row(SettingRow::new(
                text.taps,
                None,
                NumberField::new(&self.taps, text.taps).disabled(disabled),
            ))
            .row(SettingRow::new(
                text.time_limit,
                Some(text.time_limit_detail),
                NumberField::new(&self.time_limit, text.time_limit).disabled(disabled),
            ))
    }

    fn shortcuts(&self, text: &'static TriggersText, cx: &App) -> Group {
        let intro = SettingRow::new(text.shortcuts, Some(text.shortcuts_detail), Empty).heading();
        Action::ALL
            .into_iter()
            .fold(Group::new().row(intro), |group, action| {
                group.row(self.shortcut(action, text, cx))
            })
    }

    fn shortcut(&self, action: Action, text: &'static TriggersText, cx: &App) -> SettingRow {
        let recorder = &self.recorders[action as usize];
        let title = (text.action)(action);
        let switch = bare_switch(
            title,
            move |config| config.trigger(action).enabled,
            move |config, on| config.trigger_mut(action).enabled = on,
            cx,
        );
        let control = h_flex().gap_4().child(recorder.clone()).child(switch);
        SettingRow::new(title, Some((text.action_detail)(action)), control)
            .error(recorder.read(cx).problem(cx))
    }
}
