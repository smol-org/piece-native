use gpui::{
    App, IntoElement, Pixels, RenderOnce, SharedString, Styled, Window, div, prelude::*, px,
};

use crate::{
    theme::{ActiveTheme, TEXT_SM},
    util::h_flex,
};

#[derive(IntoElement)]
pub struct Divider {
    vertical: bool,
    length: Option<Pixels>,
    label: Option<SharedString>,
}

impl Divider {
    pub fn horizontal() -> Self {
        Self {
            vertical: false,
            length: None,
            label: None,
        }
    }

    pub fn vertical() -> Self {
        Self {
            vertical: true,
            length: None,
            label: None,
        }
    }

    pub fn length(mut self, length: Pixels) -> Self {
        self.length = Some(length);
        self
    }

    /// Text in the middle of a horizontal divider, like "or".
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }
}

impl RenderOnce for Divider {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let color = theme.colors.border;
        let line = || {
            let line = div().flex_none().bg(color);
            if self.vertical {
                line.w(px(1.)).map(|this| match self.length {
                    Some(length) => this.h(length),
                    None => this.h_full(),
                })
            } else {
                line.h(px(1.)).map(|this| match self.length {
                    Some(length) => this.w(length),
                    None => this.w_full().flex_1(),
                })
            }
        };
        match self.label.filter(|_| !self.vertical) {
            Some(label) => h_flex()
                .w_full()
                .gap(px(12.))
                .text_size(TEXT_SM)
                .text_color(theme.muted())
                .child(line())
                .child(label)
                .child(line())
                .into_any_element(),
            None => line().into_any_element(),
        }
    }
}
