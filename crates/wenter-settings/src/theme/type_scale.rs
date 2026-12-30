//! Windows' text styles. In rems, so they grow with the text size set in
//! Windows.

use gpui_kit::{prelude::*, *};

const DISPLAY_FONT: &str = "Segoe UI Variable Display";

/// Lengths that have no helper in GPUI. Written in pixels at normal text size.
pub fn scaled(pixels: f32) -> Rems {
    rems(pixels / 16.)
}

pub trait TypeScale: Styled + Sized {
    /// The name of a page.
    fn type_title(self) -> Self {
        self.font_family(DISPLAY_FONT)
            .font_weight(FontWeight::SEMIBOLD)
            .text_size(scaled(28.))
            .line_height(scaled(36.))
    }

    /// Titles of settings, and most other text.
    fn type_body(self) -> Self {
        self.text_size(scaled(14.)).line_height(scaled(20.))
    }

    /// Headings between groups of settings.
    fn type_body_strong(self) -> Self {
        self.type_body().font_weight(FontWeight::SEMIBOLD)
    }

    /// Descriptions.
    fn type_caption(self) -> Self {
        self.text_size(scaled(12.)).line_height(scaled(16.))
    }
}

impl<T: Styled> TypeScale for T {}
