use std::rc::{Rc, Weak};

use gpui::{
    Anchor, AnyElement, AnyWindowHandle, App, Bounds, ElementId, Entity, FocusHandle, Global,
    IntoElement, KeyDownEvent, MouseButton, Pixels, Point, RenderOnce, Styled, Window, anchored,
    deferred, div, point, prelude::*, px,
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

/// The floating surfaces on screen, in the order they opened. One opened from inside another
/// (a Select in a Popover) sits outside the outer surface's bounds, so the outer one asks this
/// before it treats a click as outside.
#[derive(Default)]
struct OpenLayers(Vec<OpenLayer>);

struct OpenLayer {
    window: AnyWindowHandle,
    bounds: Weak<std::cell::Cell<Option<Bounds<Pixels>>>>,
}

impl Global for OpenLayers {}

/// Keeps the surface measured into `surface` in the open list while `shown`. Call it from render.
pub(crate) fn track_layer(surface: &BoundsCell, shown: bool, window: &Window, cx: &mut App) {
    let layers = &mut cx.default_global::<OpenLayers>().0;
    // A surface whose component stopped rendering while open drops its state, and with it the cell.
    layers.retain(|layer| layer.bounds.strong_count() > 0);
    let at = layers
        .iter()
        .position(|layer| layer.bounds.as_ptr() == Rc::as_ptr(surface));
    match (shown, at) {
        (true, None) => layers.push(OpenLayer {
            window: window.window_handle(),
            bounds: Rc::downgrade(surface),
        }),
        (false, Some(at)) => {
            layers.remove(at);
        }
        _ => {}
    }
}

/// Whether `position` lands on a surface that opened after `surface`, so sits on top of it.
pub(crate) fn in_layer_above(
    surface: &BoundsCell,
    position: Point<Pixels>,
    window: &Window,
    cx: &App,
) -> bool {
    let Some(layers) = cx.try_global::<OpenLayers>() else {
        return false;
    };
    let handle = window.window_handle();
    layers
        .0
        .iter()
        .skip_while(|layer| layer.bounds.as_ptr() != Rc::as_ptr(surface))
        .skip(1)
        .filter(|layer| layer.window == handle)
        .filter_map(|layer| layer.bounds.upgrade())
        .any(|cell| cell.get().is_some_and(|bounds| bounds.contains(&position)))
}

/// The open flag, focus, and trigger and surface positions every trigger-and-surface component
/// keeps.
#[derive(Clone)]
pub(crate) struct Floating {
    pub open: Entity<bool>,
    pub focus: FocusHandle,
    pub trigger: BoundsCell,
    pub surface: BoundsCell,
    /// What had focus before it opened, which gets it back from `close`.
    previous: Entity<Option<FocusHandle>>,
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
        let surface = window
            .use_keyed_state(child_id(id, "surface-bounds"), cx, |_, _| {
                BoundsCell::default()
            })
            .read(cx)
            .clone();
        let previous = window.use_keyed_state(child_id(id, "previous-focus"), cx, |_, _| None);
        Self {
            open,
            focus,
            trigger,
            surface,
            previous,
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
            if !self.focus.contains_focused(window, cx) {
                let current = window.focused(cx);
                self.previous.update(cx, |previous, _| *previous = current);
            }
            window.focus(&self.focus, cx);
        }
    }

    /// Closes and gives focus back, for Escape and picking an item. An outside click only closes,
    /// since the click decides where focus goes.
    pub fn close(&self, window: &mut Window, cx: &mut App) {
        self.set_open(false, window, cx);
        if let Some(previous) = self.previous.update(cx, |previous, _| previous.take()) {
            window.focus(&previous, cx);
        }
    }

    pub fn toggle(&self, window: &mut Window, cx: &mut App) {
        let open = !self.is_open(cx);
        self.set_open(open, window, cx);
    }

    /// Toggles on a press or Enter and Space, for a wrapper around both a trigger from the app and
    /// the surface.
    pub fn toggle_from_trigger<E: InteractiveElement>(&self, element: E) -> E {
        let (mouse, key) = (self.clone(), self.clone());
        element
            .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                mouse.toggle(window, cx);
                if mouse.is_open(cx) {
                    // Or a focusable parent, like a modal's panel, takes focus from the surface.
                    window.prevent_default();
                }
            })
            .on_key_down(move |event: &KeyDownEvent, window, cx| {
                let stroke = &event.keystroke;
                let activates = matches!(stroke.key.as_str(), "enter" | "space")
                    && !stroke.modifiers.modified();
                // Keys pressed inside the surface pass through here too.
                if !activates || key.focus.contains_focused(window, cx) {
                    return;
                }
                cx.stop_propagation();
                if !event.is_held {
                    key.toggle(window, cx);
                }
            })
    }

    /// For a trigger that takes focus itself. gpui focuses a pressed element after its own
    /// listeners ran, which would take focus back from the surface that just opened.
    pub fn keep_focus_after_press(&self, trigger: &FocusHandle, window: &mut Window, cx: &mut App) {
        window.prevent_default();
        if !self.is_open(cx) {
            window.focus(trigger, cx);
        }
    }

    pub fn trigger_bounds(&self) -> Option<Bounds<Pixels>> {
        self.trigger.get()
    }

    /// Closes on a click outside the surface, unless it lands on the trigger, which toggles by
    /// itself, or on a surface opened from inside this one. `element` must be the surface itself,
    /// since this also measures it.
    pub fn close_on_outside_click<E: InteractiveElement + ParentElement>(&self, element: E) -> E {
        let this = self.clone();
        element
            .child(measure(self.surface.clone()))
            .on_mouse_down_out(move |event, window, cx| {
                if !this.is_click_inside(event.position, window, cx) {
                    this.set_open(false, window, cx);
                }
            })
    }

    /// Whether a press at `position` belongs to this surface even though it's outside it.
    pub fn is_click_inside(&self, position: Point<Pixels>, window: &Window, cx: &App) -> bool {
        self.trigger_bounds()
            .is_some_and(|bounds| bounds.contains(&position))
            || in_layer_above(&self.surface, position, window, cx)
    }

    /// Keeps the surface in the open list while it renders, fading out included. Call it from
    /// render every frame.
    pub fn track_surface(&self, shown: bool, window: &Window, cx: &mut App) {
        track_layer(&self.surface, shown, window, cx);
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
        floating.track_surface(shown.is_some(), window, cx);
        let placement = self.placement;

        floating
            .toggle_from_trigger(div().id(self.id.clone()))
            .relative()
            .flex_none()
            .child(floating.measure_trigger())
            .children(self.trigger)
            .when_some(shown.zip(self.content), |this, (t, content)| {
                let close = floating.clone();
                let surface = floating.close_on_outside_click(
                    floating_surface(cx)
                        .id(child_id(&self.id, "surface"))
                        .role(gpui::accesskit::Role::Dialog)
                        .occlude()
                        .track_focus(&floating.focus)
                        .key_context(MENU_CONTEXT)
                        .on_action(move |_: &Dismiss, window, cx| close.close(window, cx))
                        // Clicks inside shouldn't reach the trigger behind the layer. A field
                        // inside blurs on a click elsewhere; keep focus here so Escape works.
                        .on_mouse_down(MouseButton::Left, {
                            let focus = floating.focus.clone();
                            move |_, window, cx| {
                                cx.stop_propagation();
                                // Prevented means the press already gave focus to something, like a menu
                                // that isn't drawn yet.
                                if !window.default_prevented()
                                    && !focus.contains_focused(window, cx)
                                {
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
