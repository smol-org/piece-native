use gpui::{
    AnyElement, App, IntoElement, RenderOnce, SharedString, Styled, Window, div, prelude::*, px,
};

use crate::theme::{ActiveTheme, Color, TEXT_XS};

/// A small count or dot pinned to the top-right corner of its child.
#[derive(IntoElement)]
pub struct Badge {
    child: AnyElement,
    content: Option<SharedString>,
    color: Color,
    visible: bool,
}

impl Badge {
    pub fn new(child: impl IntoElement) -> Self {
        Self {
            child: child.into_any_element(),
            content: None,
            color: Color::Danger,
            visible: true,
        }
    }

    /// Text in the badge. Without it the badge is a plain dot.
    pub fn content(mut self, content: impl Into<SharedString>) -> Self {
        self.content = Some(content.into());
        self
    }

    pub fn color(mut self, color: Color) -> Self {
        self.color = color;
        self
    }

    pub fn visible(mut self, visible: bool) -> Self {
        self.visible = visible;
        self
    }
}

impl RenderOnce for Badge {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let bg = theme.color(self.color);
        let fg = theme.on_color(self.color);
        let ring = theme.colors.background;
        // The ring is a fill behind the badge, not a border: gpui leaves a thick border's
        // inner edge jagged at this size.
        let ring_around = |badge: gpui::Div| {
            div()
                .absolute()
                .p(px(2.))
                .rounded_full()
                .bg(ring)
                .child(badge.rounded_full().bg(bg))
        };
        div()
            .relative()
            .flex_none()
            .child(self.child)
            .when(self.visible, |this| {
                this.child(match self.content {
                    Some(content) => ring_around(
                        div()
                            .min_w(px(12.))
                            .h(px(12.))
                            .px(px(4.))
                            .text_color(fg)
                            .text_size(TEXT_XS)
                            .line_height(px(12.))
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(content),
                    )
                    .top(px(-6.))
                    .right(px(-6.)),
                    None => ring_around(div().size(px(6.))).top(px(-2.)).right(px(-2.)),
                })
            })
    }
}
