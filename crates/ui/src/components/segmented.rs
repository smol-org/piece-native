use std::{cell::RefCell, rc::Rc};

use gpui::{
    App, ElementId, IntoElement, RenderOnce, SharedString, Styled, Window, div, prelude::*, px,
};

use crate::{
    components::{ChangeHandler, STEPPER_CONTEXT, StepDown, StepUp, Tooltip, focusable, use_focus},
    icon::Icon,
    motion::{self, child_id, duration, ease},
    theme::{ActiveTheme, Color, Radius, Size},
    util::{BoundsCell, h_flex, measure},
};

#[derive(Clone)]
pub struct SegmentItem {
    value: SharedString,
    label: SharedString,
    icon: Option<Icon>,
    icon_only: bool,
    disabled: bool,
}

impl SegmentItem {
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

/// A compact choice between a few options, with a pill that glides to the picked one. One tab
/// stop; the arrow keys move the choice.
#[derive(IntoElement)]
pub struct SegmentedControl {
    id: ElementId,
    label: SharedString,
    items: Vec<SegmentItem>,
    selected: SharedString,
    size: Size,
    color: Color,
    radius: Radius,
    full_width: bool,
    on_change: Option<ChangeHandler<SharedString>>,
}

impl SegmentedControl {
    /// `label` names the whole group for screen readers. It's never drawn.
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            items: Vec::new(),
            selected: SharedString::default(),
            size: Size::Md,
            color: Color::Default,
            radius: Radius::Md,
            full_width: false,
            on_change: None,
        }
    }

    pub fn item(mut self, item: SegmentItem) -> Self {
        self.items.push(item);
        self
    }

    pub fn items(mut self, items: impl IntoIterator<Item = SegmentItem>) -> Self {
        self.items.extend(items);
        self
    }

    pub fn selected(mut self, value: impl Into<SharedString>) -> Self {
        self.selected = value.into();
        self
    }

    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    /// Fills the pill. `Default` keeps it a quiet step up from the strip.
    pub fn color(mut self, color: Color) -> Self {
        self.color = color;
        self
    }

    /// The strip's corners. The pill follows them.
    pub fn radius(mut self, radius: Radius) -> Self {
        self.radius = radius;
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

/// The next enabled item from `from` in `direction`, stopping at the ends.
fn neighbor(items: &[SegmentItem], from: usize, direction: isize) -> Option<usize> {
    let mut ix = from as isize + direction;
    while ix >= 0 && (ix as usize) < items.len() {
        if !items[ix as usize].disabled {
            return Some(ix as usize);
        }
        ix += direction;
    }
    None
}

impl RenderOnce for SegmentedControl {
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
        let focus = use_focus(&self.id, window, cx);
        cells
            .borrow_mut()
            .resize_with(self.items.len(), BoundsCell::default);

        let selected_ix = self
            .items
            .iter()
            .position(|item| item.value == self.selected);
        let measured = selected_ix.and_then(|ix| {
            let cell = cells.borrow().get(ix)?.get()?;
            let strip = container.get()?;
            Some((cell.left() - strip.left(), cell.size.width))
        });
        let pill = measured.map(|(left, width)| {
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

        // Nothing is measured before the first paint, and without another one the pill would stay
        // away until something else redraws the window.
        if selected_ix.is_some() && measured.is_none() {
            window.request_animation_frame();
        }

        let theme = cx.theme();
        let (foreground, muted) = (theme.colors.foreground, theme.muted());
        let (pill_bg, pill_text) = match self.color {
            Color::Default if theme.is_dark() => (theme.colors.content3, foreground),
            Color::Default => (theme.colors.content1, foreground),
            color => (theme.color(color), theme.on_color(color)),
        };
        // One step inside the strip, like SM inside MD.
        let pill_radius = match self.radius {
            Radius::None => Radius::None,
            Radius::Sm | Radius::Md => Radius::Sm,
            Radius::Lg => Radius::Md,
            Radius::Xl => Radius::Lg,
            Radius::Full => Radius::Full,
        }
        .px();
        let height = self.size.control_height() - px(6.);
        let items = Rc::new(self.items.clone());

        let segments = self.items.into_iter().enumerate().map(|(ix, item)| {
            let selected = Some(ix) == selected_ix;
            let on_change = self.on_change.clone();
            let value = item.value.clone();
            let cell = cells.borrow()[ix].clone();
            h_flex()
                .id(("segment", ix))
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
                .rounded(pill_radius)
                .text_color(if selected { pill_text } else { muted })
                .when(selected, |this| this.font_weight(gpui::FontWeight::MEDIUM))
                .when(item.disabled, |this| this.opacity(0.45))
                .when(!item.disabled && !selected, |this| {
                    this.hover(|style| style.text_color(foreground))
                })
                .role(gpui::accesskit::Role::RadioButton)
                .aria_label(item.label.clone())
                .aria_toggled(selected.into())
                .when(!item.disabled, |this| {
                    this.when_some(on_change, |this, on_change| {
                        this.cursor_pointer()
                            .on_click(move |_, window, cx| on_change(&value, window, cx))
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

        let step = |direction: isize| {
            let (items, on_change) = (items.clone(), self.on_change.clone());
            move |window: &mut Window, cx: &mut App| {
                let from = selected_ix.unwrap_or(0);
                if let (Some(next), Some(on_change)) =
                    (neighbor(&items, from, direction), on_change.as_ref())
                {
                    on_change(&items[next].value, window, cx);
                }
            }
        };
        let (forward, back) = (step(1), step(-1));

        focusable(h_flex().id(self.id), &focus, cx)
            .key_context(STEPPER_CONTEXT)
            .on_action(move |_: &StepUp, window, cx| forward(window, cx))
            .on_action(move |_: &StepDown, window, cx| back(window, cx))
            .relative()
            .flex_none()
            .p(px(3.))
            .gap(px(2.))
            .rounded(self.radius.px())
            .bg(theme.colors.content2)
            .text_size(self.size.text_size())
            .role(gpui::accesskit::Role::RadioGroup)
            .aria_label(self.label)
            .when(self.full_width, |this| this.w_full())
            .child(measure(container))
            .when_some(pill, |this, (left, width)| {
                this.child(
                    div()
                        .absolute()
                        .top(px(3.))
                        .left(left)
                        .w(width)
                        .h(height)
                        .rounded(pill_radius)
                        .bg(pill_bg)
                        .shadow_sm(),
                )
            })
            .children(segments)
    }
}
