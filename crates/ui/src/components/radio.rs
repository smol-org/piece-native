use std::rc::Rc;

use gpui::{
    App, ElementId, IntoElement, MouseButton, RenderOnce, SharedString, Styled, Window, div,
    prelude::*, px,
};

use crate::{
    components::{ChangeHandler, focus_ring, shows_focus, use_focus},
    motion::{self, child_id, duration, ease},
    theme::{ActiveTheme, Color, Size},
    util::{h_flex, mix, v_flex},
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Orientation {
    #[default]
    Vertical,
    Horizontal,
}

#[derive(Clone)]
pub struct RadioOption {
    value: SharedString,
    label: SharedString,
    description: Option<SharedString>,
    disabled: bool,
}

impl RadioOption {
    pub fn new(value: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            description: None,
            disabled: false,
        }
    }

    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

#[derive(IntoElement)]
pub struct RadioGroup {
    id: ElementId,
    label: SharedString,
    show_label: bool,
    options: Vec<RadioOption>,
    selected: Option<SharedString>,
    orientation: Orientation,
    color: Color,
    size: Size,
    disabled: bool,
    on_change: Option<ChangeHandler<SharedString>>,
}

impl RadioGroup {
    /// `label` names it for screen readers. It isn't drawn until `show_label`.
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            show_label: false,
            options: Vec::new(),
            selected: None,
            orientation: Orientation::Vertical,
            color: Color::Primary,
            size: Size::Md,
            disabled: false,
            on_change: None,
        }
    }

    pub fn show_label(mut self) -> Self {
        self.show_label = true;
        self
    }

    pub fn option(mut self, option: RadioOption) -> Self {
        self.options.push(option);
        self
    }

    pub fn options(mut self, options: impl IntoIterator<Item = RadioOption>) -> Self {
        self.options.extend(options);
        self
    }

    pub fn selected(mut self, value: impl Into<SharedString>) -> Self {
        self.selected = Some(value.into());
        self
    }

    pub fn orientation(mut self, orientation: Orientation) -> Self {
        self.orientation = orientation;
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

    pub fn on_change(
        mut self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for RadioGroup {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let circle = crate::components::checkbox::box_size(self.size);
        // Placed from the outer edge rather than centered inside the 1.5px border, with an even
        // gap on each side, so pixel snapping can't round its two sides differently.
        let dot = match self.size {
            Size::Sm => px(6.),
            Size::Md => px(8.),
            Size::Lg => px(10.),
        };
        let mut rows = Vec::with_capacity(self.options.len());
        for (ix, option) in self.options.into_iter().enumerate() {
            let selected = self.selected.as_ref() == Some(&option.value);
            let item_id =
                ElementId::NamedChild(std::sync::Arc::new(self.id.clone()), option.value.clone());
            let t = motion::tween(
                child_id(&item_id, "dot"),
                if selected { 1. } else { 0. },
                duration::HOVER,
                ease::out_cubic,
                window,
                cx,
            );
            let press = motion::press_feedback(child_id(&item_id, "press"), 1.08, window, cx);
            let dot_size = dot * t.max(0.);
            let focus = use_focus(&item_id, window, cx);
            let ring = shows_focus(&focus, window).then(|| focus_ring(cx));
            let theme = cx.theme();
            let accent = theme.color(self.color);
            let border = mix(theme.colors.default, accent, t);
            let muted = theme.muted();
            let disabled = self.disabled || option.disabled;
            let handle = press.handle.clone();
            let on_change = self.on_change.clone();
            let value = option.value.clone();

            rows.push(
                h_flex()
                    .id(("radio", ix))
                    .gap(px(8.))
                    .items_start()
                    .when(disabled, |this| this.opacity(0.5))
                    .role(gpui::accesskit::Role::RadioButton)
                    .aria_label(option.label.clone())
                    .aria_toggled(selected.into())
                    .when(!disabled, |this| {
                        this.track_focus(&focus)
                            .cursor_pointer()
                            .on_mouse_down(MouseButton::Left, move |_, _, cx| handle.trigger(cx))
                            .when_some(on_change, |this, on_change| {
                                this.on_click(move |_, window, cx| on_change(&value, window, cx))
                            })
                    })
                    .child(
                        div()
                            .mt(px(1.))
                            .size(circle)
                            .flex_none()
                            .relative()
                            .when(press.scale != 1., |this| this.layer_scale(press.scale))
                            .child(
                                div()
                                    .absolute()
                                    .inset_0()
                                    .rounded_full()
                                    .border(px(1.5))
                                    .border_color(border)
                                    .when_some(ring, |this, ring| this.shadow(vec![ring])),
                            )
                            .child(
                                div()
                                    .absolute()
                                    .top((circle - dot_size) / 2.)
                                    .left((circle - dot_size) / 2.)
                                    .size(dot_size)
                                    .rounded_full()
                                    .bg(accent),
                            ),
                    )
                    .child(
                        v_flex()
                            .min_w(px(0.))
                            .gap(px(2.))
                            .child(option.label)
                            .children(option.description.map(|description| {
                                div()
                                    .text_size(crate::theme::TEXT_SM)
                                    .text_color(muted)
                                    .child(description)
                            })),
                    ),
            );
        }

        let theme = cx.theme();
        v_flex()
            .id(self.id)
            .gap(px(8.))
            .text_size(self.size.text_size())
            .text_color(theme.colors.foreground)
            .role(gpui::accesskit::Role::RadioGroup)
            .aria_label(self.label.clone())
            .when(self.show_label, |this| {
                this.child(div().text_color(theme.muted()).child(self.label))
            })
            .child(
                div()
                    .flex()
                    .gap(match self.orientation {
                        Orientation::Vertical => px(8.),
                        Orientation::Horizontal => px(16.),
                    })
                    .map(|this| match self.orientation {
                        Orientation::Vertical => this.flex_col(),
                        Orientation::Horizontal => this.flex_row().flex_wrap(),
                    })
                    .children(rows),
            )
    }
}
