use std::{cell::RefCell, rc::Rc};

use gpui::{
    App, ElementId, IntoElement, RenderOnce, SharedString, Styled, Window, div, prelude::*, px,
};

use crate::{
    components::{ChangeHandler, Tooltip, focusable, use_focus},
    icon::Icon,
    motion::{self, child_id, duration, ease},
    theme::{ActiveTheme, Size, radius},
    util::{BoundsCell, h_flex, measure},
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TabsVariant {
    #[default]
    Solid,
    Underline,
}

#[derive(Clone)]
pub struct TabItem {
    key: SharedString,
    label: SharedString,
    icon: Option<Icon>,
    icon_only: bool,
    disabled: bool,
}

impl TabItem {
    pub fn new(key: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            icon: None,
            icon_only: false,
            disabled: false,
        }
    }

    /// Only the icon shows. `label` is its accessible name and tooltip.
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

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

#[derive(IntoElement)]
pub struct Tabs {
    id: ElementId,
    items: Vec<TabItem>,
    selected: SharedString,
    variant: TabsVariant,
    size: Size,
    full_width: bool,
    on_change: Option<ChangeHandler<SharedString>>,
}

impl Tabs {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            items: Vec::new(),
            selected: SharedString::default(),
            variant: TabsVariant::Solid,
            size: Size::Md,
            full_width: false,
            on_change: None,
        }
    }

    pub fn item(mut self, item: TabItem) -> Self {
        self.items.push(item);
        self
    }

    pub fn items(mut self, items: impl IntoIterator<Item = TabItem>) -> Self {
        self.items.extend(items);
        self
    }

    pub fn selected(mut self, key: impl Into<SharedString>) -> Self {
        self.selected = key.into();
        self
    }

    pub fn variant(mut self, variant: TabsVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    pub fn full_width(mut self, full_width: bool) -> Self {
        self.full_width = full_width;
        self
    }

    pub fn on_change(
        mut self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for Tabs {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let cells: Rc<RefCell<Vec<BoundsCell>>> = window
            .use_keyed_state(child_id(&self.id, "cells"), cx, |_, _| {
                Rc::new(RefCell::new(Vec::new()))
            })
            .read(cx)
            .clone();
        let container: BoundsCell = window
            .use_keyed_state(child_id(&self.id, "container"), cx, |_, _| {
                BoundsCell::default()
            })
            .read(cx)
            .clone();
        cells
            .borrow_mut()
            .resize_with(self.items.len(), BoundsCell::default);

        let selected_ix = self.items.iter().position(|item| item.key == self.selected);
        // Last frame's geometry of the selected tab, relative to the strip.
        let measured = selected_ix.and_then(|ix| {
            let tab = cells.borrow().get(ix)?.get()?;
            let strip = container.get()?;
            Some((tab.left() - strip.left(), tab.size.width))
        });
        let indicator = measured.map(|(left, width)| {
            let left = motion::tween(
                child_id(&self.id, "left"),
                left.into(),
                duration::GLIDE,
                ease::out_quint,
                window,
                cx,
            );
            let width = motion::tween(
                child_id(&self.id, "width"),
                width.into(),
                duration::GLIDE,
                ease::out_quint,
                window,
                cx,
            );
            (px(left), px(width))
        });
        // Nothing is measured before the first paint, and without another one the indicator would
        // stay away until something else redraws the window.
        if selected_ix.is_some() && indicator.is_none() {
            window.request_animation_frame();
        }

        let focuses: Vec<_> = self
            .items
            .iter()
            .map(|item| {
                let item_id =
                    ElementId::NamedChild(std::sync::Arc::new(self.id.clone()), item.key.clone());
                use_focus(&item_id, window, cx)
            })
            .collect();
        let theme = cx.theme();
        let solid = self.variant == TabsVariant::Solid;
        let pill_bg = if theme.is_dark() {
            theme.colors.content3
        } else {
            theme.colors.content1
        };
        let (foreground, muted, primary) =
            (theme.colors.foreground, theme.muted(), theme.colors.primary);
        let height = self.size.control_height() - if solid { px(6.) } else { px(0.) };

        let tabs = self.items.into_iter().enumerate().map(|(ix, item)| {
            let selected = Some(ix) == selected_ix;
            let on_change = self.on_change.clone();
            let key = item.key.clone();
            let cell = cells.borrow()[ix].clone();
            h_flex()
                .id(("tab", ix))
                .relative()
                .justify_center()
                .gap(self.size.gap())
                .h(height)
                .px(if item.icon_only {
                    px(8.)
                } else {
                    self.size.padding_x()
                })
                .when(self.full_width, |this| this.flex_1())
                .rounded(radius::SM)
                .text_color(if selected { foreground } else { muted })
                .font_weight(if selected {
                    gpui::FontWeight::MEDIUM
                } else {
                    gpui::FontWeight::NORMAL
                })
                .when(selected && indicator.is_none() && solid, |this| {
                    this.bg(pill_bg).shadow_sm()
                })
                .when(item.disabled, |this| this.opacity(0.45))
                .when(!item.disabled && !selected, |this| {
                    this.hover(|style| style.text_color(foreground))
                })
                .role(gpui::accesskit::Role::Tab)
                .aria_label(item.label.clone())
                .aria_selected(selected)
                .when(!item.disabled, |this| focusable(this, &focuses[ix], cx))
                .when(!item.disabled, |this| {
                    this.when_some(on_change, |this, on_change| {
                        this.cursor_pointer()
                            .on_click(move |_, window, cx| on_change(&key, window, cx))
                    })
                })
                .when(item.icon_only, |this| {
                    this.tooltip(Tooltip::text(item.label.clone()))
                })
                .child(measure(cell))
                .children(
                    item.icon
                        .map(|icon| icon.size_if_unset(self.size.icon_size())),
                )
                .when(!item.icon_only, |this| this.child(item.label))
        });

        h_flex()
            .id(self.id)
            .relative()
            .text_size(self.size.text_size())
            .role(gpui::accesskit::Role::TabList)
            .when(self.full_width, |this| this.w_full())
            .map(|this| {
                if solid {
                    this.p(px(3.))
                        .gap(px(2.))
                        .rounded(radius::MD)
                        .bg(theme.colors.content2)
                } else {
                    this.gap(px(4.))
                        .border_b_1()
                        .border_color(theme.colors.border)
                }
            })
            .child(measure(container))
            .when_some(indicator, |this, (left, width)| {
                this.child(if solid {
                    div()
                        .absolute()
                        .top(px(3.))
                        .left(left)
                        .w(width)
                        .h(height)
                        .rounded(radius::SM)
                        .bg(pill_bg)
                        .shadow_sm()
                } else {
                    div()
                        .absolute()
                        .bottom(px(-1.))
                        .left(left)
                        .w(width)
                        .h(px(2.))
                        .rounded_full()
                        .bg(primary)
                })
            })
            .children(tabs)
    }
}
