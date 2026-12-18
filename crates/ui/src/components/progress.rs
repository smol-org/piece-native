use std::{f32::consts::PI, time::Duration};

use gpui::{
    Animation, AnimationExt, App, ElementId, IntoElement, PathBuilder, Pixels, RenderOnce,
    SharedString, Styled, Window, canvas, div, point, prelude::*, px, relative,
};

use crate::{
    motion::{self, child_id, duration, ease},
    theme::{ActiveTheme, Color, Size, TEXT_SM},
    util::{h_flex, v_flex},
};

/// A bar. `value` is 0 to 1; `None` shows an indeterminate loading bar.
#[derive(IntoElement)]
pub struct Progress {
    id: ElementId,
    value: Option<f32>,
    label: Option<SharedString>,
    show_value: bool,
    color: Color,
    size: Size,
}

impl Progress {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            value: Some(0.),
            label: None,
            show_value: false,
            color: Color::Primary,
            size: Size::Md,
        }
    }

    pub fn value(mut self, value: Option<f32>) -> Self {
        self.value = value.map(|value| value.clamp(0., 1.));
        self
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn show_value(mut self, show: bool) -> Self {
        self.show_value = show;
        self
    }

    pub fn color(mut self, color: Color) -> Self {
        self.color = color;
        self
    }

    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }
}

impl RenderOnce for Progress {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let shown = self.value.map(|value| {
            motion::tween(
                child_id(&self.id, "value"),
                value,
                duration::LIVE,
                ease::out_quint,
                window,
                cx,
            )
        });
        let theme = cx.theme();
        let accent = theme.color(self.color);
        let height = match self.size {
            Size::Sm => px(4.),
            Size::Md => px(6.),
            Size::Lg => px(8.),
        };
        let track = div()
            .relative()
            .w_full()
            .h(height)
            .rounded_full()
            .bg(theme.track())
            .overflow_hidden()
            .child(match shown {
                Some(value) => div()
                    .absolute()
                    .left_0()
                    .top_0()
                    .h_full()
                    .w(relative(value))
                    .rounded_full()
                    .bg(accent)
                    .into_any_element(),
                None => div()
                    .absolute()
                    .top_0()
                    .h_full()
                    .rounded_full()
                    .bg(accent)
                    .with_animation(
                        child_id(&self.id, "indeterminate"),
                        Animation::new(Duration::from_millis(1400))
                            .repeat_synced()
                            .with_max_fps(60.)
                            .with_easing(ease::linear),
                        // Clamped to the track rather than clipped by it: gpui clips to a
                        // rectangle, which would square off the track's rounded ends.
                        |bar, t| {
                            let start = (1.4 * t - 0.4).max(0.);
                            let end = (1.4 * t).min(1.);
                            bar.left(relative(start)).w(relative(end - start))
                        },
                    )
                    .into_any_element(),
            });

        let has_header = self.label.is_some() || (self.show_value && self.value.is_some());
        v_flex()
            .id(self.id)
            .w_full()
            .gap(px(6.))
            .role(gpui::accesskit::Role::ProgressIndicator)
            .when(has_header, |this| {
                this.child(
                    h_flex()
                        .justify_between()
                        .text_size(TEXT_SM)
                        .text_color(theme.colors.foreground)
                        .child(self.label.unwrap_or_default())
                        .when_some(self.value.filter(|_| self.show_value), |this, value| {
                            this.child(
                                div()
                                    .text_color(theme.muted())
                                    .child(format!("{}%", (value * 100.).round() as i32)),
                            )
                        }),
                )
            })
            .child(track)
    }
}

#[derive(IntoElement)]
pub struct CircularProgress {
    id: ElementId,
    value: Option<f32>,
    show_value: bool,
    color: Color,
    diameter: Pixels,
    stroke: Pixels,
}

impl CircularProgress {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            value: Some(0.),
            show_value: false,
            color: Color::Primary,
            diameter: px(36.),
            stroke: px(3.),
        }
    }

    pub fn value(mut self, value: Option<f32>) -> Self {
        self.value = value.map(|value| value.clamp(0., 1.));
        self
    }

    pub fn show_value(mut self, show: bool) -> Self {
        self.show_value = show;
        self
    }

    pub fn color(mut self, color: Color) -> Self {
        self.color = color;
        self
    }

    pub fn diameter(mut self, diameter: Pixels) -> Self {
        self.diameter = diameter;
        self
    }

    pub fn stroke(mut self, stroke: Pixels) -> Self {
        self.stroke = stroke;
        self
    }
}

fn arc(
    start: f32,
    sweep: f32,
    stroke: Pixels,
) -> impl Fn(gpui::Bounds<Pixels>, &mut Window, gpui::Hsla) {
    move |bounds, window, color| {
        let radius = (bounds.size.width.min(bounds.size.height) - stroke) / 2.;
        let center = bounds.center();
        let at = |angle: f32| {
            point(
                center.x + radius * angle.cos(),
                center.y + radius * angle.sin(),
            )
        };
        // Split into two halves, since one SVG-style arc can't draw a full turn.
        let sweep = sweep.clamp(0.0001, 2. * PI - 0.0001);
        let mut builder = PathBuilder::stroke(stroke);
        builder.move_to(at(start));
        let mid = start + sweep / 2.;
        builder.arc_to(point(radius, radius), px(0.), false, true, at(mid));
        builder.arc_to(
            point(radius, radius),
            px(0.),
            false,
            true,
            at(start + sweep),
        );
        if let Ok(path) = builder.build() {
            window.paint_path(path, color);
        }
    }
}

impl RenderOnce for CircularProgress {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let shown = self.value.map(|value| {
            motion::tween(
                child_id(&self.id, "value"),
                value,
                duration::LIVE,
                ease::out_quint,
                window,
                cx,
            )
        });
        let theme = cx.theme();
        let accent = theme.color(self.color);
        let track = theme.track();
        let stroke = self.stroke;
        let top = -PI / 2.;

        let ring = canvas(
            |_, _, _| {},
            move |bounds, _, window, _| {
                arc(0., 2. * PI, stroke)(bounds, window, track);
            },
        )
        .absolute()
        .inset_0();

        let indicator = match shown {
            Some(value) => canvas(
                |_, _, _| {},
                move |bounds, _, window, _| {
                    if value > 0.001 {
                        arc(top, value * 2. * PI, stroke)(bounds, window, accent);
                    }
                },
            )
            .absolute()
            .inset_0()
            .into_any_element(),
            None => div()
                .absolute()
                .inset_0()
                .with_animation(
                    child_id(&self.id, "spin"),
                    Animation::new(Duration::from_millis(1000))
                        .repeat_synced()
                        .with_max_fps(60.),
                    move |this, t| {
                        this.child(
                            canvas(
                                |_, _, _| {},
                                move |bounds, _, window, _| {
                                    arc(top + t * 2. * PI, PI * 0.6, stroke)(
                                        bounds, window, accent,
                                    );
                                },
                            )
                            .absolute()
                            .inset_0(),
                        )
                    },
                )
                .into_any_element(),
        };

        div()
            .id(self.id)
            .relative()
            .flex_none()
            .size(self.diameter)
            .flex()
            .items_center()
            .justify_center()
            .text_size(px(10.))
            .text_color(theme.colors.foreground)
            .role(gpui::accesskit::Role::ProgressIndicator)
            .child(ring)
            .child(indicator)
            .when_some(self.value.filter(|_| self.show_value), |this, value| {
                this.child(format!("{}%", (value * 100.).round() as i32))
            })
    }
}
