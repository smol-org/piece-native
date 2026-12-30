use std::rc::Rc;

use gpui::{
    AnyElement, App, ElementId, IntoElement, RenderOnce, SharedString, Styled, Window, div,
    prelude::*, px,
};

use crate::{
    components::{ClickHandler, focusable, use_focus},
    theme::{ActiveTheme, TEXT_SM, TEXT_XS, radius},
    util::{h_flex, v_flex},
};

const ROW_HEIGHT: gpui::Pixels = px(26.);
const INDENT: f32 = 16.;

/// One selectable line in a dense list, like layers, effects or a device tree in an
/// inspector-style app. The selected row is raised with a bar at its left edge. Put a swatch or
/// icon in `start` and a count or status in `end`.
#[derive(IntoElement)]
pub struct ListRow {
    id: ElementId,
    label: SharedString,
    detail: Option<SharedString>,
    start: Option<AnyElement>,
    end: Option<AnyElement>,
    depth: usize,
    selected: bool,
    disabled: bool,
    on_click: Option<ClickHandler>,
}

impl ListRow {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            detail: None,
            start: None,
            end: None,
            depth: 0,
            selected: false,
            disabled: false,
            on_click: None,
        }
    }

    /// A smaller second line under the label, like a summary. Makes the row taller.
    pub fn detail(mut self, detail: impl Into<SharedString>) -> Self {
        self.detail = Some(detail.into());
        self
    }

    pub fn start(mut self, element: impl IntoElement) -> Self {
        self.start = Some(element.into_any_element());
        self
    }

    pub fn end(mut self, element: impl IntoElement) -> Self {
        self.end = Some(element.into_any_element());
        self
    }

    /// Indents the row one step per level, for trees.
    pub fn depth(mut self, depth: usize) -> Self {
        self.depth = depth;
        self
    }

    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    /// Dims the row, like a hidden layer. It can still be selected, so it can be turned back on.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_click(
        mut self,
        handler: impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for ListRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let focus = use_focus(&self.id, window, cx);
        let theme = cx.theme();
        let (raised, hover, primary, muted) = (
            theme.colors.content3,
            theme.hover(),
            theme.colors.primary,
            theme.muted(),
        );
        h_flex()
            .id(self.id)
            .relative()
            .map(|this| match self.detail {
                Some(_) => this.py(px(5.)),
                None => this.h(ROW_HEIGHT),
            })
            .flex_none()
            .pl(px(6. + self.depth as f32 * INDENT))
            .pr(px(6.))
            .gap(px(8.))
            .rounded(radius::SM)
            .text_size(TEXT_SM)
            .text_color(theme.colors.foreground)
            .when(self.selected, |this| {
                this.bg(raised).child(
                    div()
                        .absolute()
                        .left_0()
                        .top_0()
                        .bottom_0()
                        .w(px(2.))
                        .bg(primary),
                )
            })
            .when(!self.selected, |this| {
                this.hover(move |style| style.bg(hover))
            })
            .role(gpui::accesskit::Role::ListItem)
            .aria_label(self.label.clone())
            .when_some(self.on_click, |this, on_click| {
                focusable(this, &focus, cx)
                    .cursor_pointer()
                    .on_click(move |event, window, cx| on_click(event, window, cx))
            })
            .child(
                h_flex()
                    .flex_1()
                    .min_w(px(0.))
                    .gap(px(8.))
                    .when(self.disabled, |this| this.opacity(0.45))
                    .children(self.start.map(|start| div().flex_none().child(start)))
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w(px(0.))
                            .child(div().truncate().child(self.label))
                            .children(self.detail.map(|detail| {
                                div()
                                    .truncate()
                                    .text_size(TEXT_XS)
                                    .text_color(muted)
                                    .child(detail)
                            })),
                    ),
            )
            .children(self.end.map(|end| div().flex_none().child(end)))
    }
}
