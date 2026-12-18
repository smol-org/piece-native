use gpui::{
    AnyElement, App, Bounds, CursorStyle, Decorations, HitboxBehavior, IntoElement, MouseButton,
    Pixels, Point, RenderOnce, ResizeEdge, Size, Styled, Subscription, Window, canvas, div, point,
    prelude::*, px, relative,
};

use crate::{
    components::{FocusNext, FocusPrevious, toast::ToastLayer},
    names::{ROOT_APPEARANCE_ID, ROOT_CONTENT_ID, ROOT_FRAME_ID},
    theme::{ActiveTheme, FONT_FAMILY, TEXT_BASE, Theme, radius},
};

const SHADOW: Pixels = px(10.);

/// Wrap a window's whole content in this. It follows the system theme, draws the rounded
/// frame, shadow and resize edges of a client-decorated window, and hosts the toast stack.
#[derive(IntoElement)]
pub struct Root {
    child: AnyElement,
}

impl Root {
    pub fn new(child: impl IntoElement) -> Self {
        Self {
            child: child.into_any_element(),
        }
    }
}

fn resize_edge(pos: Point<Pixels>, inset: Pixels, size: Size<Pixels>) -> Option<ResizeEdge> {
    let (top, bottom) = (pos.y < inset, pos.y > size.height - inset);
    let (left, right) = (pos.x < inset, pos.x > size.width - inset);
    Some(match (top, bottom, left, right) {
        (true, _, true, _) => ResizeEdge::TopLeft,
        (true, _, _, true) => ResizeEdge::TopRight,
        (_, true, true, _) => ResizeEdge::BottomLeft,
        (_, true, _, true) => ResizeEdge::BottomRight,
        (true, ..) => ResizeEdge::Top,
        (_, true, ..) => ResizeEdge::Bottom,
        (_, _, true, _) => ResizeEdge::Left,
        (_, _, _, true) => ResizeEdge::Right,
        _ => return None,
    })
}

fn edge_cursor(edge: ResizeEdge) -> CursorStyle {
    match edge {
        ResizeEdge::Top | ResizeEdge::Bottom => CursorStyle::ResizeUpDown,
        ResizeEdge::Left | ResizeEdge::Right => CursorStyle::ResizeLeftRight,
        ResizeEdge::TopLeft | ResizeEdge::BottomRight => CursorStyle::ResizeUpLeftDownRight,
        ResizeEdge::TopRight | ResizeEdge::BottomLeft => CursorStyle::ResizeUpRightDownLeft,
    }
}

impl RenderOnce for Root {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        window.use_keyed_state(ROOT_APPEARANCE_ID, cx, |window, _| -> Subscription {
            window.observe_window_appearance(Theme::follow_system)
        });
        Theme::follow_system(window, cx);

        let decorations = window.window_decorations();
        let theme = cx.theme();
        let rounding = radius::LG;
        let content = div()
            .id(ROOT_CONTENT_ID)
            .relative()
            .size_full()
            .flex()
            .flex_col()
            .overflow_hidden()
            .bg(theme.colors.background)
            .text_color(theme.colors.foreground)
            .font_family(FONT_FAMILY)
            .text_size(TEXT_BASE)
            .line_height(relative(1.4))
            .cursor(CursorStyle::Arrow)
            .on_action(|_: &FocusNext, window, cx| window.focus_next(cx))
            .on_action(|_: &FocusPrevious, window, cx| window.focus_prev(cx))
            .child(self.child)
            .child(ToastLayer);

        match decorations {
            Decorations::Server => {
                window.set_client_inset(px(0.));
                content.into_any_element()
            }
            Decorations::Client { tiling } => {
                window.set_client_inset(SHADOW);
                let border = theme.floating_border();
                div()
                    .id(ROOT_FRAME_ID)
                    .size_full()
                    .bg(gpui::transparent_black())
                    .child(
                        canvas(
                            |_, window, _| {
                                window.insert_hitbox(
                                    Bounds::new(
                                        point(px(0.), px(0.)),
                                        window.window_bounds().get_bounds().size,
                                    ),
                                    HitboxBehavior::Normal,
                                )
                            },
                            |_, hitbox, window, _| {
                                let size = window.window_bounds().get_bounds().size;
                                if let Some(edge) =
                                    resize_edge(window.mouse_position(), SHADOW, size)
                                {
                                    window.set_cursor_style(edge_cursor(edge), &hitbox);
                                }
                            },
                        )
                        .size_full()
                        .absolute(),
                    )
                    .when(!tiling.top, |this| this.pt(SHADOW))
                    .when(!tiling.bottom, |this| this.pb(SHADOW))
                    .when(!tiling.left, |this| this.pl(SHADOW))
                    .when(!tiling.right, |this| this.pr(SHADOW))
                    .on_mouse_move(|_, window, _| window.refresh())
                    .on_mouse_down(MouseButton::Left, |event, window, _| {
                        let size = window.window_bounds().get_bounds().size;
                        if let Some(edge) = resize_edge(event.position, SHADOW, size) {
                            window.start_window_resize(edge);
                        }
                    })
                    .child(
                        content
                            .on_mouse_move(|_, _, cx| cx.stop_propagation())
                            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                            .when(!(tiling.top || tiling.left), |this| {
                                this.rounded_tl(rounding)
                            })
                            .when(!(tiling.top || tiling.right), |this| {
                                this.rounded_tr(rounding)
                            })
                            .when(!(tiling.bottom || tiling.left), |this| {
                                this.rounded_bl(rounding)
                            })
                            .when(!(tiling.bottom || tiling.right), |this| {
                                this.rounded_br(rounding)
                            })
                            .when(!tiling.is_tiled(), |this| {
                                this.border_1()
                                    .border_color(border)
                                    .shadow(vec![gpui::BoxShadow {
                                        color: gpui::black().opacity(0.35),
                                        offset: point(px(0.), px(2.)),
                                        blur_radius: SHADOW / 1.5,
                                        spread_radius: px(0.),
                                        inset: false,
                                    }])
                            }),
                    )
                    .into_any_element()
            }
        }
    }
}
