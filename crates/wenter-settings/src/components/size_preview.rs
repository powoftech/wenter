use std::rc::Rc;

use gpui_kit::base::TestSupportExt;
use gpui_kit::component::ActiveTheme;
use gpui_kit::{prelude::*, *};
use wenter_core::{config::Preset, geometry::Rect};
use wenter_windows::Monitor;

/// The most room the picture takes.
const LIMIT: Size<f32> = Size {
    width: 360.,
    height: 160.,
};
/// Room for the number of a size.
const NUMBER_WIDTH: f32 = 14.;

type OnSelect = Rc<dyn Fn(usize, &mut Window, &mut App)>;

/// A small picture of the screen with every size in its place. It is only for
/// the eyes and the mouse, so screen readers get the fields next to it instead.
#[derive(IntoElement)]
pub struct SizePreview {
    monitor: Monitor,
    presets: Vec<Preset>,
    /// The one being edited.
    active: Option<usize>,
    on_select: OnSelect,
}

impl SizePreview {
    pub fn new(
        monitor: Monitor,
        presets: Vec<Preset>,
        active: Option<usize>,
        on_select: impl Fn(usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            monitor,
            presets,
            active,
            on_select: Rc::new(on_select),
        }
    }

    fn scale(&self) -> f32 {
        let full = self.monitor.full.extent();
        (LIMIT.width / full.width.max(1) as f32).min(LIMIT.height / full.height.max(1) as f32)
    }

    /// Where a size is on the screen, and its number. Large ones come first,
    /// so that they don't cover the others.
    fn places(&self) -> Vec<(usize, Rect)> {
        let work = self.monitor.work;
        let mut places: Vec<_> = self
            .presets
            .iter()
            .map(|preset| work.center(preset.extent(work.extent())))
            .enumerate()
            .collect();
        places.sort_by_key(|(_, place)| {
            let extent = place.extent();
            std::cmp::Reverse(i64::from(extent.width) * i64::from(extent.height))
        });
        places
    }
}

impl RenderOnce for SizePreview {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let scale = self.scale();
        let full = self.monitor.full;
        let theme = cx.theme();
        let boxed = |place: Rect| {
            let extent = place.extent();
            div()
                .absolute()
                .left(px((place.left - full.left) as f32 * scale))
                .top(px((place.top - full.top) as f32 * scale))
                .w(px(extent.width as f32 * scale))
                .h(px(extent.height as f32 * scale))
        };
        let sizes = self.places().into_iter().map(|(index, place)| {
            let is_active = self.active == Some(index);
            let color = if is_active {
                theme.primary
            } else {
                theme.muted_foreground
            };
            // Side by side, so that numbers of similar sizes stay apart.
            let room = place.extent().width as f32 * scale - NUMBER_WIDTH;
            let shift = (index as f32 * NUMBER_WIDTH).min(room).max(0.);
            let (on_select, hover) = (self.on_select.clone(), color.opacity(0.18));
            boxed(place)
                .id(("size", index))
                .test_support()
                // Only the one on top is clicked.
                .occlude()
                .on_click(move |_, window, cx| on_select(index, window, cx))
                .when(!is_active, |this| this.hover(move |style| style.bg(hover)))
                .rounded(px(3.))
                .border_1()
                .border_color(color)
                .bg(color.opacity(if is_active { 0.25 } else { 0.08 }))
                .child(
                    div()
                        .absolute()
                        .left(px(shift + 4.))
                        .top(px(1.))
                        .text_size(px(11.))
                        .line_height(px(14.))
                        .text_color(if is_active {
                            theme.foreground
                        } else {
                            theme.muted_foreground
                        })
                        .child((index + 1).to_string()),
                )
        });
        let extent = full.extent();
        div()
            .relative()
            .flex_none()
            .w(px(extent.width as f32 * scale))
            .h(px(extent.height as f32 * scale))
            .rounded(theme.radius)
            .overflow_hidden()
            .border_1()
            .border_color(theme.border)
            // The part that the taskbar takes stays visible around the rest.
            .bg(theme.muted_foreground.opacity(0.25))
            .child(boxed(self.monitor.work).bg(theme.popover))
            .children(sizes)
    }
}

#[cfg(test)]
mod tests {
    use wenter_core::{config::Preset, geometry::Rect};
    use wenter_windows::Monitor;

    use super::SizePreview;

    fn preview(width: i32, height: i32, presets: Vec<Preset>) -> SizePreview {
        let full = Rect {
            left: 0,
            top: 0,
            right: width,
            bottom: height,
        };
        SizePreview::new(Monitor { full, work: full }, presets, None, |_, _, _| {})
    }

    #[test]
    fn every_screen_fits_in_the_picture() {
        for (width, height) in [(1920, 1080), (5120, 1440), (1080, 1920)] {
            let scale = preview(width, height, Vec::new()).scale();
            let (width, height) = (width as f32 * scale, height as f32 * scale);
            assert!(width <= 360.1 && height <= 160.1, "{width} × {height}");
        }
    }

    #[test]
    fn small_sizes_are_drawn_last() {
        let presets = vec![
            Preset::percent(60, 60),
            Preset::pixels(8000, 8000),
            Preset::percent(75, 75),
        ];
        let places = preview(1920, 1080, presets).places();
        let order: Vec<_> = places.iter().map(|(index, _)| *index).collect();
        assert_eq!(order, [1, 2, 0]);
        assert_eq!(places[0].1.extent().width, 1920, "cut to fit");
    }
}
