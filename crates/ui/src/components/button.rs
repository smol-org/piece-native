use std::rc::Rc;

use gpui::{
    App, ClickEvent, ElementId, FontWeight, IntoElement, MouseButton, RenderOnce, SharedString,
    Styled, Window, div, prelude::*, px, relative,
};

use crate::{
    components::{ClickHandler, Spinner, Tooltip, focusable, use_focus},
    icon::Icon,
    motion::{self, child_id, duration, ease},
    theme::{ActiveTheme, Color, Radius, Size, Variant},
    util::mix,
};

#[derive(IntoElement)]
pub struct Button {
    id: ElementId,
    label: SharedString,
    icon_only: bool,
    start_icon: Option<Icon>,
    end_icon: Option<Icon>,
    variant: Variant,
    color: Color,
    size: Size,
    radius: Radius,
    full_width: bool,
    disabled: bool,
    loading: bool,
    tooltip: Option<SharedString>,
    on_click: Option<ClickHandler>,
}

impl Button {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon_only: false,
            start_icon: None,
            end_icon: None,
            variant: Variant::Solid,
            color: Color::Default,
            size: Size::Md,
            radius: Radius::Md,
            full_width: false,
            disabled: false,
            loading: false,
            tooltip: None,
            on_click: None,
        }
    }

    /// A square button showing only `icon`. The label is required: it's the accessible name
    /// and the tooltip, since nothing else on screen says what the button does.
    pub fn icon_only(
        id: impl Into<ElementId>,
        icon: impl Into<Icon>,
        label: impl Into<SharedString>,
    ) -> Self {
        let label = label.into();
        let mut button = Self::new(id, label.clone());
        button.icon_only = true;
        button.start_icon = Some(icon.into());
        button.tooltip = Some(label);
        button.variant = Variant::Ghost;
        button
    }

    pub fn start_icon(mut self, icon: impl Into<Icon>) -> Self {
        self.start_icon = Some(icon.into());
        self
    }

    pub fn end_icon(mut self, icon: impl Into<Icon>) -> Self {
        self.end_icon = Some(icon.into());
        self
    }

    pub fn variant(mut self, variant: Variant) -> Self {
        self.variant = variant;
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

    pub fn radius(mut self, radius: Radius) -> Self {
        self.radius = radius;
        self
    }

    pub fn full_width(mut self, full_width: bool) -> Self {
        self.full_width = full_width;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    pub fn tooltip(mut self, tooltip: impl Into<SharedString>) -> Self {
        self.tooltip = Some(tooltip.into());
        self
    }

    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for Button {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let fill = cx.theme().fill(self.variant, self.color);
        let interactive = !self.disabled && !self.loading;
        let focus = use_focus(&self.id, window, cx);
        let peak = if self.icon_only { 1.08 } else { 1.015 };
        let press = motion::press_feedback(child_id(&self.id, "press"), peak, window, cx);
        let hovered = window.use_keyed_state(child_id(&self.id, "hovered"), cx, |_, _| false);
        let is_hovered = *hovered.read(cx) && interactive;
        let hover_t = motion::tween(
            child_id(&self.id, "hover"),
            if is_hovered { 1. } else { 0. },
            duration::HOVER,
            ease::out_cubic,
            window,
            cx,
        );
        let height = self.size.control_height();
        let icon_size = self.size.icon_size();
        let bg = mix(fill.bg, fill.hover_bg, hover_t);
        let light_dim = if self.variant == Variant::Light {
            1. - 0.2 * hover_t
        } else {
            1.
        };

        let handle = press.handle.clone();
        let on_click = self.on_click.clone();

        div()
            .id(self.id.clone())
            .relative()
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .gap(self.size.gap())
            .h(height)
            .map(|this| {
                if self.icon_only {
                    this.w(height)
                } else {
                    this.px(self.size.padding_x())
                }
            })
            .when(self.full_width, |this| this.w_full())
            .rounded(self.radius.px())
            .bg(bg)
            .text_color(fill.fg)
            .text_size(self.size.text_size())
            .line_height(relative(1.))
            .font_weight(FontWeight::MEDIUM)
            .whitespace_nowrap()
            .when_some(fill.border, |this, border| {
                this.border_1().border_color(border)
            })
            .opacity(if self.disabled { 0.5 } else { light_dim })
            .when(press.scale != 1., |this| this.layer_scale(press.scale))
            .role(gpui::accesskit::Role::Button)
            .aria_label(self.label.clone())
            .when(interactive, |this| focusable(this, &focus, cx))
            // A disabled trigger would otherwise still open the menu or popover around it.
            .when(!interactive, |this| {
                this.on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            })
            .when(interactive, |this| {
                this.cursor_pointer()
                    .on_hover(move |hover, _, cx| {
                        hovered.update(cx, |value, cx| {
                            *value = *hover;
                            cx.notify();
                        });
                    })
                    .on_mouse_down(MouseButton::Left, move |_, _, cx| handle.trigger(cx))
                    .when_some(on_click, |this, on_click| {
                        this.on_click(move |event, window, cx| on_click(event, window, cx))
                    })
            })
            .when_some(self.tooltip.filter(|_| interactive), |this, tooltip| {
                this.tooltip(Tooltip::text(tooltip))
                    .tooltip_show_delay(crate::components::tooltip::SHOW_DELAY)
            })
            .when(press.flash > 0., |this| {
                this.child(
                    div()
                        .absolute()
                        .inset_0()
                        .rounded(self.radius.px())
                        .bg(fill.fg.opacity(press.flash)),
                )
            })
            .map(|this| {
                if self.loading {
                    this.child(Spinner::new().pixels(icon_size).color(fill.fg))
                } else {
                    this.children(self.start_icon.map(|icon| icon.size_if_unset(icon_size)))
                }
            })
            .when(!self.icon_only, |this| this.child(self.label.clone()))
            .children(self.end_icon.map(|icon| icon.size_if_unset(icon_size)))
            .when(self.icon_only, |this| this.min_w(px(0.)))
    }
}
