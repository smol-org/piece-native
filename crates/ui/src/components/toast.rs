use std::{
    rc::Rc,
    time::{Duration, Instant},
};

use gpui::{
    App, Global, IntoElement, RenderOnce, SharedString, Styled, Task, Window, div, point,
    prelude::*, px,
};

use crate::{
    components::{Button, Spinner, alert::status_icon},
    icon::{Icon, IconName},
    motion::{duration, ease},
    theme::{ActiveTheme, BLUR, Color, Size, TEXT_BASE, TEXT_SM, Variant, radius},
    util::{h_flex, v_flex},
};

type ActionHandler = Rc<dyn Fn(&mut Window, &mut App)>;

#[derive(Clone)]
pub struct Toast {
    title: SharedString,
    description: Option<SharedString>,
    color: Color,
    duration: Option<Duration>,
    loading: bool,
    action: Option<(SharedString, ActionHandler)>,
}

impl Toast {
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            description: None,
            color: Color::Default,
            duration: Some(Duration::from_secs(4)),
            loading: false,
            action: None,
        }
    }

    /// A spinner in place of the icon, staying until `update_toast` swaps it for the result.
    pub fn loading(title: impl Into<SharedString>) -> Self {
        Self {
            loading: true,
            duration: None,
            ..Self::new(title)
        }
    }

    pub fn success(title: impl Into<SharedString>) -> Self {
        Self::new(title).color(Color::Success)
    }

    pub fn warning(title: impl Into<SharedString>) -> Self {
        Self::new(title).color(Color::Warning)
    }

    pub fn danger(title: impl Into<SharedString>) -> Self {
        Self::new(title).color(Color::Danger)
    }

    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn color(mut self, color: Color) -> Self {
        self.color = color;
        self
    }

    /// How long it stays. `None` keeps it until dismissed.
    pub fn duration(mut self, duration: Option<Duration>) -> Self {
        self.duration = duration;
        self
    }

    /// A button like "Undo". Pressing it runs `handler` and dismisses the toast.
    pub fn action(
        mut self,
        label: impl Into<SharedString>,
        handler: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        self.action = Some((label.into(), Rc::new(handler)));
        self
    }
}

struct Entry {
    id: u64,
    // Bumped when `update_toast` swaps the content, so the old auto-dismiss timer lets go.
    version: u64,
    toast: Toast,
    shown_at: Instant,
    closing_at: Option<Instant>,
}

#[derive(Default)]
struct Toasts {
    entries: Vec<Entry>,
    next_id: u64,
}

impl Global for Toasts {}

/// Shows a toast in every window's `Root`. Returns an id for `dismiss_toast`.
pub fn toast(toast: Toast, cx: &mut App) -> u64 {
    let toasts = cx.default_global::<Toasts>();
    let id = toasts.next_id;
    toasts.next_id += 1;
    let lifetime = toast.duration;
    toasts.entries.push(Entry {
        id,
        version: 0,
        toast,
        shown_at: Instant::now(),
        closing_at: None,
    });
    schedule_dismiss(id, 0, lifetime, cx);
    cx.refresh_windows();
    id
}

fn schedule_dismiss(id: u64, version: u64, lifetime: Option<Duration>, cx: &mut App) {
    let Some(lifetime) = lifetime else {
        return;
    };
    cx.spawn(async move |cx| {
        cx.background_executor().timer(lifetime).await;
        cx.update(|cx| {
            let current = cx
                .default_global::<Toasts>()
                .entries
                .iter()
                .any(|entry| entry.id == id && entry.version == version);
            if current {
                dismiss_toast(id, cx);
            }
        });
    })
    .detach();
}

/// Replaces a toast that's still showing, and restarts its timer from the new duration.
pub fn update_toast(id: u64, toast: Toast, cx: &mut App) {
    let toasts = cx.default_global::<Toasts>();
    let Some(entry) = toasts
        .entries
        .iter_mut()
        .find(|entry| entry.id == id && entry.closing_at.is_none())
    else {
        return;
    };
    entry.version += 1;
    let (version, lifetime) = (entry.version, toast.duration);
    entry.toast = toast;
    schedule_dismiss(id, version, lifetime, cx);
    cx.refresh_windows();
}

/// Shows `loading` while `task` runs, then swaps it for what `success` or `failure` makes of
/// the result.
pub fn toast_promise<T: 'static, E: 'static>(
    loading: Toast,
    task: Task<Result<T, E>>,
    success: impl FnOnce(&T) -> Toast + 'static,
    failure: impl FnOnce(&E) -> Toast + 'static,
    cx: &mut App,
) -> u64 {
    let id = toast(loading, cx);
    cx.spawn(async move |cx| {
        let result = task.await;
        cx.update(|cx| {
            let next = match &result {
                Ok(value) => success(value),
                Err(error) => failure(error),
            };
            update_toast(id, next, cx);
        });
    })
    .detach();
    id
}

pub fn dismiss_toast(id: u64, cx: &mut App) {
    let toasts = cx.default_global::<Toasts>();
    let Some(entry) = toasts.entries.iter_mut().find(|entry| entry.id == id) else {
        return;
    };
    if entry.closing_at.is_some() {
        return;
    }
    entry.closing_at = Some(Instant::now());
    cx.spawn(async move |cx| {
        cx.background_executor().timer(duration::EXIT).await;
        cx.update(|cx| {
            cx.default_global::<Toasts>()
                .entries
                .retain(|entry| entry.id != id);
            cx.refresh_windows();
        });
    })
    .detach();
    cx.refresh_windows();
}

/// The stack in the bottom-right corner. `Root` renders it.
#[derive(IntoElement)]
pub(crate) struct ToastLayer;

impl RenderOnce for ToastLayer {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Some(toasts) = cx.try_global::<Toasts>() else {
            return div().into_any_element();
        };
        let now = Instant::now();
        let theme = cx.theme();
        let mut animating = false;
        let cards: Vec<_> = toasts
            .entries
            .iter()
            .map(|entry| {
                let t = match entry.closing_at {
                    Some(at) => {
                        let p = (now.duration_since(at).as_secs_f32()
                            / duration::EXIT.as_secs_f32())
                        .min(1.);
                        1. - ease::in_cubic(p)
                    }
                    None => {
                        let p = (now.duration_since(entry.shown_at).as_secs_f32()
                            / duration::ENTER.as_secs_f32())
                        .min(1.);
                        ease::out_cubic(p)
                    }
                };
                animating |= t < 1. || entry.closing_at.is_some();
                let accent = match entry.toast.color {
                    Color::Default => theme.colors.foreground,
                    color => theme.color(color),
                };
                let id = entry.id;
                // One line sits centered on the buttons, which are taller than a line of text.
                // With a description the icon and buttons stay level with the title instead.
                let one_line = entry.toast.description.is_none();
                h_flex()
                    .id(("toast", id))
                    .map(|this| {
                        if one_line {
                            this.items_center()
                        } else {
                            this.items_start()
                        }
                    })
                    .gap(px(10.))
                    .w(px(340.))
                    .px(px(12.))
                    .py(px(10.))
                    .rounded(radius::LG)
                    .bg(theme.floating_bg())
                    .backdrop_blur(BLUR)
                    .border_1()
                    .border_color(theme.floating_border())
                    .shadow_lg()
                    .text_size(TEXT_BASE)
                    .text_color(theme.colors.foreground)
                    .role(gpui::accesskit::Role::Alert)
                    .opacity(t)
                    .layer_scale(0.96 + 0.04 * t)
                    .layer_translate(point(px(0.), px(8. * (1. - t))))
                    .child(
                        div()
                            .flex_none()
                            .when(!one_line, |this| this.pt(px(1.)))
                            .child(if entry.toast.loading {
                                Spinner::new()
                                    .pixels(px(18.))
                                    .color(accent)
                                    .into_any_element()
                            } else {
                                Icon::new(status_icon(entry.toast.color))
                                    .size(px(18.))
                                    .color(accent)
                                    .into_any_element()
                            }),
                    )
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w(px(0.))
                            .gap(px(2.))
                            .child(
                                div()
                                    .font_weight(gpui::FontWeight::MEDIUM)
                                    .child(entry.toast.title.clone()),
                            )
                            .children(entry.toast.description.clone().map(|description| {
                                div()
                                    .text_size(TEXT_SM)
                                    .text_color(theme.muted())
                                    .child(description)
                            })),
                    )
                    .children(entry.toast.action.clone().map(|(label, handler)| {
                        div().flex_none().child(
                            Button::new(("toast-action", id), label)
                                .size(Size::Sm)
                                .variant(Variant::Faded)
                                .on_click(move |_, window, cx| {
                                    handler(window, cx);
                                    dismiss_toast(id, cx);
                                }),
                        )
                    }))
                    .child(
                        div().flex_none().child(
                            Button::icon_only(("toast-close", id), IconName::Close, "Dismiss")
                                .size(Size::Sm)
                                .on_click(move |_, _, cx| dismiss_toast(id, cx)),
                        ),
                    )
            })
            .collect();
        if animating {
            window.request_animation_frame();
        }
        v_flex()
            .absolute()
            .bottom(px(16.))
            .right(px(16.))
            .gap(px(8.))
            .items_end()
            .children(cards)
            .into_any_element()
    }
}
