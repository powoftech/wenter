use gpui_kit::assets::IconName;
use gpui_kit::component::{
    ActiveTheme, Disableable, Icon, Sizable,
    button::{Button, ButtonVariants},
    h_flex,
    input::InputState,
    label::Label,
    v_flex,
};
use gpui_kit::{prelude::*, *};
use wenter_core::config::{MAX_PRESETS, Preset, Unit};

use super::number_field::NumberField;
use crate::store::Store;

const STEP: u32 = 5;

/// Edits the sizes that repeated triggers step through.
pub struct PresetList {
    rows: Vec<Row>,
    add: FocusHandle,
    next_id: usize,
}

struct Row {
    /// Stays the same when other rows are removed.
    id: usize,
    preset: Preset,
    width: Entity<InputState>,
    height: Entity<InputState>,
    remove: FocusHandle,
    _subscriptions: [Subscription; 2],
}

impl PresetList {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let mut list = Self {
            rows: Vec::new(),
            add: cx.focus_handle(),
            next_id: 0,
        };
        for preset in Store::config(cx).size.presets.clone() {
            list.push(preset, window, cx);
        }
        list
    }

    fn push(&mut self, preset: Preset, window: &mut Window, cx: &mut Context<Self>) {
        let id = self.next_id;
        self.next_id += 1;
        let (width, on_width) = Self::percent_input(id, preset.width, |p| &mut p.width, window, cx);
        let (height, on_height) =
            Self::percent_input(id, preset.height, |p| &mut p.height, window, cx);
        self.rows.push(Row {
            id,
            preset,
            width,
            height,
            remove: cx.focus_handle(),
            _subscriptions: [on_width, on_height],
        });
    }

    fn percent_input(
        id: usize,
        value: u16,
        side: fn(&mut Preset) -> &mut u16,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> (Entity<InputState>, Subscription) {
        let list = cx.weak_entity();
        let on_change = move |percent: u32, cx: &mut App| {
            let _ = list.update(cx, |this, cx| {
                if let Some(row) = this.rows.iter_mut().find(|row| row.id == id) {
                    *side(&mut row.preset) = percent as u16;
                    this.save(cx);
                }
            });
        };
        let range =
            u32::from(*Unit::Percent.range().start())..=u32::from(*Unit::Percent.range().end());
        NumberField::state(value.into(), range, STEP, on_change, window, cx)
    }

    fn add(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.rows.len() < MAX_PRESETS {
            self.push(Preset::percent(50, 50), window, cx);
            self.save(cx);
        }
    }

    fn remove(&mut self, id: usize, window: &mut Window, cx: &mut Context<Self>) {
        if self.rows.len() > 1
            && let Some(index) = self.rows.iter().position(|row| row.id == id)
        {
            self.rows.remove(index);
            self.save(cx);
            // The focused button is gone. The last one left is disabled.
            let next = match self.rows.get(index) {
                Some(row) if self.rows.len() > 1 => &row.remove,
                _ => &self.add,
            };
            window.focus(next, cx);
        }
    }

    fn save(&self, cx: &mut Context<Self>) {
        let presets = self.rows.iter().map(|row| row.preset).collect();
        Store::edit(cx, |config| config.size.presets = presets);
        cx.notify();
    }
}

impl Render for PresetList {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let disabled = !Store::config(cx).size.resize;
        let only_one = self.rows.len() == 1;
        let secondary = cx.theme().muted_foreground;
        let text = &Store::text(cx).size;
        let field = |label: &'static str, name: String, state: &Entity<InputState>| {
            h_flex()
                .gap_2()
                .child(div().text_color(secondary).child(label))
                .child(NumberField::new(state, name).suffix("%").disabled(disabled))
        };
        v_flex()
            .gap_2()
            .text_sm()
            .child(
                v_flex()
                    .gap_1()
                    .pb_2()
                    .child(Label::new(text.presets))
                    .child(Label::new(text.presets_detail).text_color(secondary)),
            )
            .children(self.rows.iter().enumerate().map(|(index, row)| {
                let (position, id) = (index + 1, row.id);
                h_flex()
                    .id(("preset", id))
                    .flex_wrap()
                    .gap_x_4()
                    .gap_y_2()
                    .child(div().flex_1().child((text.preset)(position)))
                    .child(field(text.width, (text.preset_width)(position), &row.width))
                    .child(field(
                        text.height,
                        (text.preset_height)(position),
                        &row.height,
                    ))
                    .child(
                        Button::new(("remove", id))
                            .track_focus(&row.remove)
                            .icon(Icon::new(IconName::Trash))
                            .ghost()
                            .small()
                            .tooltip((text.remove)(position))
                            .disabled(disabled || only_one)
                            .on_click(
                                cx.listener(move |this, _, window, cx| this.remove(id, window, cx)),
                            ),
                    )
            }))
            .child(
                h_flex().child(
                    Button::new("add-preset")
                        .track_focus(&self.add)
                        .icon(Icon::new(IconName::Plus))
                        .label(text.add)
                        .small()
                        .disabled(disabled || self.rows.len() >= MAX_PRESETS)
                        .on_click(cx.listener(|this, _, window, cx| this.add(window, cx))),
                ),
            )
    }
}
