use std::rc::Rc;

use gpui::{
    App, ElementId, IntoElement, RenderOnce, SharedString, Styled, Window, div, prelude::*,
    relative,
};

use crate::{
    components::{ChangeHandler, Tooltip, focusable, use_focus},
    icon::Icon,
    motion::child_id,
    theme::{ActiveTheme, Size, radius},
    util::h_flex,
};

#[derive(Clone)]
pub struct ToggleItem {
    value: SharedString,
    label: SharedString,
    icon: Option<Icon>,
    icon_only: bool,
    disabled: bool,
}

impl ToggleItem {
    pub fn new(value: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            icon: None,
            icon_only: false,
            disabled: false,
        }
    }

    /// Only the icon shows. `label` is its accessible name and tooltip.
    pub fn icon_only(
        value: impl Into<SharedString>,
        icon: impl Into<Icon>,
        label: impl Into<SharedString>,
    ) -> Self {
        Self {
            icon: Some(icon.into()),
            icon_only: true,
            ..Self::new(value, label)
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

/// A row of buttons that stay pressed, like bold and italic in a toolbar. Several can be
/// pressed at once. To pick one, use `SegmentedControl` or `RadioGroup`.
#[derive(IntoElement)]
pub struct ToggleGroup {
    id: ElementId,
    label: SharedString,
    items: Vec<ToggleItem>,
    selected: Vec<SharedString>,
    size: Size,
    on_change: Option<ChangeHandler<Vec<SharedString>>>,
}

impl ToggleGroup {
    /// `label` names the whole group for screen readers. It's never drawn.
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            items: Vec::new(),
            selected: Vec::new(),
            size: Size::Md,
            on_change: None,
        }
    }

    pub fn item(mut self, item: ToggleItem) -> Self {
        self.items.push(item);
        self
    }

    pub fn items(mut self, items: impl IntoIterator<Item = ToggleItem>) -> Self {
        self.items.extend(items);
        self
    }

    pub fn selected(mut self, values: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        self.selected = values.into_iter().map(Into::into).collect();
        self
    }

    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    /// Called with every selected value after a press.
    pub fn on_change(
        mut self,
        handler: impl Fn(&Vec<SharedString>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for ToggleGroup {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let focuses: Vec<_> = self
            .items
            .iter()
            .map(|item| {
                let item_id = gpui::ElementId::NamedChild(
                    std::sync::Arc::new(self.id.clone()),
                    item.value.clone(),
                );
                use_focus(&child_id(&item_id, "toggle"), window, cx)
            })
            .collect();
        let theme = cx.theme();
        let (foreground, muted, hover, pressed_bg, border) = (
            theme.colors.foreground,
            theme.muted(),
            theme.hover(),
            theme.pressed(),
            theme.colors.border,
        );
        let height = self.size.control_height();
        let count = self.items.len();

        let buttons = self.items.into_iter().enumerate().map(|(ix, item)| {
            let is_selected = self.selected.contains(&item.value);
            let (selected, on_change, value) = (
                self.selected.clone(),
                self.on_change.clone(),
                item.value.clone(),
            );
            h_flex()
                .id(("toggle", ix))
                .h(height)
                .map(|this| {
                    if item.icon_only {
                        this.w(height).justify_center()
                    } else {
                        this.px(self.size.padding_x())
                    }
                })
                .gap(self.size.gap())
                .text_size(self.size.text_size())
                .line_height(relative(1.))
                .text_color(if is_selected { foreground } else { muted })
                .when(is_selected, |this| this.bg(pressed_bg))
                .when(ix > 0, |this| this.border_l_1().border_color(border))
                .when(ix == 0, |this| this.rounded_l(radius::MD))
                .when(ix + 1 == count, |this| this.rounded_r(radius::MD))
                .when(item.disabled, |this| this.opacity(0.45))
                .role(gpui::accesskit::Role::Button)
                .aria_label(item.label.clone())
                .aria_toggled(is_selected.into())
                .when(!item.disabled, |this| {
                    focusable(this, &focuses[ix], cx)
                        .cursor_pointer()
                        .when(!is_selected, |this| {
                            this.hover(|style| style.bg(hover).text_color(foreground))
                        })
                        .when_some(on_change, |this, on_change| {
                            this.on_click(move |_, window, cx| {
                                let next: Vec<SharedString> = if selected.contains(&value) {
                                    selected.iter().filter(|v| **v != value).cloned().collect()
                                } else {
                                    selected.iter().cloned().chain([value.clone()]).collect()
                                };
                                on_change(&next, window, cx);
                            })
                        })
                })
                .when(item.icon_only, |this| {
                    this.tooltip(Tooltip::text(item.label.clone()))
                })
                .children(
                    item.icon
                        .map(|icon| icon.size_if_unset(self.size.icon_size())),
                )
                .when(!item.icon_only, |this| this.child(item.label))
        });

        div()
            .id(self.id)
            .flex()
            .flex_none()
            .rounded(radius::MD)
            .border_1()
            .border_color(border)
            .role(gpui::accesskit::Role::Toolbar)
            .aria_label(self.label)
            .children(buttons)
    }
}
