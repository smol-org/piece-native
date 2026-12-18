use std::rc::Rc;

use gpui::{
    Anchor, AnyElement, App, Bounds, ElementId, Entity, FocusHandle, IntoElement, MouseButton,
    Pixels, RenderOnce, Styled, Window, anchored, deferred, div, point, prelude::*, px,
};

use crate::{
    components::{Dismiss, MENU_CONTEXT, floating_surface, pop_in, presence},
    motion::child_id,
    util::{BoundsCell, measure},
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Placement {
    #[default]
    BottomStart,
    BottomEnd,
    TopStart,
    TopEnd,
}

impl Placement {
    fn opens_up(self) -> bool {
        matches!(self, Placement::TopStart | Placement::TopEnd)
    }

    pub(crate) fn origin(self) -> gpui::Point<f32> {
        match self {
            Placement::BottomStart => point(0., 0.),
            Placement::BottomEnd => point(1., 0.),
            Placement::TopStart => point(0., 1.),
            Placement::TopEnd => point(1., 1.),
        }
    }
}

/// The open flag, focus and trigger position every trigger-and-surface component keeps.
#[derive(Clone)]
pub(crate) struct Floating {
    pub open: Entity<bool>,
    pub focus: FocusHandle,
    pub trigger: BoundsCell,
}

impl Floating {
    pub fn use_state(id: &ElementId, window: &mut Window, cx: &mut App) -> Self {
        let open = window.use_keyed_state(child_id(id, "open"), cx, |_, _| false);
        let focus = window
            .use_keyed_state(child_id(id, "focus"), cx, |_, cx| cx.focus_handle())
            .read(cx)
            .clone();
        let trigger = window
            .use_keyed_state(child_id(id, "trigger"), cx, |_, _| BoundsCell::default())
            .read(cx)
            .clone();
        Self {
            open,
            focus,
            trigger,
        }
    }

    pub fn is_open(&self, cx: &App) -> bool {
        *self.open.read(cx)
    }

    pub fn set_open(&self, open: bool, window: &mut Window, cx: &mut App) {
        self.open.update(cx, |value, cx| {
            *value = open;
            cx.notify();
        });
        if open {
            window.focus(&self.focus, cx);
        }
    }

    pub fn toggle(&self, window: &mut Window, cx: &mut App) {
        let open = !self.is_open(cx);
        self.set_open(open, window, cx);
    }

    pub fn trigger_bounds(&self) -> Option<Bounds<Pixels>> {
        self.trigger.get()
    }

    /// Closes on a click outside the surface, unless it lands on the trigger, which toggles by itself.
    pub fn close_on_outside_click<E: InteractiveElement>(&self, element: E) -> E {
        let this = self.clone();
        element.on_mouse_down_out(move |event, window, cx| {
            if this
                .trigger_bounds()
                .is_some_and(|bounds| bounds.contains(&event.position))
            {
                return;
            }
            this.set_open(false, window, cx);
        })
    }

    pub fn measure_trigger(&self) -> impl IntoElement {
        measure(self.trigger.clone())
    }
}

/// Puts `surface` in a top layer just outside the trigger it sits inside. The trigger's
/// wrapper must be `relative`.
pub(crate) fn anchored_layer(placement: Placement, surface: impl IntoElement) -> impl IntoElement {
    let gap = px(4.);
    let holder = div().absolute();
    let holder = match placement {
        Placement::BottomStart => holder.top_full().left_0(),
        Placement::BottomEnd => holder.top_full().right_0(),
        Placement::TopStart => holder.bottom_full().left_0(),
        Placement::TopEnd => holder.bottom_full().right_0(),
    };
    let anchor = match placement {
        Placement::BottomStart => Anchor::TopLeft,
        Placement::BottomEnd => Anchor::TopRight,
        Placement::TopStart => Anchor::BottomLeft,
        Placement::TopEnd => Anchor::BottomRight,
    };
    let offset = if placement.opens_up() {
        point(px(0.), -gap)
    } else {
        point(px(0.), gap)
    };
    holder.child(
        deferred(
            anchored()
                .anchor(anchor)
                .offset(offset)
                .snap_to_window_with_margin(px(8.))
                .child(surface),
        )
        .with_priority(1),
    )
}

type ContentBuilder = Rc<dyn Fn(&mut Window, &mut App) -> AnyElement>;

#[derive(IntoElement)]
pub struct Popover {
    id: ElementId,
    trigger: Option<AnyElement>,
    content: Option<ContentBuilder>,
    placement: Placement,
}

impl Popover {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            trigger: None,
            content: None,
            placement: Placement::BottomStart,
        }
    }

    pub fn trigger(mut self, trigger: impl IntoElement) -> Self {
        self.trigger = Some(trigger.into_any_element());
        self
    }

    pub fn content<E: IntoElement>(
        mut self,
        build: impl Fn(&mut Window, &mut App) -> E + 'static,
    ) -> Self {
        self.content = Some(Rc::new(move |window, cx| {
            build(window, cx).into_any_element()
        }));
        self
    }

    pub fn placement(mut self, placement: Placement) -> Self {
        self.placement = placement;
        self
    }
}

impl RenderOnce for Popover {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let floating = Floating::use_state(&self.id, window, cx);
        let shown = presence(
            child_id(&self.id, "presence"),
            floating.is_open(cx),
            window,
            cx,
        );
        let toggle = floating.clone();
        let placement = self.placement;

        div()
            .id(self.id.clone())
            .relative()
            .flex_none()
            .child(floating.measure_trigger())
            .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                toggle.toggle(window, cx)
            })
            .children(self.trigger)
            .when_some(shown.zip(self.content), |this, (t, content)| {
                let close = floating.clone();
                let surface = floating.close_on_outside_click(
                    floating_surface(cx)
                        .id(child_id(&self.id, "surface"))
                        .role(gpui::accesskit::Role::Dialog)
                        .track_focus(&floating.focus)
                        .key_context(MENU_CONTEXT)
                        .on_action(move |_: &Dismiss, window, cx| close.set_open(false, window, cx))
                        // Clicks inside shouldn't reach the trigger behind the layer. A field
                        // inside blurs on a click elsewhere; keep focus here so Escape works.
                        .on_mouse_down(MouseButton::Left, {
                            let focus = floating.focus.clone();
                            move |_, window, cx| {
                                cx.stop_propagation();
                                if !focus.contains_focused(window, cx) {
                                    window.focus(&focus, cx);
                                }
                            }
                        })
                        .p(px(12.))
                        .child(content(window, cx)),
                );
                this.child(anchored_layer(
                    placement,
                    pop_in(surface, t, placement.origin()),
                ))
            })
    }
}
