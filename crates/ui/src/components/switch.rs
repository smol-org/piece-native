use std::rc::Rc;

use gpui::{
    App, ElementId, IntoElement, MouseButton, RenderOnce, SharedString, Styled, Window, div,
    prelude::*, px,
};

use crate::{
    components::{ChangeHandler, focus_ring, shows_focus, use_focus},
    icon::{Icon, IconName},
    motion::{self, child_id, duration, ease},
    theme::{ActiveTheme, Color, Size},
    util::{h_flex, mix, v_flex},
};

#[derive(IntoElement)]
pub struct Switch {
    id: ElementId,
    checked: bool,
    label: SharedString,
    show_label: bool,
    description: Option<SharedString>,
    color: Color,
    size: Size,
    disabled: bool,
    on_change: Option<ChangeHandler<bool>>,
}

impl Switch {
    /// `label` names it for screen readers. It isn't drawn until `show_label`.
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            checked: false,
            show_label: false,
            description: None,
            color: Color::Primary,
            size: Size::Md,
            disabled: false,
            on_change: None,
        }
    }

    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = checked;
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

    pub fn on_change(mut self, handler: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for Switch {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let target = if self.checked { 1. } else { 0. };
        // The knob overshoots, the track color doesn't.
        let knob_t = motion::tween(
            child_id(&self.id, "knob"),
            target,
            duration::TOGGLE,
            ease::out_back,
            window,
            cx,
        );
        let color_t = motion::tween(
            child_id(&self.id, "track"),
            target,
            duration::TOGGLE,
            ease::out_cubic,
            window,
            cx,
        );
        let press = motion::press_feedback(child_id(&self.id, "press"), 1.08, window, cx);
        let focus = use_focus(&self.id, window, cx);
        let ring = shows_focus(&focus, window).then(|| focus_ring(cx));

        let theme = cx.theme();
        let accent = theme.color(self.color);
        let track_off = theme.track();
        let track = mix(track_off, accent, color_t);
        let knob_off = mix(track_off, theme.colors.foreground, 0.45);
        let knob = mix(knob_off, theme.colors.thumb, color_t);
        let foreground = theme.colors.foreground;
        let muted = theme.muted();

        let height = match self.size {
            Size::Sm => px(16.),
            Size::Md => px(20.),
            Size::Lg => px(24.),
        };
        let inset = px(2.);
        let width = height * 1.75;
        let knob_size = height - inset * 2.;
        let travel = width - knob_size - inset * 2.;
        let mark_size = knob_size * 0.6;

        let handle = press.handle.clone();
        let checked = self.checked;
        let on_change = self.on_change.clone();

        h_flex()
            .id(self.id.clone())
            .gap(px(8.))
            .items_start()
            .text_size(self.size.text_size())
            .text_color(foreground)
            .when(self.disabled, |this| this.opacity(0.5))
            .role(gpui::accesskit::Role::Switch)
            .aria_label(self.label.clone())
            .aria_toggled(self.checked.into())
            .when(!self.disabled, |this| {
                this.track_focus(&focus)
                    .cursor_pointer()
                    .on_mouse_down(MouseButton::Left, move |_, _, cx| handle.trigger(cx))
                    .when_some(on_change, |this, on_change| {
                        this.on_click(move |_, window, cx| on_change(&!checked, window, cx))
                    })
            })
            .child(
                div()
                    .relative()
                    .flex_none()
                    .w(width)
                    .h(height)
                    .rounded_full()
                    .bg(track)
                    .when_some(ring, |this, ring| this.shadow(vec![ring]))
                    .child(
                        div()
                            .absolute()
                            .top(inset)
                            .left(inset + travel * knob_t)
                            .size(knob_size)
                            .rounded_full()
                            .bg(knob)
                            .shadow_sm()
                            .flex()
                            .items_center()
                            .justify_center()
                            .when(press.scale != 1., |this| this.layer_scale(press.scale))
                            .child(if self.checked {
                                Icon::new(IconName::Check).size(mark_size).color(accent)
                            } else {
                                Icon::new(IconName::Close).size(mark_size).color(track_off)
                            }),
                    ),
            )
            .when(self.show_label || self.description.is_some(), |this| {
                this.child(
                    v_flex()
                        .flex_1()
                        .min_w(px(0.))
                        .gap(px(2.))
                        .children(self.show_label.then_some(self.label))
                        .children(self.description.map(|description| {
                            div()
                                .text_size(crate::theme::TEXT_SM)
                                .text_color(muted)
                                .child(description)
                        })),
                )
            })
    }
}
