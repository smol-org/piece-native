use std::rc::Rc;

use crate::{
    components::{
        ChangeHandler, Dismiss, STEPPER_CONTEXT, StepDown, StepUp, focusable,
        input::{Input, InputEvent, InputState, InputVariant},
        number_input::{format_number, parse_number},
        use_focus,
    },
    motion::child_id,
    theme::{self, ActiveTheme, Size as ControlSize},
    util::{h_flex, tabular_figures},
};
use gpui::{
    App, Context, ElementId, Empty, Entity, IntoElement, MouseButton, Pixels, Render, RenderOnce,
    SharedString, Styled, Subscription, Window, div, prelude::*, px, relative,
};

/// A number in a compact inspector field. Drag sideways to change it (Shift for fine steps),
/// click to type one, arrow keys step it. A faint fill shows where the value sits in its range.
/// For a form field with steppers and a label, use `NumberInput`.
#[derive(IntoElement)]
pub struct ScrubField {
    id: ElementId,
    label: SharedString,
    value: f64,
    min: f64,
    max: f64,
    step: f64,
    precision: usize,
    suffix: Option<SharedString>,
    disabled: bool,
    on_change: Option<ChangeHandler<f64>>,
}

/// Pixels of drag that cover the whole range, and the same with Shift held.
const DRAG_SPAN: f32 = 220.;
const FINE_DRAG_SPAN: f32 = 900.;

#[derive(Clone)]
struct ScrubDrag(ElementId);

struct DragPreview;

impl Render for DragPreview {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        Empty
    }
}

struct ScrubState {
    input: Entity<InputState>,
    editing: bool,
    /// Where a press started and the value then, until the button comes up.
    press: Option<(Pixels, f64)>,
    moved: bool,
    value: f64,
    min: f64,
    max: f64,
    precision: usize,
    on_change: Option<ChangeHandler<f64>>,
    _subscription: Subscription,
}

impl ScrubState {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let input = cx.new(|cx| InputState::new(window, cx));
        let subscription = cx.subscribe_in(&input, window, |this, _, event, window, cx| {
            if this.editing && matches!(event, InputEvent::Blur | InputEvent::Submit) {
                this.commit(window, cx);
            }
        });
        Self {
            input,
            editing: false,
            press: None,
            moved: false,
            value: 0.,
            min: f64::MIN,
            max: f64::MAX,
            precision: 0,
            on_change: None,
            _subscription: subscription,
        }
    }

    fn format(&self, value: f64) -> SharedString {
        format_number(value, self.precision)
    }

    fn start_editing(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let text = self.format(self.value);
        self.input.update(cx, |input, cx| {
            input.set_value(text, cx);
            input.focus(window, cx);
        });
        self.editing = true;
        cx.notify();
    }

    fn commit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.editing = false;
        cx.notify();
        let Some(value) = parse_number(self.input.read(cx).value()) else {
            return;
        };
        let value = value.clamp(self.min, self.max);
        if value != self.value
            && let Some(on_change) = self.on_change.clone()
        {
            on_change(&value, window, cx);
        }
    }

    fn cancel(&mut self, cx: &mut Context<Self>) {
        self.editing = false;
        cx.notify();
    }
}

impl ScrubField {
    /// `label` names the value for screen readers, since the field itself only shows a number.
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            value: 0.,
            min: 0.,
            max: 100.,
            step: 1.,
            precision: 0,
            suffix: None,
            disabled: false,
            on_change: None,
        }
    }

    pub fn value(mut self, value: f64) -> Self {
        self.value = value;
        self
    }

    pub fn range(mut self, min: f64, max: f64) -> Self {
        self.min = min;
        self.max = max.max(min);
        self
    }

    pub fn step(mut self, step: f64) -> Self {
        self.step = step;
        self
    }

    /// Digits after the decimal point.
    pub fn precision(mut self, precision: usize) -> Self {
        self.precision = precision;
        self
    }

    /// A unit after the number, like "ms" or "%".
    pub fn suffix(mut self, suffix: impl Into<SharedString>) -> Self {
        self.suffix = Some(suffix.into());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_change(mut self, handler: impl Fn(&f64, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for ScrubField {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = window.use_keyed_state(child_id(&self.id, "state"), cx, ScrubState::new);
        let (editing, input) = state.update(cx, |state, _| {
            state.value = self.value;
            state.min = self.min;
            state.max = self.max;
            state.precision = self.precision;
            state.on_change = self.on_change.clone();
            (state.editing, state.input.clone())
        });

        if editing {
            let cancel_state = state.clone();
            return div()
                .id(self.id.clone())
                .w_full()
                .on_action(move |_: &Dismiss, _, cx| {
                    cancel_state.update(cx, |state, cx| state.cancel(cx));
                })
                .child(
                    Input::new(&input)
                        .variant(InputVariant::Outline)
                        .size(ControlSize::Sm),
                )
                .into_any_element();
        }

        let focus = use_focus(&self.id, window, cx);
        let theme = cx.theme();
        let (min, max) = (self.min, self.max);
        let span = max - min;
        let fraction = if span > 0. {
            ((self.value - min) / span).clamp(0., 1.) as f32
        } else {
            0.
        };
        let step = self.step;
        // Without a step, the arrow keys move a hundredth of the range, like Slider.
        let key_step = if step > 0. { step } else { span / 100. };
        let snap = move |raw: f64| {
            let stepped = if step > 0. {
                min + ((raw - min) / step).round() * step
            } else {
                raw
            };
            stepped.clamp(min, max)
        };
        let number = format!("{:.prec$}", self.value, prec = self.precision);
        let text = match &self.suffix {
            Some(suffix) if matches!(suffix.as_ref(), "%" | "°") => format!("{number}{suffix}"),
            Some(suffix) => format!("{number} {suffix}"),
            None => number,
        };

        let id = self.id.clone();
        let value = self.value;
        let (down_state, drag_state, click_state) = (state.clone(), state.clone(), state);
        let (drag_change, up_change, down_change) = (
            self.on_change.clone(),
            self.on_change.clone(),
            self.on_change,
        );

        let field = h_flex()
            .id(self.id)
            .relative()
            .w_full()
            .h(ControlSize::Sm.control_height() - px(1.))
            .rounded(px(4.))
            .overflow_hidden()
            .bg(theme.field_bg())
            .text_size(theme::TEXT_SM)
            .font_features(tabular_figures())
            .text_color(theme.colors.foreground)
            .role(gpui::accesskit::Role::Slider)
            .aria_label(self.label)
            .when(self.disabled, |this| this.opacity(0.5))
            .child(
                div()
                    .absolute()
                    .top_0()
                    .bottom_0()
                    .left_0()
                    .w(relative(fraction))
                    .bg(theme.colors.foreground.opacity(0.08)),
            )
            .child(div().relative().ml_auto().px(px(7.)).child(text));

        if self.disabled {
            return field.into_any_element();
        }

        let hover_bg = theme.colors.content3;
        focusable(field, &focus, cx)
            .cursor_ew_resize()
            .hover(move |style| style.bg(hover_bg))
            .key_context(STEPPER_CONTEXT)
            .on_action(move |_: &StepUp, window, cx| {
                if let Some(on_change) = up_change.as_ref() {
                    on_change(&snap(value + key_step), window, cx);
                }
            })
            .on_action(move |_: &StepDown, window, cx| {
                if let Some(on_change) = down_change.as_ref() {
                    on_change(&snap(value - key_step), window, cx);
                }
            })
            .on_mouse_down(MouseButton::Left, move |event, _, cx| {
                down_state.update(cx, |state, _| {
                    state.press = Some((event.position.x, value));
                    state.moved = false;
                });
            })
            .on_drag(ScrubDrag(id.clone()), |_, _, _, cx| cx.new(|_| DragPreview))
            .on_drag_move::<ScrubDrag>(move |event, window, cx| {
                if event.drag(cx).0 != id {
                    return;
                }
                let Some((start_x, start_value)) = drag_state.read(cx).press else {
                    return;
                };
                let dx = f32::from(event.event.position.x - start_x);
                if dx.abs() <= 2. && !drag_state.read(cx).moved {
                    return;
                }
                drag_state.update(cx, |state, _| state.moved = true);
                let per_px = if event.event.modifiers.shift {
                    FINE_DRAG_SPAN
                } else {
                    DRAG_SPAN
                };
                let next = snap(start_value + f64::from(dx / per_px) * span);
                if next != value
                    && let Some(on_change) = drag_change.as_ref()
                {
                    on_change(&next, window, cx);
                }
            })
            .on_click(move |_, window, cx| {
                click_state.update(cx, |state, cx| {
                    state.press = None;
                    if !std::mem::take(&mut state.moved) {
                        state.start_editing(window, cx);
                    }
                });
            })
            .into_any_element()
    }
}
