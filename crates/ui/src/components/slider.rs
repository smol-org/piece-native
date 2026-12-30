use std::rc::Rc;

use gpui::{
    AnyElement, App, Context, ElementId, Empty, Entity, IntoElement, MouseButton, Pixels, Render,
    RenderOnce, SharedString, Styled, Window, div, point, prelude::*, px, relative,
};

use crate::{
    components::{
        ChangeHandler, STEPPER_CONTEXT, StepDown, StepUp, floating_surface, focus_ring,
        shows_focus, use_focus,
    },
    motion::child_id,
    theme::{ActiveTheme, Color, Size, TEXT_SM, TEXT_XS, radius},
    util::{BoundsCell, h_flex, measure, v_flex},
};

/// A value on a track. Give it two values with `values` to pick a range between two thumbs.
#[derive(IntoElement)]
pub struct Slider {
    id: ElementId,
    value: f32,
    upper: Option<f32>,
    min: f32,
    max: f32,
    step: f32,
    label: SharedString,
    show_label: bool,
    show_value: bool,
    format: Option<Rc<dyn Fn(f32) -> SharedString>>,
    marks: Vec<(f32, Option<SharedString>)>,
    color: Color,
    size: Size,
    disabled: bool,
    on_change: Option<ChangeHandler<f32>>,
    on_values_change: Option<ChangeHandler<(f32, f32)>>,
}

#[derive(Clone)]
struct SliderDrag(ElementId);

struct DragPreview;

impl Render for DragPreview {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        Empty
    }
}

impl Slider {
    /// `label` names it for screen readers. It isn't drawn until `show_label`.
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            value: 0.,
            upper: None,
            min: 0.,
            max: 100.,
            step: 1.,
            show_label: false,
            show_value: false,
            format: None,
            marks: Vec::new(),
            color: Color::Primary,
            size: Size::Md,
            disabled: false,
            on_change: None,
            on_values_change: None,
        }
    }

    pub fn value(mut self, value: f32) -> Self {
        self.value = value;
        self.upper = None;
        self
    }

    /// Two thumbs, for picking a range. Pair with `on_values_change`.
    pub fn values(mut self, low: f32, high: f32) -> Self {
        self.value = low.min(high);
        self.upper = Some(low.max(high));
        self
    }

    pub fn range(mut self, min: f32, max: f32) -> Self {
        self.min = min;
        self.max = max.max(min);
        self
    }

    pub fn step(mut self, step: f32) -> Self {
        self.step = step;
        self
    }

    pub fn show_label(mut self) -> Self {
        self.show_label = true;
        self
    }

    pub fn show_value(mut self, show: bool) -> Self {
        self.show_value = show;
        self
    }

    pub fn format(mut self, format: impl Fn(f32) -> SharedString + 'static) -> Self {
        self.format = Some(Rc::new(format));
        self
    }

    /// A tick on the track at `value`.
    pub fn mark(mut self, value: f32) -> Self {
        self.marks.push((value, None));
        self
    }

    /// A tick with a label under the track.
    pub fn labeled_mark(mut self, value: f32, label: impl Into<SharedString>) -> Self {
        self.marks.push((value, Some(label.into())));
        self
    }

    /// A tick at every step, for sliders with a few stops.
    pub fn step_marks(mut self) -> Self {
        if self.step > 0. {
            let count = ((self.max - self.min) / self.step).round() as usize;
            self.marks
                .extend((0..=count).map(|ix| (self.min + ix as f32 * self.step, None)));
        }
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

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_change(mut self, handler: impl Fn(&f32, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// Called with `(low, high)` when either thumb of a range slider moves.
    pub fn on_values_change(
        mut self,
        handler: impl Fn(&(f32, f32), &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_values_change = Some(Rc::new(handler));
        self
    }
}

#[derive(Clone)]
struct Scale {
    min: f32,
    max: f32,
    step: f32,
    rail: BoundsCell,
    thumb: Pixels,
}

impl Scale {
    fn snap(&self, raw: f32) -> f32 {
        let stepped = if self.step > 0. {
            self.min + ((raw - self.min) / self.step).round() * self.step
        } else {
            raw
        };
        stepped.clamp(self.min, self.max)
    }

    fn value_at(&self, x: Pixels) -> Option<f32> {
        let rail = self.rail.get()?;
        let usable = rail.size.width - self.thumb;
        if usable <= px(0.) {
            return None;
        }
        let t = ((x - rail.left() - self.thumb / 2.) / usable).clamp(0., 1.);
        Some(self.snap(self.min + t * (self.max - self.min)))
    }

    fn fraction(&self, value: f32) -> f32 {
        let span = self.max - self.min;
        if span > 0. {
            ((value - self.min) / span).clamp(0., 1.)
        } else {
            0.
        }
    }
}

/// Which thumb a drag or the arrow keys move, and whether a drag is under way.
#[derive(Default)]
struct Active {
    thumb: usize,
    dragging: bool,
}

/// What a change to one thumb does: report the new value or pair to the caller.
#[derive(Clone)]
struct Commit {
    values: (f32, Option<f32>),
    on_change: Option<ChangeHandler<f32>>,
    on_values_change: Option<ChangeHandler<(f32, f32)>>,
}

impl Commit {
    fn set(&self, thumb: usize, value: f32, window: &mut Window, cx: &mut App) {
        match self.values {
            (_, None) => {
                if let Some(handler) = self.on_change.as_ref() {
                    handler(&value, window, cx);
                }
            }
            (low, Some(high)) => {
                // A thumb can meet the other but not pass it.
                let pair = if thumb == 0 {
                    (value.min(high), high)
                } else {
                    (low, value.max(low))
                };
                if let Some(handler) = self.on_values_change.as_ref() {
                    handler(&pair, window, cx);
                }
            }
        }
    }

    fn get(&self, thumb: usize) -> f32 {
        match (thumb, self.values) {
            (1, (_, Some(high))) => high,
            (_, (low, _)) => low,
        }
    }

    /// The thumb nearest `value`, preferring the upper one when they overlap at the top.
    fn nearest(&self, value: f32) -> usize {
        match self.values {
            (low, Some(high)) if (value - high).abs() < (value - low).abs() => 1,
            (low, Some(high)) if low == high && value > high => 1,
            _ => 0,
        }
    }
}

impl RenderOnce for Slider {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let rail: BoundsCell = window
            .use_keyed_state(child_id(&self.id, "rail"), cx, |_, _| BoundsCell::default())
            .read(cx)
            .clone();
        let hovered: Entity<bool> =
            window.use_keyed_state(child_id(&self.id, "hover"), cx, |_, _| false);
        let active: Entity<Active> =
            window.use_keyed_state(child_id(&self.id, "active"), cx, |_, _| Active::default());
        let focus = use_focus(&self.id, window, cx);
        let keyboard_focus = shows_focus(&focus, window);
        let is_hovered = *hovered.read(cx);
        let (active_thumb, dragging) = {
            let active = active.read(cx);
            (active.thumb, active.dragging)
        };

        let theme = cx.theme();
        let accent = theme.color(self.color);
        let thumb_color = theme.colors.thumb;
        let (track_h, thumb) = match self.size {
            Size::Sm => (px(3.), px(12.)),
            Size::Md => (px(4.), px(14.)),
            Size::Lg => (px(6.), px(18.)),
        };
        let scale = Scale {
            min: self.min,
            max: self.max,
            step: self.step,
            rail: rail.clone(),
            thumb,
        };
        let commit = Commit {
            values: (self.value, self.upper),
            on_change: self.on_change.clone(),
            on_values_change: self.on_values_change.clone(),
        };
        let format = |value: f32| {
            self.format.as_ref().map_or_else(
                || SharedString::from(format!("{value}")),
                |format| format(value),
            )
        };
        let value_text = match self.upper {
            Some(upper) => {
                SharedString::from(format!("{} - {}", format(self.value), format(upper)))
            }
            None => format(self.value),
        };
        let (fill_from, fill_to) = match self.upper {
            Some(upper) => (scale.fraction(self.value), scale.fraction(upper)),
            None => (0., scale.fraction(self.value)),
        };
        let thumbs: Vec<(usize, f32)> = match self.upper {
            Some(upper) => vec![(0, self.value), (1, upper)],
            None => vec![(0, self.value)],
        };

        let id = self.id.clone();
        let (down_scale, drag_scale) = (scale.clone(), scale.clone());
        let (down_commit, drag_commit, up_commit, down_key_commit) = (
            commit.clone(),
            commit.clone(),
            commit.clone(),
            commit.clone(),
        );
        let (down_active, drag_active, release_active, step_up_active, step_down_active) = (
            active.clone(),
            active.clone(),
            active.clone(),
            active.clone(),
            active,
        );
        let (up_scale, down_key_scale) = (scale.clone(), scale.clone());
        let hover_state = hovered.clone();
        let step = if self.step > 0. {
            self.step
        } else {
            (self.max - self.min) / 100.
        };

        let marks: Vec<AnyElement> = self
            .marks
            .iter()
            .map(|(value, _)| {
                let t = scale.fraction(*value);
                let inside = t >= fill_from && t <= fill_to;
                div()
                    .absolute()
                    .top(px(0.))
                    .bottom(px(0.))
                    .left(relative(t))
                    .flex()
                    .items_center()
                    .child(div().ml(px(-2.)).size(px(4.)).rounded_full().bg(if inside {
                        theme.on_color(self.color).opacity(0.7)
                    } else {
                        theme.muted().opacity(0.6)
                    }))
                    .into_any_element()
            })
            .collect();
        let labels: Vec<AnyElement> = self
            .marks
            .iter()
            .filter_map(|(value, label)| label.clone().map(|label| (*value, label)))
            .map(|(value, label)| {
                div()
                    .absolute()
                    .top_0()
                    .left(relative(scale.fraction(value)))
                    .child(
                        div()
                            .ml(px(-30.))
                            .w(px(60.))
                            .flex()
                            .justify_center()
                            .text_size(TEXT_XS)
                            .text_color(theme.muted())
                            .child(label),
                    )
                    .into_any_element()
            })
            .collect();

        let thumb_elements: Vec<AnyElement> = thumbs
            .iter()
            .map(|&(ix, value)| {
                let is_active = ix == active_thumb;
                // Hover feedback is a ring, never a bigger thumb.
                let mut shadows = vec![gpui::BoxShadow {
                    color: accent.opacity(0.25),
                    offset: point(px(0.), px(0.)),
                    blur_radius: px(0.),
                    spread_radius: if (is_hovered || dragging) && is_active && !self.disabled {
                        px(4.)
                    } else {
                        px(0.)
                    },
                    inset: false,
                }];
                if keyboard_focus && is_active {
                    shadows.push(focus_ring(cx));
                }
                let bubble = (dragging && is_active).then(|| {
                    div()
                        .absolute()
                        .bottom_full()
                        .left(px(0.))
                        .w(thumb)
                        .mb(px(6.))
                        .flex()
                        .justify_center()
                        .child(
                            floating_surface(cx)
                                .rounded(radius::MD)
                                .px(px(6.))
                                .py(px(2.))
                                .text_size(TEXT_XS)
                                .whitespace_nowrap()
                                .child(format(value)),
                        )
                });
                div()
                    .absolute()
                    .top(px(4.))
                    .left(relative(scale.fraction(value)))
                    .ml(-thumb / 2.)
                    .size(thumb)
                    .child(
                        div()
                            .size_full()
                            .rounded_full()
                            .bg(thumb_color)
                            .border_2()
                            .border_color(accent)
                            .shadow(shadows),
                    )
                    .children(bubble)
                    .into_any_element()
            })
            .collect();

        let track = div()
            .id(child_id(&self.id, "track"))
            // On the track, not the outer element, because the track is what takes focus.
            .role(gpui::accesskit::Role::Slider)
            .aria_label(self.label.clone())
            .aria_value(value_text.clone())
            .aria_numeric_value(commit.get(active_thumb).into())
            .aria_min_numeric_value(self.min.into())
            .aria_max_numeric_value(self.max.into())
            .aria_numeric_value_step(step.into())
            .relative()
            .w_full()
            .h(thumb + px(8.))
            .flex()
            .items_center()
            .when(!self.disabled, |this| {
                this.cursor_pointer()
                    .track_focus(&focus)
                    .key_context(STEPPER_CONTEXT)
                    .on_action(move |_: &StepUp, window, cx| {
                        let thumb = step_up_active.read(cx).thumb;
                        let next = up_scale.snap(up_commit.get(thumb) + step);
                        up_commit.set(thumb, next, window, cx);
                    })
                    .on_action(move |_: &StepDown, window, cx| {
                        let thumb = step_down_active.read(cx).thumb;
                        let next = down_key_scale.snap(down_key_commit.get(thumb) - step);
                        down_key_commit.set(thumb, next, window, cx);
                    })
                    .on_hover(move |hover, _, cx| {
                        hover_state.update(cx, |value, cx| {
                            *value = *hover;
                            cx.notify();
                        })
                    })
                    .on_mouse_down(MouseButton::Left, move |event, window, cx| {
                        let Some(value) = down_scale.value_at(event.position.x) else {
                            return;
                        };
                        let thumb = down_commit.nearest(value);
                        down_active.update(cx, |active, cx| {
                            active.thumb = thumb;
                            active.dragging = true;
                            cx.notify();
                        });
                        down_commit.set(thumb, value, window, cx);
                    })
                    .on_mouse_up(MouseButton::Left, {
                        let release = release_active.clone();
                        move |_, _, cx| {
                            release.update(cx, |active, cx| {
                                active.dragging = false;
                                cx.notify();
                            })
                        }
                    })
                    .on_mouse_up_out(MouseButton::Left, move |_, _, cx| {
                        release_active.update(cx, |active, cx| {
                            if active.dragging {
                                active.dragging = false;
                                cx.notify();
                            }
                        })
                    })
                    .on_drag(SliderDrag(id.clone()), |_, _, _, cx| {
                        cx.new(|_| DragPreview)
                    })
                    .on_drag_move::<SliderDrag>(move |event, window, cx| {
                        if event.drag(cx).0 != id {
                            return;
                        }
                        if let Some(value) = drag_scale.value_at(event.event.position.x) {
                            let thumb = drag_active.read(cx).thumb;
                            drag_commit.set(thumb, value, window, cx);
                        }
                    })
            })
            .child(measure(rail))
            .child(
                div()
                    .relative()
                    .h(track_h)
                    .mx(thumb / 2.)
                    .flex_1()
                    .rounded_full()
                    .bg(theme.track())
                    .child(
                        div()
                            .absolute()
                            .top_0()
                            .h_full()
                            .left(relative(fill_from))
                            .w(relative(fill_to - fill_from))
                            .rounded_full()
                            .bg(accent),
                    )
                    .children(marks),
            )
            // The thumbs ride an inner rail inset by half their width, so they never hang off
            // the ends.
            .child(
                div()
                    .absolute()
                    .top_0()
                    .bottom_0()
                    .left(thumb / 2.)
                    .right(thumb / 2.)
                    .children(thumb_elements),
            );

        let has_labels = !labels.is_empty();
        v_flex()
            .id(self.id.clone())
            .w_full()
            .gap(px(4.))
            .when(self.disabled, |this| this.opacity(0.5))
            .when(self.show_label || self.show_value, |this| {
                this.child(
                    h_flex()
                        .justify_between()
                        .text_size(TEXT_SM)
                        .text_color(theme.colors.foreground)
                        // An empty first child keeps the value on the right.
                        .child(if self.show_label {
                            self.label
                        } else {
                            SharedString::default()
                        })
                        .when(self.show_value, |this| {
                            this.child(div().text_color(theme.muted()).child(value_text))
                        }),
                )
            })
            .child(track)
            .when(has_labels, |this| {
                this.child(div().relative().h(px(14.)).mx(thumb / 2.).children(labels))
            })
    }
}
