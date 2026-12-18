use gpui::{
    AnyElement, App, IntoElement, ParentElement, RenderOnce, SharedString, Styled, Window, div,
    prelude::*, px,
};
use smallvec::SmallVec;

use crate::{
    theme::{ActiveTheme, TEXT_BASE, TEXT_SM, radius},
    util::{h_flex, v_flex},
};

#[derive(IntoElement)]
pub struct Card {
    title: Option<SharedString>,
    description: Option<SharedString>,
    header_end: Option<AnyElement>,
    footer: Option<AnyElement>,
    children: SmallVec<[AnyElement; 2]>,
    bordered: bool,
    shadow: bool,
}

impl Card {
    pub fn new() -> Self {
        Self {
            title: None,
            description: None,
            header_end: None,
            footer: None,
            children: SmallVec::new(),
            bordered: true,
            shadow: false,
        }
    }

    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Something on the right of the header, like an action button.
    pub fn header_end(mut self, element: impl IntoElement) -> Self {
        self.header_end = Some(element.into_any_element());
        self
    }

    pub fn footer(mut self, element: impl IntoElement) -> Self {
        self.footer = Some(element.into_any_element());
        self
    }

    pub fn bordered(mut self, bordered: bool) -> Self {
        self.bordered = bordered;
        self
    }

    pub fn shadow(mut self, shadow: bool) -> Self {
        self.shadow = shadow;
        self
    }
}

impl Default for Card {
    fn default() -> Self {
        Self::new()
    }
}

impl ParentElement for Card {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Card {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let has_header =
            self.title.is_some() || self.description.is_some() || self.header_end.is_some();
        v_flex()
            .rounded(radius::LG)
            .bg(theme.colors.content1)
            .text_color(theme.colors.foreground)
            .text_size(TEXT_BASE)
            .when(self.bordered, |this| {
                this.border_1().border_color(theme.colors.border)
            })
            .when(self.shadow, |this| this.shadow_sm())
            .overflow_hidden()
            .when(has_header, |this| {
                this.child(
                    h_flex()
                        .items_start()
                        .gap(px(12.))
                        .px(px(16.))
                        .pt(px(14.))
                        .child(
                            v_flex()
                                .flex_1()
                                .gap(px(2.))
                                .children(self.title.map(|title| {
                                    div().font_weight(gpui::FontWeight::SEMIBOLD).child(title)
                                }))
                                .children(self.description.map(|description| {
                                    div()
                                        .text_size(TEXT_SM)
                                        .text_color(theme.muted())
                                        .child(description)
                                })),
                        )
                        .children(self.header_end),
                )
            })
            .child(
                v_flex()
                    .gap(px(12.))
                    .p(px(16.))
                    .when(has_header, |this| this.pt(px(12.)))
                    .children(self.children),
            )
            .children(self.footer.map(|footer| {
                h_flex()
                    .gap(px(8.))
                    .justify_end()
                    .px(px(16.))
                    .py(px(10.))
                    .border_t_1()
                    .border_color(theme.colors.border)
                    .bg(theme.colors.content2.opacity(0.5))
                    .child(footer)
            }))
    }
}
