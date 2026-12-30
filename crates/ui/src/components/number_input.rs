use std::rc::Rc;

use gpui::{
    App, Context, ElementId, Entity, IntoElement, RenderOnce, SharedString, Styled, Subscription,
    Window, div, prelude::*, px,
};

use crate::{
    components::{
        ChangeHandler,
        input::{self, Input, InputEvent, InputState, InputVariant},
    },
    icon::{Icon, IconName},
    motion::child_id,
    theme::{ActiveTheme, Size},
    util::v_flex,
};

#[derive(IntoElement)]
pub struct NumberInput {
    id: ElementId,
    value: f64,
    min: f64,
    max: f64,
    step: f64,
    precision: usize,
    label: SharedString,
    show_label: bool,
    description: Option<SharedString>,
    suffix: Option<SharedString>,
    variant: InputVariant,
    size: Size,
    disabled: bool,
    on_change: Option<ChangeHandler<f64>>,
}

struct NumberState {
    input: Entity<InputState>,
    value: f64,
    min: f64,
    max: f64,
    precision: usize,
    on_change: Option<ChangeHandler<f64>>,
    _subscription: Subscription,
}

impl NumberState {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let input = cx.new(|cx| InputState::new(window, cx));
        let subscription = cx.subscribe_in(&input, window, |this, _, event, window, cx| {
            if matches!(event, InputEvent::Blur | InputEvent::Submit) {
                this.commit(window, cx);
            }
        });
        Self {
            input,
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

    fn commit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let parsed = parse_number(self.input.read(cx).value());
        let value = parsed.map_or(self.value, |value| value.clamp(self.min, self.max));
        let formatted = self.format(value);
        self.input
            .update(cx, |input, cx| input.set_value(formatted, cx));
        if value != self.value
            && let Some(on_change) = self.on_change.clone()
        {
            on_change(&value, window, cx);
        }
    }

    /// Steps from what's typed, and shows the result right away. While the field has focus the
    /// render leaves its text alone, so Enter would put the old number back.
    fn step(&mut self, delta: f64, window: &mut Window, cx: &mut Context<Self>) {
        let text = self.input.read(cx).value().clone();
        let from = if text == self.format(self.value) {
            self.value
        } else {
            parse_number(&text).unwrap_or(self.value)
        };
        let value = (from + delta).clamp(self.min, self.max);
        let formatted = self.format(value);
        self.input
            .update(cx, |input, cx| input.set_value(formatted, cx));
        if value != self.value
            && let Some(on_change) = self.on_change.clone()
        {
            on_change(&value, window, cx);
        }
    }
}

/// Reads a typed number, taking a comma as the decimal point too. Shared with `ScrubField`.
pub(crate) fn parse_number(text: &str) -> Option<f64> {
    text.trim()
        .replace(',', ".")
        .parse::<f64>()
        .ok()
        .filter(|value| value.is_finite())
}

pub(crate) fn format_number(value: f64, precision: usize) -> SharedString {
    format!("{value:.precision$}").into()
}

impl NumberInput {
    /// `label` names it for screen readers. It isn't drawn until `show_label`.
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            value: 0.,
            min: f64::MIN,
            max: f64::MAX,
            step: 1.,
            precision: 0,
            label: label.into(),
            show_label: false,
            description: None,
            suffix: None,
            variant: InputVariant::Flat,
            size: Size::Md,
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

    pub fn show_label(mut self) -> Self {
        self.show_label = true;
        self
    }

    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// A unit after the number, like "px" or "%".
    pub fn suffix(mut self, suffix: impl Into<SharedString>) -> Self {
        self.suffix = Some(suffix.into());
        self
    }

    pub fn variant(mut self, variant: InputVariant) -> Self {
        self.variant = variant;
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

    pub fn on_change(mut self, handler: impl Fn(&f64, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for NumberInput {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = window.use_keyed_state(child_id(&self.id, "state"), cx, NumberState::new);
        let input = state.update(cx, |state, _| {
            state.value = self.value;
            state.min = self.min;
            state.max = self.max;
            state.precision = self.precision;
            state.on_change = self.on_change.clone();
            state.input.clone()
        });
        if !input.read(cx).is_focused(window) {
            let formatted = state.read(cx).format(self.value);
            if *input.read(cx).value() != formatted {
                input.update(cx, |input, cx| input.set_value(formatted, cx));
            }
        }

        let theme = cx.theme();
        let (muted, hover) = (theme.muted(), theme.hover());
        let stepper = |name: &'static str, icon: IconName, delta: f64| {
            let state = state.clone();
            let (value, min, max) = (self.value, self.min, self.max);
            let enabled = !self.disabled && if delta > 0. { value < max } else { value > min };
            div()
                .id(name)
                .flex_1()
                .w(px(18.))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(3.))
                .text_color(muted)
                .when(!enabled, |this| this.opacity(0.35))
                .when(enabled, |this| {
                    this.cursor_pointer()
                        .hover(|style| style.bg(hover))
                        .on_click(move |_, window, cx| {
                            state.update(cx, |state, cx| state.step(delta, window, cx));
                        })
                })
                .role(gpui::accesskit::Role::Button)
                .aria_label(if delta > 0. { "Increase" } else { "Decrease" })
                .child(Icon::new(icon).size(px(12.)))
        };
        let steppers = v_flex()
            .h(self.size.control_height() - px(6.))
            .mr(px(-6.))
            .child(stepper("increase", IconName::ChevronUp, self.step))
            .child(stepper("decrease", IconName::ChevronDown, -self.step));

        let (up, down, step) = (state.clone(), state.clone(), self.step);
        div()
            .id(self.id.clone())
            .w_full()
            .when(!self.disabled, |this| {
                this.on_action(move |_: &input::Up, window, cx| {
                    up.update(cx, |state, cx| state.step(step, window, cx));
                })
                .on_action(move |_: &input::Down, window, cx| {
                    down.update(cx, |state, cx| state.step(-step, window, cx));
                })
            })
            .child(
                Input::new(&input)
                    .variant(self.variant)
                    .size(self.size)
                    .disabled(self.disabled)
                    .map(|this| {
                        if self.show_label {
                            this.label(self.label)
                        } else {
                            this.aria_label(self.label)
                        }
                    })
                    .when_some(self.description, |this, description| {
                        this.description(description)
                    })
                    .end_slot(
                        gpui::div()
                            .flex()
                            .items_center()
                            .gap(px(6.))
                            .children(
                                self.suffix
                                    .map(|suffix| div().text_color(muted).child(suffix)),
                            )
                            .child(steppers),
                    ),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_number_reads_plain_and_comma_decimals() {
        assert_eq!(parse_number("12"), Some(12.));
        assert_eq!(parse_number(" -3.5 "), Some(-3.5));
        assert_eq!(parse_number("2,25"), Some(2.25));
    }

    #[test]
    fn parse_number_rejects_junk_and_non_finite() {
        assert_eq!(parse_number(""), None);
        assert_eq!(parse_number("abc"), None);
        assert_eq!(parse_number("1,000.5"), None);
        assert_eq!(parse_number("inf"), None);
        assert_eq!(parse_number("NaN"), None);
    }

    #[test]
    fn format_number_rounds_to_precision() {
        assert_eq!(format_number(3., 0).as_ref(), "3");
        assert_eq!(format_number(2.345, 1).as_ref(), "2.3");
        assert_eq!(format_number(0.5, 2).as_ref(), "0.50");
    }
}
