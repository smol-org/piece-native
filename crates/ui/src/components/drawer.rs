use std::rc::Rc;

use gpui::{
    AnyElement, App, ElementId, FocusHandle, IntoElement, MouseButton, ParentElement, Pixels,
    RenderOnce, SharedString, Styled, Window, anchored, deferred, div, point, prelude::*, px,
};
use smallvec::SmallVec;

use crate::{
    components::{Button, Dismiss, FocusNext, FocusPrevious, MODAL_CONTEXT, cycle_focus_within},
    icon::IconName,
    motion::{self, child_id, duration, ease},
    theme::{ActiveTheme, Size as ControlSize, TEXT_BASE, TEXT_LG, TEXT_SM, radius},
    util::{h_flex, v_flex},
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DrawerPlacement {
    Left,
    #[default]
    Right,
    Top,
    Bottom,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DrawerSize {
    Sm,
    #[default]
    Md,
    Lg,
    Xl,
    /// The whole window.
    Full,
}

impl DrawerSize {
    /// Width for a side drawer, height for a top or bottom one. `None` fills the window.
    fn extent(self) -> Option<Pixels> {
        match self {
            DrawerSize::Sm => Some(px(320.)),
            DrawerSize::Md => Some(px(384.)),
            DrawerSize::Lg => Some(px(448.)),
            DrawerSize::Xl => Some(px(512.)),
            DrawerSize::Full => None,
        }
    }
}

type CloseHandler = Rc<dyn Fn(&mut Window, &mut App)>;

/// A panel that slides in from an edge over a dimmed window. Controlled like `Modal`: render
/// it with `open` and close it in `on_close`, which Escape, the close button and a click
/// outside all call.
#[derive(IntoElement)]
pub struct Drawer {
    id: ElementId,
    open: bool,
    title: Option<SharedString>,
    description: Option<SharedString>,
    footer: Option<AnyElement>,
    children: SmallVec<[AnyElement; 2]>,
    placement: DrawerPlacement,
    size: DrawerSize,
    dismissable: bool,
    on_close: Option<CloseHandler>,
}

struct DrawerFocus {
    handle: FocusHandle,
    was_open: bool,
    previous: Option<FocusHandle>,
}

impl Drawer {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            open: false,
            title: None,
            description: None,
            footer: None,
            children: SmallVec::new(),
            placement: DrawerPlacement::Right,
            size: DrawerSize::Md,
            dismissable: true,
            on_close: None,
        }
    }

    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn footer(mut self, footer: impl IntoElement) -> Self {
        self.footer = Some(footer.into_any_element());
        self
    }

    pub fn placement(mut self, placement: DrawerPlacement) -> Self {
        self.placement = placement;
        self
    }

    pub fn size(mut self, size: DrawerSize) -> Self {
        self.size = size;
        self
    }

    /// Whether Escape and clicking outside close it. The close button always does.
    pub fn dismissable(mut self, dismissable: bool) -> Self {
        self.dismissable = dismissable;
        self
    }

    pub fn on_close(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_close = Some(Rc::new(handler));
        self
    }
}

impl ParentElement for Drawer {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Drawer {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let focus = window.use_keyed_state(child_id(&self.id, "focus"), cx, |_, cx| DrawerFocus {
            handle: cx.focus_handle(),
            was_open: false,
            previous: None,
        });
        // Take focus when it opens and hand it back when it closes.
        let (handle, opened, closed, previous) = focus.update(cx, |state, _| {
            let opened = self.open && !state.was_open;
            let closed = !self.open && state.was_open;
            state.was_open = self.open;
            (state.handle.clone(), opened, closed, state.previous.clone())
        });
        if opened {
            let current = window.focused(cx);
            focus.update(cx, |state, _| state.previous = current);
            window.focus(&handle, cx);
        } else if closed && let Some(previous) = previous {
            window.focus(&previous, cx);
        }

        let t = motion::tween_in_out(
            child_id(&self.id, "presence"),
            self.open,
            window,
            cx,
            (duration::ENTER, ease::out_cubic),
            (duration::EXIT, ease::in_cubic),
        );
        if !self.open && t <= 0.001 {
            return div().into_any_element();
        }

        let theme = cx.theme();
        let viewport = window.viewport_size();
        let (scrim, panel_bg, border, foreground, muted) = (
            theme.scrim(),
            theme.colors.content1,
            theme.floating_border(),
            theme.colors.foreground,
            theme.muted(),
        );
        let (escape_close, scrim_close, button_close) = (
            self.on_close.clone(),
            self.on_close.clone(),
            self.on_close.clone(),
        );
        let dismissable = self.dismissable;
        let placement = self.placement;
        let extent = self.size.extent();
        let full = extent.is_none();
        let sideways = matches!(placement, DrawerPlacement::Left | DrawerPlacement::Right);
        let travel = extent.unwrap_or(if sideways {
            viewport.width
        } else {
            viewport.height
        });
        let slide = travel * (1. - t);
        let offset = match placement {
            DrawerPlacement::Left => point(-slide, px(0.)),
            DrawerPlacement::Right => point(slide, px(0.)),
            DrawerPlacement::Top => point(px(0.), -slide),
            DrawerPlacement::Bottom => point(px(0.), slide),
        };

        let panel = v_flex()
            .id(child_id(&self.id, "panel"))
            .track_focus(&handle)
            .key_context(MODAL_CONTEXT)
            .map(|this| {
                if sideways {
                    this.h_full().w(travel.min(viewport.width))
                } else {
                    this.w_full().h(travel.min(viewport.height))
                }
            })
            .bg(panel_bg)
            .border_color(border)
            .shadow_xl()
            .text_size(TEXT_BASE)
            .text_color(foreground)
            .map(|this| match (placement, full) {
                (_, true) => this,
                (DrawerPlacement::Left, _) => this.border_r_1().rounded_r(radius::XL),
                (DrawerPlacement::Right, _) => this.border_l_1().rounded_l(radius::XL),
                (DrawerPlacement::Top, _) => this.border_b_1().rounded_b(radius::XL),
                (DrawerPlacement::Bottom, _) => this.border_t_1().rounded_t(radius::XL),
            })
            .role(gpui::accesskit::Role::Dialog)
            .when_some(self.title.clone(), |this, title| this.aria_label(title))
            .on_mouse_down(MouseButton::Left, {
                let handle = handle.clone();
                move |_, window, cx| {
                    cx.stop_propagation();
                    // A field inside blurs on a click elsewhere; keep focus here so Escape works.
                    // Prevented means the press already gave focus to something, like a menu
                    // that isn't drawn yet.
                    if !window.default_prevented() && !handle.contains_focused(window, cx) {
                        window.focus(&handle, cx);
                    }
                }
            })
            .on_action(move |_: &Dismiss, window, cx| {
                if dismissable && let Some(on_close) = escape_close.as_ref() {
                    on_close(window, cx);
                }
            })
            .on_action({
                let handle = handle.clone();
                move |_: &FocusNext, window, cx| cycle_focus_within(&handle, true, window, cx)
            })
            .on_action({
                let handle = handle.clone();
                move |_: &FocusPrevious, window, cx| cycle_focus_within(&handle, false, window, cx)
            })
            .layer_translate(offset)
            .child(
                h_flex()
                    .items_start()
                    .gap(px(12.))
                    .px(px(20.))
                    .pt(px(18.))
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w(px(0.))
                            .gap(px(4.))
                            .children(self.title.map(|title| {
                                div()
                                    .text_size(TEXT_LG)
                                    .font_weight(gpui::FontWeight::SEMIBOLD)
                                    .child(title)
                            }))
                            .children(self.description.map(|description| {
                                div()
                                    .text_size(TEXT_SM)
                                    .text_color(muted)
                                    .child(description)
                            })),
                    )
                    .child(
                        Button::icon_only(child_id(&self.id, "close"), IconName::Close, "Close")
                            .size(ControlSize::Sm)
                            .on_click(move |_, window, cx| {
                                if let Some(on_close) = button_close.as_ref() {
                                    on_close(window, cx);
                                }
                            }),
                    ),
            )
            .child(
                v_flex()
                    .id(child_id(&self.id, "body"))
                    .flex_1()
                    .min_h(px(0.))
                    .overflow_y_scroll()
                    .gap(px(12.))
                    .px(px(20.))
                    .py(px(16.))
                    .children(self.children),
            )
            .children(self.footer.map(|footer| {
                h_flex()
                    .justify_end()
                    .gap(px(8.))
                    .px(px(20.))
                    .pb(px(18.))
                    .child(footer)
            }));

        deferred(
            anchored().position(point(px(0.), px(0.))).child(
                div()
                    .id(child_id(&self.id, "scrim"))
                    .w(viewport.width)
                    .h(viewport.height)
                    .flex()
                    .map(|this| match placement {
                        DrawerPlacement::Left => this.flex_row().justify_start(),
                        DrawerPlacement::Right => this.flex_row().justify_end(),
                        DrawerPlacement::Top => this.flex_col().justify_start(),
                        DrawerPlacement::Bottom => this.flex_col().justify_end(),
                    })
                    .bg(scrim.opacity(scrim.a * t))
                    .occlude()
                    .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                        if dismissable && let Some(on_close) = scrim_close.as_ref() {
                            on_close(window, cx);
                        }
                    })
                    .child(panel),
            ),
        )
        .with_priority(2)
        .into_any_element()
    }
}
