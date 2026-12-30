use gpui::{
    App, BoxShadow, CursorStyle, Entity, IntoElement, MouseButton, RenderOnce, SharedString,
    Window, div, point, prelude::*, px,
};

use crate::{
    components::{Button, Divider, Field, selectable::blur_for_press},
    icon::{Icon, IconName},
    names::INPUT_CONTEXT,
    theme::{ActiveTheme, Radius, Size, TEXT_SM},
    util::h_flex,
};

use super::{element::TextElement, state::InputState};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum InputVariant {
    #[default]
    Flat,
    Faded,
    Outline,
    Underline,
    /// No fill, border or focus ring, for a field inside a surface that already frames it,
    /// like the search line of a command palette.
    Plain,
}

/// The field around an `InputState`: label, prefix, icons, clear and reveal buttons, and the
/// description or error under it.
#[derive(IntoElement)]
pub struct Input {
    state: Entity<InputState>,
    label: Option<SharedString>,
    aria_label: Option<SharedString>,
    description: Option<SharedString>,
    error: Option<SharedString>,
    prefix: Option<SharedString>,
    start_icon: Option<Icon>,
    end_slot: Option<gpui::AnyElement>,
    variant: InputVariant,
    size: Size,
    radius: Radius,
    clearable: bool,
    reveal_toggle: bool,
    show_count: bool,
    disabled: bool,
}

impl Input {
    pub fn new(state: &Entity<InputState>) -> Self {
        Self {
            state: state.clone(),
            label: None,
            aria_label: None,
            description: None,
            error: None,
            prefix: None,
            start_icon: None,
            end_slot: None,
            variant: InputVariant::Flat,
            size: Size::Md,
            radius: Radius::Md,
            clearable: false,
            reveal_toggle: false,
            show_count: false,
            disabled: false,
        }
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Names the field for screen readers without drawing it, for a label that's already on
    /// screen, like in a `Field::row`.
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.aria_label = Some(label.into());
        self
    }

    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Shows the field as invalid with this message under it.
    pub fn error(mut self, error: Option<impl Into<SharedString>>) -> Self {
        self.error = error.map(Into::into);
        self
    }

    /// Small muted text before the field, set off by a divider, like `/say | search`.
    pub fn prefix(mut self, prefix: impl Into<SharedString>) -> Self {
        self.prefix = Some(prefix.into());
        self
    }

    pub fn start_icon(mut self, icon: impl Into<Icon>) -> Self {
        self.start_icon = Some(icon.into());
        self
    }

    pub fn end_slot(mut self, element: impl IntoElement) -> Self {
        self.end_slot = Some(element.into_any_element());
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

    /// The field's corners. `Underline` and `Plain` have none.
    pub fn radius(mut self, radius: Radius) -> Self {
        self.radius = radius;
        self
    }

    pub fn clearable(mut self, clearable: bool) -> Self {
        self.clearable = clearable;
        self
    }

    /// An eye button that shows and hides a masked value.
    pub fn reveal_toggle(mut self, reveal_toggle: bool) -> Self {
        self.reveal_toggle = reveal_toggle;
        self
    }

    /// A character count under the field, out of the state's `max_length` when it has one.
    pub fn show_count(mut self, show_count: bool) -> Self {
        self.show_count = show_count;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl RenderOnce for Input {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let focus_handle = self.state.read(cx).focus_handle.clone();
        // A field disabled while it has focus would keep it, and with it the keyboard.
        if self.disabled && focus_handle.is_focused(window) {
            window.defer(cx, |window, cx| window.blur(cx));
        }
        let focused = focus_handle.is_focused(window) && !self.disabled;
        let state = self.state.read(cx);
        let multiline = state.multiline;
        let has_text = !state.content.is_empty();
        let masked = state.is_masked();
        let role = if masked {
            gpui::accesskit::Role::PasswordInput
        } else if multiline {
            gpui::accesskit::Role::MultilineTextInput
        } else {
            gpui::accesskit::Role::TextInput
        };
        let placeholder = state.placeholder.clone();
        // A secret field reports no value, or a screen reader would read it out.
        let a11y_value = (!masked).then(|| state.content.clone());
        let entity_id = self.state.entity_id();
        let counter = self.show_count.then(|| match state.limit() {
            Some(max) => format!("{} / {max}", state.char_count()),
            None => state.char_count().to_string(),
        });

        let theme = cx.theme();
        let colors = theme.colors;
        let invalid = self.error.is_some();
        let accent = if invalid { colors.danger } else { colors.focus };
        let muted = theme.muted();
        let field_bg = theme.field_bg();
        let (bg, border) = match self.variant {
            InputVariant::Flat => (field_bg, None),
            InputVariant::Faded => (field_bg, Some(colors.border)),
            InputVariant::Outline => (gpui::transparent_black(), Some(colors.border)),
            InputVariant::Underline | InputVariant::Plain => (gpui::transparent_black(), None),
        };
        let border = if focused || invalid {
            Some(accent)
        } else {
            border
        };
        let ring = BoxShadow {
            color: accent.opacity(0.25),
            offset: point(px(0.), px(0.)),
            blur_radius: px(0.),
            spread_radius: px(3.),
            inset: false,
        };
        let icon_size = self.size.icon_size();
        let text_element = TextElement {
            state: self.state.clone(),
            disabled: self.disabled,
            text_color: colors.foreground,
            placeholder_color: theme.subtle(),
            cursor_color: colors.focus,
            selection_color: theme.selection(),
        };

        let state = self.state.clone();
        let field = h_flex()
            .id(("input-field", entity_id))
            .key_context(INPUT_CONTEXT)
            .role(role)
            .when_some(self.aria_label.or(self.label.clone()), |this, label| {
                this.aria_label(label)
            })
            .when(!placeholder.is_empty(), |this| {
                this.aria_placeholder(placeholder)
            })
            .when_some(a11y_value, |this, value| this.aria_value(value))
            .when(!self.disabled, |this| {
                this.track_focus(&focus_handle).cursor(CursorStyle::IBeam)
            })
            // gpui only moves focus when a click lands on something focusable, so clicking
            // empty space would leave the field focused.
            .on_mouse_down_out({
                let focus_handle = focus_handle.clone();
                move |_, window, cx| {
                    if focus_handle.is_focused(window) {
                        blur_for_press(&focus_handle, window, cx);
                    }
                }
            })
            .gap(self.size.gap())
            .px(self.size.padding_x())
            .map(|this| {
                if multiline {
                    this.items_start().py(px(6.))
                } else {
                    this.h(self.size.control_height())
                }
            })
            .text_size(self.size.text_size())
            .line_height(px(18.))
            .text_color(colors.foreground)
            .bg(bg)
            // Border widths never change with focus, or the text and icons jump when it lands.
            .map(|this| match self.variant {
                InputVariant::Underline => this
                    .map(|this| {
                        if focused {
                            this.border_b(px(2.))
                        } else {
                            this.border_b_1()
                                .pb(if multiline { px(7.) } else { px(1.) })
                        }
                    })
                    .border_color(border.unwrap_or(colors.border)),
                InputVariant::Plain => this,
                _ => this
                    .rounded(self.radius.px())
                    .border_1()
                    .border_color(border.unwrap_or(gpui::transparent_black()))
                    .when(focused, |this| this.shadow(vec![ring])),
            })
            .when(
                self.variant == InputVariant::Flat && !focused && !self.disabled,
                |this| this.hover(|style| style.bg(colors.content3)),
            )
            .when(self.disabled, |this| this.opacity(0.5))
            .when(!self.disabled, |this| {
                this.on_action(window.listener_for(&state, InputState::backspace))
                    .on_action(window.listener_for(&state, InputState::delete))
                    .on_action(window.listener_for(&state, InputState::delete_word_left))
                    .on_action(window.listener_for(&state, InputState::left))
                    .on_action(window.listener_for(&state, InputState::right))
                    .on_action(window.listener_for(&state, InputState::up))
                    .on_action(window.listener_for(&state, InputState::down))
                    .on_action(window.listener_for(&state, InputState::word_left))
                    .on_action(window.listener_for(&state, InputState::word_right))
                    .on_action(window.listener_for(&state, InputState::select_left))
                    .on_action(window.listener_for(&state, InputState::select_right))
                    .on_action(window.listener_for(&state, InputState::select_up))
                    .on_action(window.listener_for(&state, InputState::select_down))
                    .on_action(window.listener_for(&state, InputState::select_word_left))
                    .on_action(window.listener_for(&state, InputState::select_word_right))
                    .on_action(window.listener_for(&state, InputState::select_all))
                    .on_action(window.listener_for(&state, InputState::home))
                    .on_action(window.listener_for(&state, InputState::end))
                    .on_action(window.listener_for(&state, InputState::select_home))
                    .on_action(window.listener_for(&state, InputState::select_end))
                    .on_action(window.listener_for(&state, InputState::paste))
                    .on_action(window.listener_for(&state, InputState::copy))
                    .on_action(window.listener_for(&state, InputState::cut))
                    .on_action(window.listener_for(&state, InputState::enter))
                    .on_action(window.listener_for(&state, InputState::new_line))
                    .on_action(window.listener_for(&state, InputState::undo))
                    .on_action(window.listener_for(&state, InputState::redo))
                    .on_mouse_down(
                        MouseButton::Left,
                        window.listener_for(&state, InputState::on_mouse_down),
                    )
                    .on_mouse_up(
                        MouseButton::Left,
                        window.listener_for(&state, InputState::on_mouse_up),
                    )
                    .on_mouse_up_out(
                        MouseButton::Left,
                        window.listener_for(&state, InputState::on_mouse_up),
                    )
                    .on_mouse_move(window.listener_for(&state, InputState::on_mouse_move))
            })
            .children(self.prefix.map(|prefix| {
                h_flex()
                    .flex_none()
                    .gap(self.size.gap())
                    .text_size(TEXT_SM)
                    .text_color(muted)
                    .child(prefix)
                    .child(Divider::vertical().length(icon_size))
            }))
            .children(
                self.start_icon
                    .map(|icon| icon.size_if_unset(icon_size).color_if_unset(muted)),
            )
            .child(div().flex_1().min_w(px(0.)).child(text_element))
            .when(self.clearable && has_text && !self.disabled, |this| {
                let state = self.state.clone();
                this.child(
                    Button::icon_only(("input-clear", entity_id), IconName::Close, "Clear")
                        .size(Size::Sm)
                        .on_click(move |_, window, cx| {
                            state.update(cx, |state, cx| {
                                state.clear(cx);
                                state.focus(window, cx);
                            })
                        }),
                )
            })
            .when(self.reveal_toggle && !self.disabled, |this| {
                let state = self.state.clone();
                let (icon, label) = if masked {
                    (IconName::Eye, "Show")
                } else {
                    (IconName::EyeOff, "Hide")
                };
                this.child(
                    Button::icon_only(("input-reveal", entity_id), icon, label)
                        .size(Size::Sm)
                        .on_click(move |_, _, cx| {
                            state.update(cx, |state, cx| state.set_masked(!state.is_masked(), cx))
                        }),
                )
            })
            .children(self.end_slot);

        Field::new(field)
            .label_opt(self.label)
            .description_opt(self.description)
            .error_opt(self.error)
            .when_some(counter, |this, counter| this.counter(counter))
    }
}
