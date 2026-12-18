use gpui::{
    AnyElement, App, IntoElement, ParentElement, RenderOnce, SharedString, Styled, Window, div,
    prelude::*, px,
};
use smallvec::SmallVec;

use crate::{
    icon::Icon,
    theme::{ActiveTheme, TEXT_LG, TEXT_SM, radius},
    util::{h_flex, v_flex},
};

#[derive(IntoElement)]
pub struct EmptyState {
    icon: Option<Icon>,
    title: SharedString,
    description: Option<SharedString>,
    actions: SmallVec<[AnyElement; 2]>,
}

impl EmptyState {
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            icon: None,
            title: title.into(),
            description: None,
            actions: SmallVec::new(),
        }
    }

    pub fn icon(mut self, icon: impl Into<Icon>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }
}

/// Children become the action buttons under the text.
impl ParentElement for EmptyState {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.actions.extend(elements);
    }
}

impl RenderOnce for EmptyState {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        v_flex()
            .items_center()
            .justify_center()
            .gap(px(6.))
            .p(px(24.))
            .text_color(theme.colors.foreground)
            .children(self.icon.map(|icon| {
                div()
                    .mb(px(6.))
                    .size(px(44.))
                    .rounded(radius::LG)
                    .bg(theme.colors.content2)
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(icon.size_if_unset(px(22.)).color_if_unset(theme.muted()))
            }))
            .child(
                div()
                    .text_size(TEXT_LG)
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .child(self.title),
            )
            .children(self.description.map(|description| {
                div()
                    .max_w(px(360.))
                    .text_center()
                    .text_size(TEXT_SM)
                    .text_color(theme.muted())
                    .child(description)
            }))
            .when(!self.actions.is_empty(), |this| {
                this.child(h_flex().gap(px(8.)).pt(px(10.)).children(self.actions))
            })
    }
}
