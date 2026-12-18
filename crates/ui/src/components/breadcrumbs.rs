use std::rc::Rc;

use gpui::{
    App, ElementId, IntoElement, RenderOnce, SharedString, Styled, Window, div, prelude::*, px,
};

use crate::{
    components::{ChangeHandler, focusable, use_focus},
    icon::{Icon, IconName},
    motion::child_id,
    theme::{ActiveTheme, TEXT_SM, radius},
    util::h_flex,
};

pub struct BreadcrumbItem {
    key: SharedString,
    label: SharedString,
    icon: Option<Icon>,
    icon_only: bool,
}

impl BreadcrumbItem {
    pub fn new(key: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            icon: None,
            icon_only: false,
        }
    }

    /// Only the icon shows, like a home crumb. `label` is its accessible name.
    pub fn icon_only(
        key: impl Into<SharedString>,
        icon: impl Into<Icon>,
        label: impl Into<SharedString>,
    ) -> Self {
        Self {
            icon: Some(icon.into()),
            icon_only: true,
            ..Self::new(key, label)
        }
    }

    pub fn icon(mut self, icon: impl Into<Icon>) -> Self {
        self.icon = Some(icon.into());
        self
    }
}

/// The path to the current page. Every crumb but the last is a link back.
#[derive(IntoElement)]
pub struct Breadcrumbs {
    id: ElementId,
    items: Vec<BreadcrumbItem>,
    on_click: Option<ChangeHandler<SharedString>>,
}

impl Breadcrumbs {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            items: Vec::new(),
            on_click: None,
        }
    }

    pub fn item(mut self, item: BreadcrumbItem) -> Self {
        self.items.push(item);
        self
    }

    pub fn items(mut self, items: impl IntoIterator<Item = BreadcrumbItem>) -> Self {
        self.items.extend(items);
        self
    }

    /// Called with a crumb's key when it's pressed.
    pub fn on_click(
        mut self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for Breadcrumbs {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let focuses: Vec<_> = self
            .items
            .iter()
            .map(|item| {
                let item_id =
                    ElementId::NamedChild(std::sync::Arc::new(self.id.clone()), item.key.clone());
                use_focus(&child_id(&item_id, "crumb"), window, cx)
            })
            .collect();
        let theme = cx.theme();
        let (foreground, muted) = (theme.colors.foreground, theme.muted());
        let count = self.items.len();
        let mut children = Vec::with_capacity(count * 2);
        for (ix, item) in self.items.into_iter().enumerate() {
            let current = ix + 1 == count;
            if ix > 0 {
                children.push(
                    Icon::new(IconName::ChevronRight)
                        .size(px(12.))
                        .color(theme.subtle())
                        .into_any_element(),
                );
            }
            let (handler, key) = (self.on_click.clone(), item.key.clone());
            children.push(
                h_flex()
                    .id(("crumb", ix))
                    .gap(px(4.))
                    .px(px(2.))
                    .rounded(radius::SM)
                    .text_color(if current { foreground } else { muted })
                    .when(current, |this| this.font_weight(gpui::FontWeight::MEDIUM))
                    .role(gpui::accesskit::Role::Link)
                    .aria_label(item.label.clone())
                    .when(!current, |this| {
                        focusable(this, &focuses[ix], cx)
                            .cursor_pointer()
                            .hover(|style| style.text_color(foreground))
                            .when_some(handler, |this, handler| {
                                this.on_click(move |_, window, cx| handler(&key, window, cx))
                            })
                    })
                    .children(item.icon.map(|icon| icon.size_if_unset(px(14.))))
                    .when(!item.icon_only, |this| this.child(item.label))
                    .into_any_element(),
            );
        }
        div()
            .id(self.id)
            .flex()
            .items_center()
            .flex_wrap()
            .gap(px(4.))
            .text_size(TEXT_SM)
            .role(gpui::accesskit::Role::Navigation)
            .children(children)
    }
}
