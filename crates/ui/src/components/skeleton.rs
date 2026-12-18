use std::time::Duration;

use gpui::{
    Animation, AnimationExt, App, IntoElement, Pixels, RenderOnce, Styled, Window, div, prelude::*,
    pulsating_between,
};

use crate::theme::{ActiveTheme, radius};

#[derive(IntoElement)]
pub struct Skeleton {
    width: Option<Pixels>,
    height: Option<Pixels>,
    rounded: Pixels,
}

impl Skeleton {
    pub fn new() -> Self {
        Self {
            width: None,
            height: None,
            rounded: radius::MD,
        }
    }

    pub fn width(mut self, width: Pixels) -> Self {
        self.width = Some(width);
        self
    }

    pub fn height(mut self, height: Pixels) -> Self {
        self.height = Some(height);
        self
    }

    pub fn circle(mut self, diameter: Pixels) -> Self {
        self.width = Some(diameter);
        self.height = Some(diameter);
        self.rounded = radius::FULL;
        self
    }
}

impl Default for Skeleton {
    fn default() -> Self {
        Self::new()
    }
}

impl RenderOnce for Skeleton {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let color = cx.theme().colors.content3;
        div()
            .map(|this| match self.width {
                Some(width) => this.w(width).flex_none(),
                None => this.w_full(),
            })
            .h(self.height.unwrap_or(gpui::px(12.)))
            .rounded(self.rounded)
            .bg(color)
            .with_animation(
                "skeleton-pulse",
                // A shared clock keeps every skeleton on screen pulsing together, at a low frame rate.
                Animation::new(Duration::from_millis(1600))
                    .repeat_synced()
                    .with_max_fps(30.)
                    .with_easing(pulsating_between(0.5, 1.)),
                |this, t| this.opacity(t),
            )
    }
}
