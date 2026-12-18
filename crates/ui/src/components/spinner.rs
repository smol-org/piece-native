use std::time::Duration;

use gpui::{
    Animation, AnimationExt, App, Hsla, IntoElement, Pixels, RenderOnce, SharedString, Styled,
    Transformation, Window, div, percentage, prelude::*, svg,
};

use crate::theme::Size;

const ARC: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#000" stroke-width="2.5" stroke-linecap="round"><circle cx="12" cy="12" r="9" opacity="0.25"/><path d="M12 3a9 9 0 0 1 9 9"/></svg>"##;

#[derive(IntoElement)]
pub struct Spinner {
    size: Size,
    color: Option<Hsla>,
    pixels: Option<Pixels>,
    label: Option<SharedString>,
}

impl Spinner {
    pub fn new() -> Self {
        Self {
            size: Size::Md,
            color: None,
            pixels: None,
            label: None,
        }
    }

    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    pub fn pixels(mut self, pixels: Pixels) -> Self {
        self.pixels = Some(pixels);
        self
    }

    pub fn color(mut self, color: impl Into<Hsla>) -> Self {
        self.color = Some(color.into());
        self
    }

    /// What's loading, for screen readers, like "Loading messages".
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }
}

impl Default for Spinner {
    fn default() -> Self {
        Self::new()
    }
}

impl RenderOnce for Spinner {
    fn render(self, window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let color = self.color.unwrap_or_else(|| window.text_style().color);
        let size = self.pixels.unwrap_or(self.size.icon_size());
        // The role sits on a wrapper: an svg with an id loses its own builder methods.
        div()
            .id("spinner")
            .role(gpui::accesskit::Role::ProgressIndicator)
            .when_some(self.label, |this, label| this.aria_label(label))
            .size(size)
            .flex_none()
            .child(
                svg().data(ARC).size(size).text_color(color).with_animation(
                    "spinner",
                    // Every spinner shares one clock, and the frame rate is capped since it loops.
                    Animation::new(Duration::from_millis(800))
                        .repeat_synced()
                        .with_max_fps(60.),
                    |svg, delta| svg.with_transformation(Transformation::rotate(percentage(delta))),
                ),
            )
    }
}
