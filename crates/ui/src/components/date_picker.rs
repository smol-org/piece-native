use std::rc::Rc;

use gpui::{
    App, ClickEvent, ElementId, IntoElement, MouseButton, RenderOnce, SharedString, Styled, Window,
    div, prelude::*, px,
};

use crate::{
    components::{
        Calendar, ChangeHandler, Date, Dismiss, Field, MENU_CONTEXT, floating_surface, focusable,
        input::InputVariant,
        pop_in,
        popover::{Floating, Placement, anchored_layer},
        presence,
        select::field_colors,
        use_focus,
    },
    icon::{Icon, IconName},
    motion::child_id,
    theme::{ActiveTheme, Size, radius},
    util::h_flex,
};

type Format = Rc<dyn Fn(Date) -> SharedString>;

/// A field that opens a calendar to pick a day.
#[derive(IntoElement)]
pub struct DatePicker {
    id: ElementId,
    label: SharedString,
    show_label: bool,
    description: Option<SharedString>,
    error: Option<SharedString>,
    placeholder: SharedString,
    selected: Option<Date>,
    min: Option<Date>,
    max: Option<Date>,
    format: Option<Format>,
    variant: InputVariant,
    size: Size,
    disabled: bool,
    full_width: bool,
    on_change: Option<ChangeHandler<Date>>,
}

impl DatePicker {
    /// `label` names it for screen readers. It isn't drawn until `show_label`.
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            show_label: false,
            description: None,
            error: None,
            placeholder: "Pick a date".into(),
            selected: None,
            min: None,
            max: None,
            format: None,
            variant: InputVariant::Flat,
            size: Size::Md,
            disabled: false,
            full_width: false,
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

    pub fn error(mut self, error: Option<impl Into<SharedString>>) -> Self {
        self.error = error.map(Into::into);
        self
    }

    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    pub fn selected(mut self, date: Option<Date>) -> Self {
        self.selected = date;
        self
    }

    pub fn min(mut self, date: Date) -> Self {
        self.min = Some(date);
        self
    }

    pub fn max(mut self, date: Date) -> Self {
        self.max = Some(date);
        self
    }

    /// How the picked day reads in the field. Defaults to ISO 8601, like 2026-12-12.
    pub fn format(mut self, format: impl Fn(Date) -> SharedString + 'static) -> Self {
        self.format = Some(Rc::new(format));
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

    pub fn full_width(mut self, full_width: bool) -> Self {
        self.full_width = full_width;
        self
    }

    pub fn on_change(mut self, handler: impl Fn(&Date, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for DatePicker {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let floating = Floating::use_state(&self.id, window, cx);
        let trigger_focus = use_focus(&child_id(&self.id, "trigger"), window, cx);
        let open = floating.is_open(cx);
        let shown = presence(child_id(&self.id, "presence"), open, window, cx);
        floating.track_surface(shown.is_some(), window, cx);

        let theme = cx.theme();
        let (bg, border) = field_colors(self.variant, cx);
        let border = if self.error.is_some() {
            Some(theme.colors.danger)
        } else if open {
            Some(theme.colors.focus)
        } else {
            border
        };
        let (muted, foreground, hover_bg) = (
            theme.muted(),
            theme.colors.foreground,
            theme.colors.content3,
        );
        let text = self.selected.map(|date| match self.format.as_ref() {
            Some(format) => format(date),
            None => SharedString::from(date.to_string()),
        });

        let (mouse_toggle, key_toggle) = (floating.clone(), floating.clone());
        let press_focus = trigger_focus.clone();
        let trigger = h_flex()
            .id(child_id(&self.id, "trigger"))
            .h(self.size.control_height())
            .px(self.size.padding_x())
            .gap(self.size.gap())
            .min_w(px(160.))
            .when(self.full_width, |this| this.w_full())
            .rounded(radius::MD)
            .bg(bg)
            .border_1()
            .border_color(border.unwrap_or(gpui::transparent_black()))
            .when(
                self.variant == InputVariant::Flat && !open && !self.disabled,
                |this| this.hover(|style| style.bg(hover_bg)),
            )
            .text_size(self.size.text_size())
            .role(gpui::accesskit::Role::DateInput)
            .aria_label(self.label.clone())
            .when(self.disabled, |this| this.opacity(0.5))
            .when(!self.disabled, |this| {
                focusable(this, &trigger_focus, cx)
                    .cursor_pointer()
                    .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                        mouse_toggle.toggle(window, cx);
                        mouse_toggle.keep_focus_after_press(&press_focus, window, cx);
                    })
                    .on_click(move |event, window, cx| {
                        if matches!(event, ClickEvent::Keyboard(_)) {
                            key_toggle.toggle(window, cx);
                        }
                    })
            })
            .child(
                Icon::new(IconName::Calendar)
                    .size(self.size.icon_size())
                    .color(muted),
            )
            .child(match text {
                Some(text) => div().flex_1().text_color(foreground).child(text),
                None => div()
                    .flex_1()
                    .text_color(muted)
                    .child(self.placeholder.clone()),
            });

        let popup = shown.map(|t| {
            let (close, dismiss, dismiss_focus, pick_focus) = (
                floating.clone(),
                floating.clone(),
                trigger_focus.clone(),
                trigger_focus.clone(),
            );
            let on_change = self.on_change.clone();
            let calendar = Calendar::new(child_id(&self.id, "calendar"))
                .selected(self.selected)
                .focus_handle(floating.focus.clone())
                .when_some(self.min, |this, min| this.min(min))
                .when_some(self.max, |this, max| this.max(max))
                .on_change(move |date, window, cx| {
                    close.set_open(false, window, cx);
                    window.focus(&pick_focus, cx);
                    if let Some(on_change) = on_change.as_ref() {
                        on_change(date, window, cx);
                    }
                });
            let surface = floating_surface(cx)
                .id(child_id(&self.id, "surface"))
                .occlude()
                .key_context(MENU_CONTEXT)
                .w(px(256.))
                .p(px(10.))
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .on_action(move |_: &Dismiss, window, cx| {
                    dismiss.set_open(false, window, cx);
                    window.focus(&dismiss_focus, cx);
                })
                .child(calendar);
            anchored_layer(
                Placement::BottomStart,
                pop_in(
                    floating.close_on_outside_click(surface),
                    t,
                    Placement::BottomStart.origin(),
                ),
            )
        });

        Field::new(
            div()
                .relative()
                .child(floating.measure_trigger())
                .child(trigger)
                .children(popup),
        )
        .full_width(self.full_width)
        .label_opt(self.show_label.then_some(self.label))
        .description_opt(self.description)
        .error_opt(self.error)
    }
}
