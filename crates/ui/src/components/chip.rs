use std::rc::Rc;

use gpui::{
    App, ElementId, IntoElement, RenderOnce, SharedString, Styled, Window, div, prelude::*, px,
    relative,
};

use crate::{
    components::ClickHandler,
    icon::{Icon, IconName},
    theme::{ActiveTheme, Color, Size, Variant},
    util::h_flex,
};

#[derive(IntoElement)]
pub struct Chip {
    id: ElementId,
    label: SharedString,
    variant: Variant,
    color: Color,
    size: Size,
    dot: bool,
    start_icon: Option<Icon>,
    on_close: Option<ClickHandler>,
}

impl Chip {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            variant: Variant::Faded,
            color: Color::Default,
            size: Size::Md,
            dot: false,
            start_icon: None,
            on_close: None,
        }
    }

    pub fn variant(mut self, variant: Variant) -> Self {
        self.variant = variant;
        self
    }

    pub fn color(mut self, color: Color) -> Self {
        self.color = color;
        self
    }

    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    /// A colored dot before the label, for status chips.
    pub fn dot(mut self, dot: bool) -> Self {
        self.dot = dot;
        self
    }

    pub fn start_icon(mut self, icon: impl Into<Icon>) -> Self {
        self.start_icon = Some(icon.into());
        self
    }

    pub fn on_close(
        mut self,
        handler: impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_close = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for Chip {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let fill = theme.fill(self.variant, self.color);
        let dot_color = theme.color(self.color);
        let hover = theme.hover();
        let (height, text, pad) = match self.size {
            Size::Sm => (px(20.), px(11.), px(6.)),
            Size::Md => (px(24.), px(12.), px(8.)),
            Size::Lg => (px(28.), px(13.), px(10.)),
        };
        let icon_size = text + px(2.);
        h_flex()
            .id(self.id.clone())
            .flex_none()
            .h(height)
            .px(pad)
            .gap(px(4.))
            .rounded_full()
            .bg(fill.bg)
            .text_color(fill.fg)
            .text_size(text)
            .line_height(relative(1.))
            .font_weight(gpui::FontWeight::MEDIUM)
            .when_some(fill.border, |this, border| {
                this.border_1().border_color(border)
            })
            .when(self.dot, |this| {
                this.child(div().size(px(6.)).rounded_full().bg(dot_color))
            })
            .children(self.start_icon.map(|icon| icon.size_if_unset(icon_size)))
            .child(self.label.clone())
            .when_some(self.on_close, |this, on_close| {
                this.mr(px(-4.)).child(
                    div()
                        .id("close")
                        .rounded_full()
                        .p(px(2.))
                        .cursor_pointer()
                        .hover(|style| style.bg(hover))
                        // Keeps the press from reaching a select trigger the chip sits in.
                        .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| cx.stop_propagation())
                        .role(gpui::accesskit::Role::Button)
                        .aria_label(SharedString::from(format!("Remove {}", self.label)))
                        .on_click(move |event, window, cx| on_close(event, window, cx))
                        .child(Icon::new(IconName::Close).size(icon_size - px(2.))),
                )
            })
    }
}
