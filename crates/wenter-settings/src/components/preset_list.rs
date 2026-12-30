use gpui_kit::component::{
    Disableable, Icon as Drawing,
    button::{Button, ButtonVariants},
    h_flex,
    input::InputState,
    menu::{DropdownMenu, PopupMenuItem},
    v_flex,
};
use gpui_kit::{prelude::*, *};
use wenter_core::config::{AppName, Config, MAX_PRESETS, Preset, Unit};
use wenter_windows::Monitor;

use super::{
    choice::Choice, icons::Icon, number_field::NumberField, popup_button::popup_button,
    press::Press, size_preview::SizePreview,
};
use crate::{
    store::Store,
    theme::{TypeScale, scaled},
};

/// Which sizes to edit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SizesOf {
    /// Those for every app without its own.
    AllApps,
    App(AppName),
}

impl SizesOf {
    fn get(&self, config: &Config) -> Vec<Preset> {
        match self {
            Self::AllApps => config.size.presets.clone(),
            Self::App(name) => config
                .app(name)
                .map(|rule| rule.presets.clone())
                .unwrap_or_default(),
        }
    }

    fn set(&self, config: &mut Config, presets: Vec<Preset>) {
        match self {
            Self::AllApps => config.size.presets = presets,
            Self::App(name) => {
                if let Some(rule) = config.app_mut(name) {
                    rule.presets = presets;
                }
            }
        }
    }
}

/// Edits the sizes that repeated triggers step through.
pub struct PresetList {
    sizes: SizesOf,
    rows: Vec<Row>,
    add: FocusHandle,
    next_id: usize,
}

struct Row {
    /// Stays the same when other rows are removed.
    id: usize,
    preset: Preset,
    fields: Fields,
    /// The focus of its menu button.
    menu: FocusHandle,
}

/// What the numbers are typed into. Made again for another unit.
struct Fields {
    width: Entity<InputState>,
    height: Entity<InputState>,
    _subscriptions: [Subscription; 2],
}

impl Fields {
    fn new(id: usize, preset: Preset, window: &mut Window, cx: &mut Context<PresetList>) -> Self {
        let Preset {
            width,
            height,
            unit,
        } = preset;
        let (width, on_width) = Self::side(id, width, unit, |p| &mut p.width, window, cx);
        let (height, on_height) = Self::side(id, height, unit, |p| &mut p.height, window, cx);
        Self {
            width,
            height,
            _subscriptions: [on_width, on_height],
        }
    }

    fn side(
        id: usize,
        value: u16,
        unit: Unit,
        side: fn(&mut Preset) -> &mut u16,
        window: &mut Window,
        cx: &mut Context<PresetList>,
    ) -> (Entity<InputState>, Subscription) {
        let list = cx.weak_entity();
        let on_change = move |number: u32, cx: &mut App| {
            let _ = list.update(cx, |this, cx| {
                if let Some(row) = this.row(id) {
                    *side(&mut row.preset) = number as u16;
                    this.save(cx);
                }
            });
        };
        let step = match unit {
            Unit::Percent => 5,
            Unit::Pixels => 10,
        };
        let (least, most) = unit.range().into_inner();
        let range = least.into()..=most.into();
        NumberField::state(value.into(), range, step, on_change, window, cx)
    }

    fn are_focused(&self, window: &Window, cx: &App) -> bool {
        [&self.width, &self.height]
            .iter()
            .any(|field| field.focus_handle(cx).is_focused(window))
    }
}

impl PresetList {
    pub fn new(sizes: SizesOf, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let presets = sizes.get(Store::config(cx));
        let mut list = Self {
            sizes,
            rows: Vec::new(),
            add: cx.focus_handle(),
            next_id: 0,
        };
        for preset in presets {
            list.push(preset, window, cx);
        }
        list
    }

    fn row(&mut self, id: usize) -> Option<&mut Row> {
        self.rows.iter_mut().find(|row| row.id == id)
    }

    fn push(&mut self, preset: Preset, window: &mut Window, cx: &mut Context<Self>) {
        let id = self.next_id;
        self.next_id += 1;
        self.rows.push(Row {
            id,
            preset,
            fields: Fields::new(id, preset, window, cx),
            menu: cx.focus_handle(),
        });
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
            // The focused button is gone.
            let next = self.rows.get(index).map_or(&self.add, |row| &row.menu);
            window.focus(next, cx);
        }
    }

    /// Changes places with the size before or after this one.
    fn swap(&mut self, id: usize, step: Step, cx: &mut Context<Self>) {
        if let Some(index) = self.rows.iter().position(|row| row.id == id)
            && let Some(other) = step.from(index, self.rows.len())
        {
            self.rows.swap(index, other);
            self.save(cx);
        }
    }

    /// Starts typing a size that was clicked in the picture.
    fn select(&self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(row) = self.rows.get(index) {
            window.focus(&row.fields.width.focus_handle(cx), cx);
            cx.notify();
        }
    }

    /// Keeps the size about the same.
    fn set_unit(&mut self, id: usize, unit: Unit, window: &mut Window, cx: &mut Context<Self>) {
        let (Some(row), Some(monitor)) = (self.row(id), Monitor::primary()) else {
            return;
        };
        let preset = row.preset.converted(unit, monitor.work.extent());
        if preset != row.preset {
            row.preset = preset;
            row.fields = Fields::new(id, preset, window, cx);
            self.save(cx);
        }
    }

    fn presets(&self) -> Vec<Preset> {
        self.rows.iter().map(|row| row.preset).collect()
    }

    fn save(&self, cx: &mut Context<Self>) {
        let presets = self.presets();
        Store::edit(cx, |config| self.sizes.set(config, presets));
        cx.notify();
    }

    fn preview(&self, window: &Window, cx: &Context<Self>) -> Option<SizePreview> {
        let active = self
            .rows
            .iter()
            .position(|row| row.fields.are_focused(window, cx));
        let this = cx.weak_entity();
        Some(SizePreview::new(
            Monitor::primary()?,
            self.presets(),
            active,
            move |index, window, cx| {
                let _ = this.update(cx, |this, cx| this.select(index, window, cx));
            },
        ))
    }

    fn menu_button(
        &self,
        index: usize,
        row: &Row,
        disabled: bool,
        cx: &Context<Self>,
    ) -> impl IntoElement + use<> {
        let text = &Store::text(cx).size;
        let (this, id, count) = (cx.weak_entity(), row.id, self.rows.len());
        let button: Button = popup_button("options", &row.menu)
            .icon(Drawing::new(Icon::More))
            .ghost()
            .accessibility_label((text.options)(index + 1))
            .disabled(disabled);
        button.dropdown_menu_with_anchor(Anchor::TopRight, move |menu, _, _| {
            let step = |step: Step, label, icon| {
                let this = this.clone();
                PopupMenuItem::new(label)
                    .icon(Drawing::new(icon))
                    .disabled(step.from(index, count).is_none())
                    .on_click(move |_, _, cx| {
                        let _ = this.update(cx, |this, cx| this.swap(id, step, cx));
                    })
            };
            let this = this.clone();
            menu.item(step(Step::Up, text.move_up, Icon::ArrowUp))
                .item(step(Step::Down, text.move_down, Icon::ArrowDown))
                .separator()
                .item(
                    PopupMenuItem::new(text.remove)
                        .icon(Drawing::new(Icon::Delete))
                        .disabled(count == 1)
                        .on_click(move |_, window, cx| {
                            let _ = this.update(cx, |this, cx| this.remove(id, window, cx));
                        }),
                )
        })
    }

    fn render_row(
        &self,
        index: usize,
        row: &Row,
        disabled: bool,
        cx: &Context<Self>,
    ) -> impl IntoElement + use<> {
        let text = &Store::text(cx).size;
        let (position, id) = (index + 1, row.id);
        let field = |name: String, state| NumberField::new(state, name).disabled(disabled);
        let this = cx.weak_entity();
        let unit = Choice::new(
            (text.preset_unit)(position),
            Unit::ALL.map(|unit| (unit, unit.symbol())).to_vec(),
            row.preset.unit,
            move |unit, window, cx| {
                let _ = this.update(cx, |this, cx| this.set_unit(id, unit, window, cx));
            },
        )
        .disabled(disabled)
        .min_width(64.);
        h_flex()
            .id(("preset", id))
            .flex_wrap()
            .gap_x_4()
            .gap_y_2()
            .child(div().flex_1().child((text.preset)(position)))
            .child(
                h_flex()
                    .gap_2()
                    .child(field((text.preset_width)(position), &row.fields.width))
                    .child("×")
                    .child(field((text.preset_height)(position), &row.fields.height))
                    .child(unit)
                    .child(self.menu_button(index, row, disabled, cx)),
            )
    }
}

/// Where a size moves in the list.
#[derive(Clone, Copy)]
enum Step {
    Up,
    Down,
}

impl Step {
    /// The new place, unless the list ends there.
    fn from(self, index: usize, count: usize) -> Option<usize> {
        match self {
            Self::Up => index.checked_sub(1),
            Self::Down => Some(index + 1).filter(|next| *next < count),
        }
    }
}

impl Render for PresetList {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let for_all = self.sizes == SizesOf::AllApps;
        let disabled = for_all && !Store::config(cx).size.resize;
        let text = &Store::text(cx).size;
        let preview = for_all.then(|| self.preview(window, cx)).flatten();
        let rows = self.rows.iter().enumerate();
        let rows: Vec<_> = rows
            .map(|(index, row)| self.render_row(index, row, disabled, cx))
            .collect();
        v_flex()
            .w_full()
            .px_4()
            .py_4()
            .gap_2()
            .type_body()
            .children(preview.map(|preview| {
                h_flex()
                    .justify_center()
                    .pb_2()
                    .when(disabled, |this| this.opacity(0.5))
                    .child(preview)
            }))
            .children(rows)
            .child(
                h_flex().pt_1().child(
                    Button::new("add-preset")
                        .track_focus(&self.add)
                        .icon(Drawing::new(Icon::Plus).size(scaled(16.)))
                        .label(text.add)
                        .disabled(disabled || self.rows.len() >= MAX_PRESETS)
                        .on_press(cx.listener(|this, _, window, cx| this.add(window, cx))),
                ),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::Step;

    #[test]
    fn sizes_stay_in_the_list() {
        assert_eq!(Step::Up.from(0, 3), None);
        assert_eq!(Step::Up.from(2, 3), Some(1));
        assert_eq!(Step::Down.from(1, 3), Some(2));
        assert_eq!(Step::Down.from(2, 3), None);
    }
}
