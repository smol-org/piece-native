use gpui::{
    AnyElement, App, Decorations, IntoElement, MouseButton, ParentElement, Pixels, Point,
    RenderOnce, SharedString, Styled, Window, WindowControlArea, div, prelude::*, px,
};
use smallvec::SmallVec;

use crate::{
    icon::{Icon, IconName},
    theme::{ActiveTheme, TEXT_BASE},
    util::h_flex,
};

pub const TITLE_BAR_HEIGHT: gpui::Pixels = px(38.);

/// How far the pointer travels with the button held before a press on the bar becomes a move.
const DRAG_THRESHOLD: f32 = 4.;

/// The window's own title bar: drag to move (after a few pixels, so clicks on its controls land), double click to maximize, right click for the
/// window menu, and minimize, maximize and close buttons where the system doesn't draw them.
#[derive(IntoElement)]
pub struct TitleBar {
    title: Option<SharedString>,
    children: SmallVec<[AnyElement; 2]>,
    center: Option<AnyElement>,
    preview: bool,
}

impl TitleBar {
    pub fn new() -> Self {
        Self {
            title: None,
            children: SmallVec::new(),
            center: None,
            preview: false,
        }
    }

    /// Something pinned to the middle of the window, like a search field, so it doesn't shift as
    /// the children change. It sits over the bar, so leave the children room for it.
    pub fn center(mut self, center: impl IntoElement) -> Self {
        self.center = Some(center.into_any_element());
        self
    }

    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Draws the bar without acting on the window: no drag, no window menu, and the window
    /// buttons do nothing. For showing one inside a page rather than at the top of a window.
    pub fn preview(mut self, preview: bool) -> Self {
        self.preview = preview;
        self
    }
}

impl Default for TitleBar {
    fn default() -> Self {
        Self::new()
    }
}

impl ParentElement for TitleBar {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

fn control(
    id: &'static str,
    icon: IconName,
    label: &'static str,
    area: WindowControlArea,
    danger: bool,
    live: bool,
    cx: &App,
) -> impl IntoElement {
    let theme = cx.theme();
    let (hover, muted) = (theme.hover(), theme.muted());
    let (danger_bg, on_danger) = (theme.colors.danger, theme.colors.danger_foreground);
    div()
        .id(id)
        .size(px(26.))
        .flex()
        .items_center()
        .justify_center()
        .rounded_full()
        .text_color(muted)
        .cursor_pointer()
        .map(|this| {
            if danger {
                this.hover(move |style| style.bg(danger_bg).text_color(on_danger))
            } else {
                this.hover(move |style| style.bg(hover))
            }
        })
        .role(gpui::accesskit::Role::Button)
        .aria_label(label)
        .when(live, |this| {
            this.window_control_area(area)
                // Mouse down shouldn't start a window drag from the bar behind.
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .on_click(move |_, window, cx| {
                    cx.stop_propagation();
                    match area {
                        WindowControlArea::Min => window.minimize_window(),
                        WindowControlArea::Max => window.zoom_window(),
                        WindowControlArea::Close => window.remove_window(),
                        WindowControlArea::Drag => {}
                    }
                })
        })
        .child(Icon::new(icon).size(px(14.)))
}

impl RenderOnce for TitleBar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        // A compositor move grabs the pointer, so starting one on mouse down would swallow clicks
        // on controls in the bar. The move waits until the pointer actually travels.
        let live = !self.preview;
        let press = live
            .then(|| window.use_keyed_state("title-bar-press", cx, |_, _| None::<Point<Pixels>>));

        let theme = cx.theme();
        // A preview shows the buttons wherever the real bar could, whatever this window does.
        let client_side =
            !live || matches!(window.window_decorations(), Decorations::Client { .. });
        let maximized = live && window.is_maximized();
        // macOS keeps its own traffic lights on the left.
        let leading = if cfg!(target_os = "macos") {
            px(78.)
        } else {
            px(12.)
        };

        h_flex()
            .id("title-bar")
            .h(TITLE_BAR_HEIGHT)
            .w_full()
            .flex_none()
            .pl(leading)
            .pr(px(8.))
            .gap(px(10.))
            .border_b_1()
            .border_color(theme.colors.border)
            .bg(theme.colors.content1)
            .text_size(TEXT_BASE)
            .text_color(theme.colors.foreground)
            .when_some(press, |this, press| {
                let (down, moved, up) = (press.clone(), press.clone(), press);
                this.window_control_area(WindowControlArea::Drag)
                    .on_mouse_down(MouseButton::Left, move |event, _, cx| {
                        let at = (event.click_count == 1).then_some(event.position);
                        down.update(cx, |press, _| *press = at);
                    })
                    .on_mouse_move(move |event, window, cx| {
                        let Some(start) = *moved.read(cx) else {
                            return;
                        };
                        if event.pressed_button != Some(MouseButton::Left) {
                            moved.update(cx, |press, _| *press = None);
                            return;
                        }
                        let delta = event.position - start;
                        if f32::from(delta.x).hypot(f32::from(delta.y)) >= DRAG_THRESHOLD {
                            moved.update(cx, |press, _| *press = None);
                            window.start_window_move();
                        }
                    })
                    .on_mouse_up(MouseButton::Left, move |_, _, cx| {
                        up.update(cx, |press, _| *press = None);
                    })
                    .on_click(|event, window, _| {
                        if event.click_count() == 2 {
                            window.zoom_window();
                        }
                    })
                    .on_mouse_down(MouseButton::Right, |event, window, _| {
                        window.show_window_menu(event.position)
                    })
            })
            .children(
                self.title
                    .map(|title| div().font_weight(gpui::FontWeight::MEDIUM).child(title)),
            )
            .child(
                h_flex()
                    .flex_1()
                    .h_full()
                    .gap(px(8.))
                    .children(self.children),
            )
            // A layer without handlers lets clicks and drags through to the bar.
            .when_some(self.center, |this, center| {
                this.child(
                    h_flex()
                        .absolute()
                        .top_0()
                        .left_0()
                        .size_full()
                        .justify_center()
                        .child(center),
                )
            })
            .when(client_side && !cfg!(target_os = "macos"), |this| {
                this.child(
                    h_flex()
                        .gap(px(6.))
                        .child(control(
                            "minimize",
                            IconName::WindowMinimize,
                            "Minimize",
                            WindowControlArea::Min,
                            false,
                            live,
                            cx,
                        ))
                        .child(control(
                            "maximize",
                            if maximized {
                                IconName::Fullscreen
                            } else {
                                IconName::WindowMaximize
                            },
                            if maximized { "Restore" } else { "Maximize" },
                            WindowControlArea::Max,
                            false,
                            live,
                            cx,
                        ))
                        .child(control(
                            "close",
                            IconName::Close,
                            "Close",
                            WindowControlArea::Close,
                            true,
                            live,
                            cx,
                        )),
                )
            })
    }
}
