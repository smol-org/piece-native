use gpui::{
    App, Bounds, Context, ElementId, Empty, Entity, IntoElement, ListState, Pixels, Render,
    RenderOnce, ScrollHandle, Styled, Window, div, point, prelude::*, px,
};

use crate::{
    motion::{child_id, duration, ease, tween},
    theme::ActiveTheme,
};

const WIDTH: Pixels = px(10.);
const MIN_THUMB: Pixels = px(28.);

/// A thin vertical scrollbar that shows while the pointer is over the scroll area. Put it next to
/// the scrolling element in a `relative` parent of the same size, and give both the same handle.
#[derive(IntoElement)]
pub struct Scrollbar {
    id: ElementId,
    handle: ScrollSource,
}

/// What a `Scrollbar` moves: a `div` with `track_scroll`, or a `list`.
#[derive(Clone)]
pub enum ScrollSource {
    Div(ScrollHandle),
    List(ListState),
}

impl From<&ScrollHandle> for ScrollSource {
    fn from(handle: &ScrollHandle) -> Self {
        Self::Div(handle.clone())
    }
}

impl From<&ListState> for ScrollSource {
    fn from(state: &ListState) -> Self {
        Self::List(state.clone())
    }
}

impl ScrollSource {
    fn viewport(&self) -> Bounds<Pixels> {
        match self {
            Self::Div(handle) => handle.bounds(),
            Self::List(state) => state.viewport_bounds(),
        }
    }

    /// How far it has scrolled, and how far it can.
    fn position(&self) -> (Pixels, Pixels) {
        let (offset, max) = match self {
            Self::Div(handle) => (handle.offset().y, handle.max_offset().y),
            Self::List(state) => (
                state.scroll_px_offset_for_scrollbar().y,
                state.max_offset_for_scrollbar().y,
            ),
        };
        (-offset, max)
    }

    fn scroll_to(&self, y: Pixels) {
        match self {
            Self::Div(handle) => handle.set_offset(point(handle.offset().x, -y)),
            Self::List(state) => state.set_offset_from_scrollbar(point(px(0.), -y)),
        }
    }
}

/// The thumb's length and its distance from the top, or nothing when everything fits.
fn thumb(track: Pixels, scrolled: Pixels, max: Pixels) -> Option<(Pixels, Pixels)> {
    if max <= px(0.5) || track <= MIN_THUMB {
        return None;
    }
    let length = (track * (track / (track + max))).max(MIN_THUMB);
    let progress = (scrolled / max).clamp(0., 1.);
    Some((length, (track - length) * progress))
}

#[derive(Clone)]
struct ThumbDrag(ElementId);

struct DragPreview;

impl Render for DragPreview {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        Empty
    }
}

impl Scrollbar {
    pub fn new(id: impl Into<ElementId>, handle: impl Into<ScrollSource>) -> Self {
        Self {
            id: id.into(),
            handle: handle.into(),
        }
    }
}

impl RenderOnce for Scrollbar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let hovered: Entity<bool> =
            window.use_keyed_state(child_id(&self.id, "hovered"), cx, |_, _| false);
        // Where on the thumb a drag took hold, so it doesn't jump to the pointer.
        let grip: Entity<Pixels> =
            window.use_keyed_state(child_id(&self.id, "grip"), cx, |_, _| px(0.));

        let track = self.handle.viewport().size.height;
        let (scrolled, max) = self.handle.position();
        let thumb = thumb(track, scrolled, max);
        let dragging = cx.has_active_drag();
        let shown = tween(
            child_id(&self.id, "fade"),
            if *hovered.read(cx) || dragging {
                1.
            } else {
                0.
            },
            duration::HOVER,
            ease::linear,
            window,
            cx,
        );

        let color = cx.theme().colors.foreground;
        let id = self.id.clone();
        div()
            .id(self.id.clone())
            .absolute()
            .inset_0()
            .on_hover(move |over, _, cx| {
                hovered.update(cx, |hovered, cx| {
                    *hovered = *over;
                    cx.notify();
                })
            })
            .children(thumb.map(|(length, top)| {
                let (down, held) = (grip.clone(), grip);
                let (from, source) = (self.handle.clone(), self.handle);
                div()
                    .id(child_id(&id, "thumb"))
                    .group("scrollbar-thumb")
                    .absolute()
                    .right_0()
                    .top(top)
                    .h(length)
                    .w(WIDTH)
                    .px(px(3.))
                    .py(px(2.))
                    .opacity(shown)
                    .occlude()
                    .child(
                        div()
                            .size_full()
                            .rounded_full()
                            .bg(color.opacity(0.22))
                            .group_hover("scrollbar-thumb", move |style| {
                                style.bg(color.opacity(0.4))
                            }),
                    )
                    .on_mouse_down(gpui::MouseButton::Left, move |event, _, cx| {
                        let at = event.position.y - from.viewport().top() - top;
                        down.update(cx, |grip, _| *grip = at);
                    })
                    .on_drag(ThumbDrag(id.clone()), |_, _, _, cx| cx.new(|_| DragPreview))
                    .on_drag_move::<ThumbDrag>(move |event, window, cx| {
                        if event.drag(cx).0 != id {
                            return;
                        }
                        let viewport = source.viewport();
                        let room = viewport.size.height - length;
                        let at = event.event.position.y - viewport.top() - *held.read(cx);
                        let (_, max) = source.position();
                        source.scroll_to(max * (at / room).clamp(0., 1.));
                        window.refresh();
                    })
            }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn thumb_follows_the_scroll() {
        assert_eq!(thumb(px(100.), px(0.), px(0.)), None);
        assert_eq!(thumb(px(100.), px(0.), px(100.)), Some((px(50.), px(0.))));
        assert_eq!(
            thumb(px(100.), px(100.), px(100.)),
            Some((px(50.), px(50.)))
        );
        // A long page keeps a thumb big enough to grab, and it still reaches the end.
        assert_eq!(
            thumb(px(100.), px(10000.), px(10000.)),
            Some((MIN_THUMB, px(72.)))
        );
    }
}
