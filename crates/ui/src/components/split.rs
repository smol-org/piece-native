use gpui::{
    AnyElement, App, Context, CursorStyle, ElementId, Empty, Entity, IntoElement, Pixels, Render,
    RenderOnce, Styled, Window, div, prelude::*, px, relative,
};

use crate::{
    components::{
        Orientation, STEPPER_CONTEXT, StepDown, StepUp, focus_ring, shows_focus, use_focus,
    },
    motion::child_id,
    theme::ActiveTheme,
    util::{BoundsCell, measure},
};

#[derive(Clone)]
struct DividerDrag(ElementId);

struct DragPreview;

impl Render for DragPreview {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        Empty
    }
}

/// Two panes with a divider between them that drags to resize. Keeps the split itself, for as
/// long as the app runs. Double-click the divider to reset it; with keyboard focus the arrow
/// keys move it.
#[derive(IntoElement)]
pub struct SplitPane {
    id: ElementId,
    orientation: Orientation,
    first: AnyElement,
    second: AnyElement,
    default_split: f32,
    min_first: Pixels,
    min_second: Pixels,
}

impl SplitPane {
    /// `Horizontal` puts the panes side by side, `Vertical` stacks them.
    pub fn new(
        id: impl Into<ElementId>,
        orientation: Orientation,
        first: impl IntoElement,
        second: impl IntoElement,
    ) -> Self {
        Self {
            id: id.into(),
            orientation,
            first: first.into_any_element(),
            second: second.into_any_element(),
            default_split: 0.5,
            min_first: px(80.),
            min_second: px(80.),
        }
    }

    /// The first pane's share of the space, from 0 to 1, before any drag.
    pub fn default_split(mut self, split: f32) -> Self {
        self.default_split = split.clamp(0., 1.);
        self
    }

    pub fn min_first(mut self, size: Pixels) -> Self {
        self.min_first = size;
        self
    }

    pub fn min_second(mut self, size: Pixels) -> Self {
        self.min_second = size;
        self
    }
}

/// Keeps a split inside the minimum sizes for a container of `length`.
fn clamp_split(split: f32, length: Pixels, min_first: Pixels, min_second: Pixels) -> f32 {
    if length <= min_first + min_second {
        return split.clamp(0., 1.);
    }
    let low = min_first / length;
    let high = 1. - min_second / length;
    split.clamp(low, high)
}

impl RenderOnce for SplitPane {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let default_split = self.default_split;
        let split: Entity<f32> =
            window.use_keyed_state(child_id(&self.id, "split"), cx, move |_, _| default_split);
        let container: BoundsCell = window
            .use_keyed_state(child_id(&self.id, "container"), cx, |_, _| {
                BoundsCell::default()
            })
            .read(cx)
            .clone();
        let focus = use_focus(&child_id(&self.id, "divider"), window, cx);
        let ring = shows_focus(&focus, window).then(|| focus_ring(cx));
        let horizontal = self.orientation == Orientation::Horizontal;
        let (min_first, min_second) = (self.min_first, self.min_second);
        let length_of = move |bounds: gpui::Bounds<Pixels>| {
            if horizontal {
                bounds.size.width
            } else {
                bounds.size.height
            }
        };
        let value = match container.get() {
            Some(bounds) => clamp_split(*split.read(cx), length_of(bounds), min_first, min_second),
            None => *split.read(cx),
        };

        let theme = cx.theme();
        let (line, accent) = (theme.colors.border, theme.colors.focus);
        let id = self.id.clone();
        let (drag_split, drag_container) = (split.clone(), container.clone());
        let (reset_split, up_split, down_split) = (split.clone(), split.clone(), split);
        let (up_container, down_container) = (container.clone(), container.clone());
        let nudge = move |split: &Entity<f32>, container: &BoundsCell, delta: f32, cx: &mut App| {
            let length = container.get().map(length_of).unwrap_or(px(1.));
            split.update(cx, |value, cx| {
                *value = clamp_split(*value + delta, length, min_first, min_second);
                cx.notify();
            });
        };

        let divider = div()
            .id(child_id(&self.id, "divider"))
            .relative()
            .flex_none()
            .map(|this| {
                if horizontal {
                    this.w(px(1.)).h_full()
                } else {
                    this.h(px(1.)).w_full()
                }
            })
            .bg(line)
            .when_some(ring, |this, ring| this.bg(accent).shadow(vec![ring]))
            .track_focus(&focus)
            .key_context(STEPPER_CONTEXT)
            .on_action(move |_: &StepUp, _, cx| nudge(&up_split, &up_container, 0.02, cx))
            .on_action(move |_: &StepDown, _, cx| nudge(&down_split, &down_container, -0.02, cx))
            .role(gpui::accesskit::Role::Splitter)
            // A wider invisible strip to grab, centered on the line.
            .child(
                div()
                    .id(child_id(&self.id, "grip"))
                    .absolute()
                    .map(|this| {
                        if horizontal {
                            this.top_0().bottom_0().left(px(-4.)).w(px(9.))
                        } else {
                            this.left_0().right_0().top(px(-4.)).h(px(9.))
                        }
                    })
                    .cursor(if horizontal {
                        CursorStyle::ResizeLeftRight
                    } else {
                        CursorStyle::ResizeUpDown
                    })
                    .on_click(move |event, _, cx| {
                        if event.click_count() == 2 {
                            reset_split.update(cx, |value, cx| {
                                *value = default_split;
                                cx.notify();
                            });
                        }
                    })
                    .on_drag(DividerDrag(id.clone()), |_, _, _, cx| {
                        cx.new(|_| DragPreview)
                    })
                    .on_drag_move::<DividerDrag>(move |event, _, cx| {
                        if event.drag(cx).0 != id {
                            return;
                        }
                        let Some(bounds) = drag_container.get() else {
                            return;
                        };
                        let length = length_of(bounds);
                        let offset = if horizontal {
                            event.event.position.x - bounds.left()
                        } else {
                            event.event.position.y - bounds.top()
                        };
                        let next = clamp_split(offset / length, length, min_first, min_second);
                        drag_split.update(cx, |value, cx| {
                            *value = next;
                            cx.notify();
                        });
                    }),
            );

        let first = div()
            .flex_none()
            .overflow_hidden()
            .map(|this| {
                if horizontal {
                    this.h_full().w(relative(value))
                } else {
                    this.w_full().h(relative(value))
                }
            })
            .child(self.first);
        let second = div()
            .flex_1()
            .overflow_hidden()
            .map(|this| {
                if horizontal {
                    this.h_full().min_w(px(0.))
                } else {
                    this.w_full().min_h(px(0.))
                }
            })
            .child(self.second);

        div()
            .id(self.id)
            .relative()
            .size_full()
            .flex()
            .map(|this| {
                if horizontal {
                    this.flex_row()
                } else {
                    this.flex_col()
                }
            })
            .child(measure(container))
            .child(first)
            .child(divider)
            .child(second)
    }
}
