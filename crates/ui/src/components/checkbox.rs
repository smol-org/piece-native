use std::rc::Rc;

use gpui::{
    App, ElementId, IntoElement, MouseButton, RenderOnce, SharedString, Styled, Toggled, Window,
    div, prelude::*, px,
};

use crate::{
    components::{ChangeHandler, focus_ring, shows_focus, use_focus},
    icon::{Icon, IconName},
    motion::{self, child_id, duration, ease},
    theme::{ActiveTheme, Color, Size, radius},
    util::{h_flex, mix, v_flex},
};

#[derive(IntoElement)]
pub struct Checkbox {
    id: ElementId,
    checked: bool,
    indeterminate: bool,
    label: SharedString,
    show_label: bool,
    description: Option<SharedString>,
    color: Color,
    size: Size,
    disabled: bool,
    on_change: Option<ChangeHandler<bool>>,
}

impl Checkbox {
    /// `label` names it for screen readers. It isn't drawn until `show_label`.
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            checked: false,
            indeterminate: false,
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

    pub fn indeterminate(mut self, indeterminate: bool) -> Self {
        self.indeterminate = indeterminate;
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

pub(crate) fn box_size(size: Size) -> gpui::Pixels {
    match size {
        Size::Sm => px(14.),
        Size::Md => px(16.),
        Size::Lg => px(18.),
    }
}

impl RenderOnce for Checkbox {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let on = self.checked || self.indeterminate;
        let t = motion::tween(
            child_id(&self.id, "fill"),
            if on { 1. } else { 0. },
            duration::HOVER,
            ease::out_cubic,
            window,
            cx,
        );
        let press = motion::press_feedback(child_id(&self.id, "press"), 1.08, window, cx);
        let focus = use_focus(&self.id, window, cx);
        let ring = shows_focus(&focus, window).then(|| focus_ring(cx));
        let theme = cx.theme();
        let accent = theme.color(self.color);
        let box_size = box_size(self.size);
        let fill = mix(accent.opacity(0.), accent, t);
        let border = mix(theme.colors.default, accent, t);
        let mark = theme.on_color(self.color).opacity(t);
        let muted = theme.muted();
        let foreground = theme.colors.foreground;
        let icon = if self.indeterminate {
            IconName::Minus
        } else {
            IconName::Check
        };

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
            .role(gpui::accesskit::Role::CheckBox)
            .aria_label(self.label.clone())
            .aria_toggled(if self.indeterminate {
                Toggled::Mixed
            } else {
                self.checked.into()
            })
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
                    .mt(px(1.))
                    .size(box_size)
                    .flex_none()
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(radius::SM)
                    .border(px(1.5))
                    .border_color(border)
                    .bg(fill)
                    .when(press.scale != 1., |this| this.layer_scale(press.scale))
                    .when_some(ring, |this, ring| this.shadow(vec![ring]))
                    .when(t > 0., |this| {
                        this.child(Icon::new(icon).size(box_size - px(4.)).color(mark))
                    }),
            )
            .when(self.show_label || self.description.is_some(), |this| {
                this.child(
                    v_flex()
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
