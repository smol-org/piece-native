use std::rc::Rc;

use gpui::{
    App, Bounds, Context, ElementId, Entity, Hsla, IntoElement, MouseButton, Pixels, Point, Render,
    RenderOnce, Rgba, SharedString, Styled, Subscription, Window, div, linear_color_stop,
    linear_gradient, prelude::*, px, relative,
};

use crate::{
    components::{
        ChangeHandler, Field,
        input::{Input, InputEvent, InputState},
    },
    motion::child_id,
    theme::{ActiveTheme, Size, TEXT_SM, radius},
    util::{BoundsCell, h_flex, measure, v_flex},
};

const HUE_HEIGHT: Pixels = px(12.);
const THUMB: Pixels = px(14.);
const SWATCH: Pixels = px(20.);

/// Picks a color from a saturation and brightness square and a hue strip, with a hex field and
/// optional preset swatches. Controlled: pass `.value(..)` and update it in `.on_change(..)`.
#[derive(IntoElement)]
pub struct ColorPicker {
    id: ElementId,
    value: Hsla,
    swatches: Vec<Hsla>,
    label: SharedString,
    show_label: bool,
    description: Option<SharedString>,
    size: Size,
    disabled: bool,
    on_change: Option<ChangeHandler<Hsla>>,
}

impl ColorPicker {
    /// `label` names it for screen readers. It isn't drawn until `show_label`.
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            value: gpui::white(),
            swatches: Vec::new(),
            label: label.into(),
            show_label: false,
            description: None,
            size: Size::Md,
            disabled: false,
            on_change: None,
        }
    }

    pub fn show_label(mut self) -> Self {
        self.show_label = true;
        self
    }

    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Scales the picking area. The hex field stays a step smaller than the size, so the
    /// default matches the other Md fields' text without crowding the area.
    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    pub fn value(mut self, value: impl Into<Hsla>) -> Self {
        self.value = value.into();
        self
    }

    /// Preset colors shown as a row under the field, one click to pick.
    pub fn swatches(mut self, swatches: impl IntoIterator<Item = impl Into<Hsla>>) -> Self {
        self.swatches = swatches.into_iter().map(Into::into).collect();
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_change(mut self, handler: impl Fn(&Hsla, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

/// Hue in degrees, saturation and value from 0 to 1.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Hsv {
    h: f32,
    s: f32,
    v: f32,
}

impl Hsv {
    fn from_rgba(c: Rgba) -> Self {
        let max = c.r.max(c.g).max(c.b);
        let min = c.r.min(c.g).min(c.b);
        let delta = max - min;
        let h = if delta <= f32::EPSILON {
            0.
        } else if max == c.r {
            60. * ((c.g - c.b) / delta).rem_euclid(6.)
        } else if max == c.g {
            60. * ((c.b - c.r) / delta + 2.)
        } else {
            60. * ((c.r - c.g) / delta + 4.)
        };
        let s = if max <= f32::EPSILON { 0. } else { delta / max };
        Self { h, s, v: max }
    }

    fn to_rgba(self) -> Rgba {
        let c = self.v * self.s;
        let h = (self.h.rem_euclid(360.)) / 60.;
        let x = c * (1. - (h % 2. - 1.).abs());
        let (r, g, b) = match h as u32 {
            0 => (c, x, 0.),
            1 => (x, c, 0.),
            2 => (0., c, x),
            3 => (0., x, c),
            4 => (x, 0., c),
            _ => (c, 0., x),
        };
        let m = self.v - c;
        Rgba {
            r: r + m,
            g: g + m,
            b: b + m,
            a: 1.,
        }
    }

    fn to_hsla(self) -> Hsla {
        self.to_rgba().into()
    }
}

fn hex(color: Hsla) -> SharedString {
    let c = Rgba::from(color);
    let byte = |v: f32| (v.clamp(0., 1.) * 255.).round() as u8;
    format!("{:02x}{:02x}{:02x}", byte(c.r), byte(c.g), byte(c.b)).into()
}

fn parse_hex(text: &str) -> Option<Hsla> {
    let text = text.trim().trim_start_matches('#');
    let digits: String = match text.len() {
        3 => text.chars().flat_map(|c| [c, c]).collect(),
        6 => text.to_string(),
        _ => return None,
    };
    let value = u32::from_str_radix(&digits, 16).ok()?;
    let channel = |shift: u32| ((value >> shift) & 0xff) as f32 / 255.;
    Some(
        Rgba {
            r: channel(16),
            g: channel(8),
            b: channel(0),
            a: 1.,
        }
        .into(),
    )
}

fn same_color(a: Hsla, b: Hsla) -> bool {
    hex(a) == hex(b)
}

struct PickerState {
    hsv: Hsv,
    /// What the picker last reported or was given. A value from outside that differs from it
    /// resets `hsv`; otherwise `hsv` keeps the hue a grey or black can't carry.
    shown: Hsla,
    input: Entity<InputState>,
    on_change: Option<ChangeHandler<Hsla>>,
    _subscription: Subscription,
}

impl PickerState {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let input = cx.new(|cx| InputState::new(window, cx).max_length(7));
        let subscription = cx.subscribe_in(&input, window, |this, input, event, window, cx| {
            if matches!(event, InputEvent::Blur | InputEvent::Submit) {
                match parse_hex(input.read(cx).value()) {
                    Some(color) if !same_color(color, this.shown) => {
                        this.set(Hsv::from_rgba(color.into()), window, cx)
                    }
                    _ => {
                        let text = hex(this.shown);
                        input.update(cx, |input, cx| input.set_value(text, cx));
                    }
                }
            }
        });
        Self {
            hsv: Hsv {
                h: 0.,
                s: 0.,
                v: 1.,
            },
            shown: gpui::white(),
            input,
            on_change: None,
            _subscription: subscription,
        }
    }

    fn set(&mut self, hsv: Hsv, window: &mut Window, cx: &mut Context<Self>) {
        self.hsv = hsv;
        self.shown = hsv.to_hsla();
        cx.notify();
        if let Some(on_change) = self.on_change.clone() {
            on_change(&self.shown, window, cx);
        }
    }
}

#[derive(Clone)]
struct PickerDrag {
    id: ElementId,
    target: DragTarget,
}

#[derive(Clone, Copy, PartialEq)]
enum DragTarget {
    Area,
    Hue,
}

struct DragPreview;

impl Render for DragPreview {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        gpui::Empty
    }
}

fn fraction(bounds: Option<Bounds<Pixels>>, position: Point<Pixels>) -> Option<(f32, f32)> {
    let bounds = bounds?;
    if bounds.size.width <= px(0.) || bounds.size.height <= px(0.) {
        return None;
    }
    let x = ((position.x - bounds.left()) / bounds.size.width).clamp(0., 1.);
    let y = ((position.y - bounds.top()) / bounds.size.height).clamp(0., 1.);
    Some((x, y))
}

fn pick(
    state: &Entity<PickerState>,
    target: DragTarget,
    bounds: &BoundsCell,
    position: Point<Pixels>,
    window: &mut Window,
    cx: &mut App,
) {
    let Some((x, y)) = fraction(bounds.get(), position) else {
        return;
    };
    state.update(cx, |state, cx| {
        let mut hsv = state.hsv;
        match target {
            DragTarget::Area => {
                hsv.s = x;
                hsv.v = 1. - y;
            }
            DragTarget::Hue => hsv.h = x * 360.,
        }
        state.set(hsv, window, cx);
    });
}

fn thumb(color: Hsla, cx: &App) -> gpui::Div {
    let border = if cx.theme().is_dark() {
        gpui::white()
    } else {
        gpui::white().opacity(0.95)
    };
    div()
        .absolute()
        .size(THUMB)
        .ml(-THUMB / 2.)
        .mt(-THUMB / 2.)
        .rounded_full()
        .border_2()
        .border_color(border)
        .bg(color)
        .shadow_md()
}

impl RenderOnce for ColorPicker {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = window.use_keyed_state(child_id(&self.id, "state"), cx, PickerState::new);
        let area_bounds: BoundsCell = window
            .use_keyed_state(child_id(&self.id, "area"), cx, |_, _| BoundsCell::default())
            .read(cx)
            .clone();
        let hue_bounds: BoundsCell = window
            .use_keyed_state(child_id(&self.id, "hue"), cx, |_, _| BoundsCell::default())
            .read(cx)
            .clone();

        let (hsv, input) = state.update(cx, |state, _| {
            state.on_change = self.on_change.clone();
            if !same_color(state.shown, self.value) {
                let mut next = Hsv::from_rgba(self.value.into());
                // Greys have no hue of their own, keep the one the user was on.
                if next.s <= f32::EPSILON || next.v <= f32::EPSILON {
                    next.h = state.hsv.h;
                }
                state.hsv = next;
                state.shown = self.value;
            }
            (state.hsv, state.input.clone())
        });
        if !input.read(cx).is_focused(window) {
            let text = hex(self.value);
            if *input.read(cx).value() != text {
                input.update(cx, |input, cx| input.set_value(text, cx));
            }
        }

        let theme = cx.theme();
        let border = theme.colors.border;
        let pure_hue = Hsv {
            h: hsv.h,
            s: 1.,
            v: 1.,
        }
        .to_hsla();
        let interactive = !self.disabled;
        let (width, area_height, field_size) = match self.size {
            Size::Sm => (px(200.), px(128.), Size::Sm),
            Size::Md => (px(232.), px(150.), Size::Sm),
            Size::Lg => (px(280.), px(180.), Size::Md),
        };

        let drag_handlers =
            |element: gpui::Stateful<gpui::Div>, target: DragTarget, bounds: BoundsCell| {
                let id = self.id.clone();
                let (down_state, move_state) = (state.clone(), state.clone());
                let down_bounds = bounds.clone();
                element
                    .cursor_crosshair()
                    .on_mouse_down(MouseButton::Left, move |event, window, cx| {
                        pick(
                            &down_state,
                            target,
                            &down_bounds,
                            event.position,
                            window,
                            cx,
                        )
                    })
                    .on_drag(
                        PickerDrag {
                            id: id.clone(),
                            target,
                        },
                        |_, _, _, cx| cx.new(|_| DragPreview),
                    )
                    .on_drag_move::<PickerDrag>(move |event, window, cx| {
                        let drag = event.drag(cx);
                        if drag.id != id || drag.target != target {
                            return;
                        }
                        pick(
                            &move_state,
                            target,
                            &bounds,
                            event.event.position,
                            window,
                            cx,
                        )
                    })
            };

        let area = div()
            .id(child_id(&self.id, "area-surface"))
            .relative()
            .w_full()
            .h(area_height)
            .rounded(radius::MD)
            .bg(pure_hue)
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .rounded(radius::MD)
                    .bg(linear_gradient(
                        90.,
                        linear_color_stop(gpui::white(), 0.),
                        linear_color_stop(gpui::white().opacity(0.), 1.),
                    )),
            )
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .rounded(radius::MD)
                    .bg(linear_gradient(
                        180.,
                        linear_color_stop(gpui::black().opacity(0.), 0.),
                        linear_color_stop(gpui::black(), 1.),
                    )),
            )
            // Drawn over the gradients: under them, their antialiased corners cover it.
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .rounded(radius::MD)
                    .border_1()
                    .border_color(border),
            )
            .child(measure(area_bounds.clone()))
            .child(
                thumb(hsv.to_hsla(), cx)
                    .left(relative(hsv.s))
                    .top(relative(1. - hsv.v)),
            )
            .when(interactive, |this| {
                drag_handlers(this, DragTarget::Area, area_bounds)
            });

        // gpui gradients take two stops, so the hue strip is six of them side by side.
        let segments = (0..6).map(|i| {
            let from = Hsv {
                h: i as f32 * 60.,
                s: 1.,
                v: 1.,
            }
            .to_hsla();
            let to = Hsv {
                h: (i + 1) as f32 * 60.,
                s: 1.,
                v: 1.,
            }
            .to_hsla();
            div()
                .flex_1()
                .h_full()
                .when(i == 0, |this| this.rounded_l_full())
                .when(i == 5, |this| this.rounded_r_full())
                .bg(linear_gradient(
                    90.,
                    linear_color_stop(from, 0.),
                    linear_color_stop(to, 1.),
                ))
        });
        let hue = div()
            .id(child_id(&self.id, "hue-surface"))
            .relative()
            .w_full()
            .h(HUE_HEIGHT)
            .child(h_flex().size_full().children(segments))
            .child(measure(hue_bounds.clone()))
            .child(
                thumb(pure_hue, cx)
                    .left(relative(hsv.h / 360.))
                    .top(relative(0.5)),
            )
            .when(interactive, |this| {
                drag_handlers(this, DragTarget::Hue, hue_bounds)
            });

        let current = self.value;
        let swatches = self.swatches.iter().enumerate().map(|(i, &color)| {
            let selected = same_color(color, current);
            let (state, focus_color) = (state.clone(), theme.colors.foreground);
            div()
                .id(ElementId::NamedInteger("swatch".into(), i as u64))
                .size(SWATCH)
                .rounded(radius::SM)
                .bg(color)
                .border_1()
                .border_color(border)
                .when(selected, |this| this.border_2().border_color(focus_color))
                .when(interactive, |this| {
                    this.cursor_pointer().on_click(move |_, window, cx| {
                        state.update(cx, |state, cx| {
                            state.set(Hsv::from_rgba(color.into()), window, cx)
                        })
                    })
                })
                .role(gpui::accesskit::Role::Button)
                .aria_label(format!("#{}", hex(color)))
        });

        let picker = v_flex()
            .id(self.id.clone())
            .role(gpui::accesskit::Role::Group)
            .aria_label(self.label.clone())
            .w_full()
            .gap(px(12.))
            .when(self.disabled, |this| this.opacity(0.5))
            .child(area)
            .child(div().px(THUMB / 2.).child(hue))
            .child(
                h_flex()
                    .gap(px(8.))
                    .child(
                        div()
                            .size(px(24.))
                            .flex_none()
                            .rounded(radius::SM)
                            .border_1()
                            .border_color(border)
                            .bg(current),
                    )
                    .child(
                        div().flex_1().child(
                            Input::new(&input)
                                .size(field_size)
                                .aria_label("Hex")
                                .prefix("#")
                                .disabled(self.disabled),
                        ),
                    ),
            )
            .when(!self.swatches.is_empty(), |this| {
                this.child(
                    h_flex()
                        .flex_wrap()
                        .gap(px(6.))
                        .text_size(TEXT_SM)
                        .children(swatches),
                )
            });
        div().w(width).flex_none().child(
            Field::new(picker)
                .label_opt(self.show_label.then_some(self.label))
                .description_opt(self.description),
        )
    }
}
