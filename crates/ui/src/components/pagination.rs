use std::rc::Rc;

use gpui::{App, ElementId, IntoElement, RenderOnce, Styled, Window, div, prelude::*, px};

use crate::{
    components::{Button, ChangeHandler},
    icon::{Icon, IconName},
    motion::child_id,
    theme::{ActiveTheme, Color, Size, Variant},
    util::h_flex,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Slot {
    Page(usize),
    Gap,
}

/// The page numbers to show: always the first and last, `siblings` either side of the
/// current one, and a gap where pages are skipped. Ported from the web library.
fn slots(page: usize, total: usize, siblings: usize) -> Vec<Slot> {
    let visible = siblings * 2 + 5;
    if total <= visible {
        return (1..=total).map(Slot::Page).collect();
    }
    let left = page.saturating_sub(siblings).max(1);
    let right = (page + siblings).min(total);
    let gap_left = left > 2;
    let gap_right = right < total - 1;
    let run = 3 + siblings * 2;
    match (gap_left, gap_right) {
        (false, true) => (1..=run)
            .map(Slot::Page)
            .chain([Slot::Gap, Slot::Page(total)])
            .collect(),
        (true, false) => [Slot::Page(1), Slot::Gap]
            .into_iter()
            .chain((total - run + 1..=total).map(Slot::Page))
            .collect(),
        _ => [Slot::Page(1), Slot::Gap]
            .into_iter()
            .chain((left..=right).map(Slot::Page))
            .chain([Slot::Gap, Slot::Page(total)])
            .collect(),
    }
}

/// Page numbers with previous and next buttons. Pages count from 1.
#[derive(IntoElement)]
pub struct Pagination {
    id: ElementId,
    total: usize,
    page: usize,
    siblings: usize,
    size: Size,
    disabled: bool,
    on_change: Option<ChangeHandler<usize>>,
}

impl Pagination {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            total: 1,
            page: 1,
            siblings: 1,
            size: Size::Sm,
            disabled: false,
            on_change: None,
        }
    }

    pub fn total(mut self, total: usize) -> Self {
        self.total = total.max(1);
        self
    }

    pub fn page(mut self, page: usize) -> Self {
        self.page = page;
        self
    }

    /// How many pages show either side of the current one.
    pub fn siblings(mut self, siblings: usize) -> Self {
        self.siblings = siblings;
        self
    }

    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_change(mut self, handler: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for Pagination {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let page = self.page.clamp(1, self.total);
        let muted = cx.theme().muted();
        let go = |to: usize| {
            let on_change = self.on_change.clone();
            move |_: &gpui::ClickEvent, window: &mut Window, cx: &mut App| {
                if let Some(on_change) = on_change.as_ref() {
                    on_change(&to, window, cx);
                }
            }
        };
        let items = slots(page, self.total, self.siblings)
            .into_iter()
            .enumerate()
            .map(|(ix, slot)| match slot {
                Slot::Page(number) => {
                    let current = number == page;
                    Button::new(("page", number), number.to_string())
                        .size(self.size)
                        .variant(if current {
                            Variant::Solid
                        } else {
                            Variant::Ghost
                        })
                        .color(if current {
                            Color::Primary
                        } else {
                            Color::Default
                        })
                        .disabled(self.disabled)
                        .on_click(go(number))
                        .into_any_element()
                }
                Slot::Gap => div()
                    .id(("gap", ix))
                    .w(self.size.control_height())
                    .flex()
                    .justify_center()
                    .child(
                        Icon::new(IconName::MoreHorizontal)
                            .size(self.size.icon_size())
                            .color(muted),
                    )
                    .into_any_element(),
            });
        h_flex()
            .id(self.id.clone())
            .gap(px(2.))
            .role(gpui::accesskit::Role::Navigation)
            .child(
                Button::icon_only(
                    child_id(&self.id, "previous"),
                    IconName::ChevronLeft,
                    "Previous page",
                )
                .size(self.size)
                .variant(Variant::Ghost)
                .disabled(self.disabled || page == 1)
                .on_click(go(page.saturating_sub(1).max(1))),
            )
            .children(items)
            .child(
                Button::icon_only(
                    child_id(&self.id, "next"),
                    IconName::ChevronRight,
                    "Next page",
                )
                .size(self.size)
                .variant(Variant::Ghost)
                .disabled(self.disabled || page == self.total)
                .on_click(go((page + 1).min(self.total))),
            )
    }
}
