use std::{rc::Rc, time::Duration};

use gpui::{
    Anchor, Animation, AnimationExt, AnyElement, AnyView, App, Context, ElementId, IntoElement,
    Render, RenderOnce, SharedString, Styled, Window, anchored, deferred, div, point, prelude::*,
    px, relative,
};

use crate::{
    components::{floating_surface, pop_in, presence, top_origin},
    motion::{child_id, duration, ease},
    theme::{ActiveTheme, TEXT_SM},
};

type ContentBuilder = Rc<dyn Fn(&mut Window, &mut App) -> AnyElement>;

enum Body {
    Text {
        text: SharedString,
        shortcut: Option<SharedString>,
    },
    Rich(ContentBuilder),
}

/// The view gpui's `.tooltip()` expects, shown at the pointer. Use `Tooltip::text("Save")` as
/// the builder, or `Tooltip::rich` for any content. For a tooltip on a fixed side of its
/// element, wrap the element in `AnchoredTooltip`.
pub struct Tooltip {
    body: Body,
}

impl Tooltip {
    pub fn text(text: impl Into<SharedString>) -> impl Fn(&mut Window, &mut App) -> AnyView {
        let text = text.into();
        move |_, cx| {
            cx.new(|_| Tooltip {
                body: Body::Text {
                    text: text.clone(),
                    shortcut: None,
                },
            })
            .into()
        }
    }

    pub fn with_shortcut(
        text: impl Into<SharedString>,
        shortcut: impl Into<SharedString>,
    ) -> impl Fn(&mut Window, &mut App) -> AnyView {
        let (text, shortcut) = (text.into(), shortcut.into());
        move |_, cx| {
            cx.new(|_| Tooltip {
                body: Body::Text {
                    text: text.clone(),
                    shortcut: Some(shortcut.clone()),
                },
            })
            .into()
        }
    }

    /// Any content, like a title over a description or a small preview.
    pub fn rich<E: IntoElement>(
        build: impl Fn(&mut Window, &mut App) -> E + 'static,
    ) -> impl Fn(&mut Window, &mut App) -> AnyView {
        let build: ContentBuilder = Rc::new(move |window, cx| build(window, cx).into_any_element());
        move |_, cx| {
            cx.new(|_| Tooltip {
                body: Body::Rich(build.clone()),
            })
            .into()
        }
    }
}

/// The bubble itself, shared by both kinds of tooltip.
fn bubble(body: &Body, window: &mut Window, cx: &mut App) -> gpui::Stateful<gpui::Div> {
    let muted = cx.theme().muted();
    let surface = floating_surface(cx)
        .id("tooltip")
        .role(gpui::accesskit::Role::Tooltip)
        .rounded(crate::theme::radius::MD)
        .text_size(TEXT_SM);
    match body {
        Body::Text { text, shortcut } => surface
            .px(px(8.))
            .py(px(4.))
            .flex()
            .gap(px(8.))
            .child(text.clone())
            .children(
                shortcut
                    .clone()
                    .map(|shortcut| div().text_color(muted).child(shortcut)),
            ),
        Body::Rich(build) => surface.max_w(px(280.)).p(px(10.)).child(build(window, cx)),
    }
}

impl Render for Tooltip {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // Leaves room around the bubble so gpui doesn't place it touching the pointer.
        div()
            .pl(px(8.))
            .pt(px(10.))
            .child(bubble(&self.body, window, cx).with_animation(
                "tooltip-in",
                Animation::new(duration::POPOVER_FADE).with_easing(ease::out_quint),
                |surface, t| pop_in(surface, t, top_origin()),
            ))
    }
}

pub(crate) const SHOW_DELAY: Duration = Duration::from_millis(500);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TooltipPlacement {
    #[default]
    Top,
    Bottom,
    Left,
    Right,
}

impl TooltipPlacement {
    fn anchor(self) -> Anchor {
        match self {
            TooltipPlacement::Top => Anchor::BottomCenter,
            TooltipPlacement::Bottom => Anchor::TopCenter,
            TooltipPlacement::Left => Anchor::RightCenter,
            TooltipPlacement::Right => Anchor::LeftCenter,
        }
    }

    // Where the bubble grows from, as a fraction of its own size.
    fn origin(self) -> gpui::Point<f32> {
        match self {
            TooltipPlacement::Top => point(0.5, 1.),
            TooltipPlacement::Bottom => point(0.5, 0.),
            TooltipPlacement::Left => point(1., 0.5),
            TooltipPlacement::Right => point(0., 0.5),
        }
    }
}

#[derive(Default)]
struct HoverState {
    hovered: bool,
    shown: bool,
    // Bumped on every hover change, so a delay that finishes after the pointer left does nothing.
    generation: u64,
}

/// A tooltip on a fixed side of its child, centered on it, after the usual hover delay.
#[derive(IntoElement)]
pub struct AnchoredTooltip {
    id: ElementId,
    child: AnyElement,
    body: Body,
    placement: TooltipPlacement,
}

impl AnchoredTooltip {
    pub fn new(
        id: impl Into<ElementId>,
        child: impl IntoElement,
        text: impl Into<SharedString>,
    ) -> Self {
        Self {
            id: id.into(),
            child: child.into_any_element(),
            body: Body::Text {
                text: text.into(),
                shortcut: None,
            },
            placement: TooltipPlacement::Top,
        }
    }

    /// Any content in place of the text.
    pub fn rich<E: IntoElement>(
        id: impl Into<ElementId>,
        child: impl IntoElement,
        build: impl Fn(&mut Window, &mut App) -> E + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            child: child.into_any_element(),
            body: Body::Rich(Rc::new(move |window, cx| {
                build(window, cx).into_any_element()
            })),
            placement: TooltipPlacement::Top,
        }
    }

    pub fn shortcut(mut self, shortcut: impl Into<SharedString>) -> Self {
        if let Body::Text { shortcut: slot, .. } = &mut self.body {
            *slot = Some(shortcut.into());
        }
        self
    }

    pub fn placement(mut self, placement: TooltipPlacement) -> Self {
        self.placement = placement;
        self
    }
}

impl RenderOnce for AnchoredTooltip {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = window.use_keyed_state(child_id(&self.id, "hover"), cx, |_, _| {
            HoverState::default()
        });
        let shown = presence(
            child_id(&self.id, "presence"),
            state.read(cx).shown,
            window,
            cx,
        );
        let placement = self.placement;
        let gap = px(6.);
        let holder = div().absolute().size_0();
        let (holder, offset) = match placement {
            TooltipPlacement::Top => (holder.top_0().left(relative(0.5)), point(px(0.), -gap)),
            TooltipPlacement::Bottom => (holder.bottom_0().left(relative(0.5)), point(px(0.), gap)),
            TooltipPlacement::Left => (holder.left_0().top(relative(0.5)), point(-gap, px(0.))),
            TooltipPlacement::Right => (holder.right_0().top(relative(0.5)), point(gap, px(0.))),
        };
        let layer = shown.map(|t| {
            holder.child(
                deferred(
                    anchored()
                        .anchor(placement.anchor())
                        .offset(offset)
                        .snap_to_window_with_margin(px(8.))
                        .child(pop_in(
                            bubble(&self.body, window, cx),
                            t,
                            placement.origin(),
                        )),
                )
                .with_priority(3),
            )
        });

        div()
            .id(self.id.clone())
            .relative()
            .flex_none()
            .on_hover(move |hovered, _, cx| {
                let hovered = *hovered;
                let generation = state.update(cx, |state, cx| {
                    state.hovered = hovered;
                    state.generation += 1;
                    if !hovered {
                        state.shown = false;
                    }
                    cx.notify();
                    state.generation
                });
                if hovered {
                    let state = state.clone();
                    cx.spawn(async move |cx| {
                        cx.background_executor().timer(SHOW_DELAY).await;
                        cx.update(|cx| {
                            state.update(cx, |state, cx| {
                                if state.hovered && state.generation == generation {
                                    state.shown = true;
                                    cx.notify();
                                }
                            })
                        });
                    })
                    .detach();
                }
            })
            .child(self.child)
            .children(layer)
    }
}
