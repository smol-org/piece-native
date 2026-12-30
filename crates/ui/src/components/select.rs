use std::{
    rc::Rc,
    time::{Duration, Instant},
};

use gpui::{
    AnyElement, App, ClickEvent, ElementId, Entity, IntoElement, KeyDownEvent, MouseButton,
    RenderOnce, ScrollHandle, SharedString, Styled, Window, div, prelude::*, px,
};

use crate::{
    components::{
        ChangeHandler, Chip, Confirm, Dismiss, Field, MENU_CONTEXT, SelectNext, SelectPrevious,
        floating_surface, focusable,
        input::InputVariant,
        pop_in,
        popover::{Floating, Placement, anchored_layer},
        presence, use_focus,
    },
    icon::{Icon, IconName},
    motion::{self, child_id, duration, ease},
    theme::{ActiveTheme, Size, TEXT_XS, radius},
    util::{h_flex, v_flex},
};

#[derive(Clone)]
pub struct SelectOption {
    pub(crate) value: SharedString,
    pub(crate) label: SharedString,
    pub(crate) description: Option<SharedString>,
    pub(crate) icon: Option<Icon>,
    pub(crate) disabled: bool,
    pub(crate) group: Option<SharedString>,
}

impl SelectOption {
    pub fn new(value: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            description: None,
            icon: None,
            disabled: false,
            group: None,
        }
    }

    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn icon(mut self, icon: impl Into<Icon>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

impl<V: Into<SharedString> + Clone> From<V> for SelectOption {
    fn from(value: V) -> Self {
        SelectOption::new(value.clone(), value)
    }
}

/// One row of a select or combobox list.
pub(crate) fn option_row(
    ix: usize,
    option: &SelectOption,
    selected: bool,
    highlighted: bool,
    cx: &App,
) -> gpui::Stateful<gpui::Div> {
    let theme = cx.theme();
    h_flex()
        .id(("option", ix))
        // The list is a capped flex column, so rows would otherwise shrink to their min height
        // once it scrolls and a description would draw over the next row.
        .flex_none()
        .min_h(px(28.))
        .px(px(8.))
        .py(px(4.))
        .gap(px(8.))
        .rounded(radius::SM)
        .when(highlighted, |this| this.bg(theme.hover()))
        .map(|this| {
            if option.disabled {
                this.opacity(0.45)
            } else {
                this.cursor_pointer()
            }
        })
        .role(gpui::accesskit::Role::ListBoxOption)
        .aria_label(option.label.clone())
        .aria_selected(selected)
        .children(option.icon.clone().map(|icon| icon.size_if_unset(px(15.))))
        .child(v_flex().flex_1().child(option.label.clone()).children(
            option.description.clone().map(|description| {
                div()
                    .text_size(TEXT_XS)
                    .text_color(theme.muted())
                    .child(description)
            }),
        ))
        .child(div().size(px(14.)).flex_none().when(selected, |this| {
            this.child(
                Icon::new(IconName::Check)
                    .size(px(14.))
                    .color(theme.colors.primary),
            )
        }))
}

/// Puts a heading before the first row of each group. Also returns where each option's row
/// ended up among the children, for scrolling to it.
pub(crate) fn with_group_headers(
    options: &[SelectOption],
    rows: Vec<AnyElement>,
    cx: &App,
) -> (Vec<AnyElement>, Vec<usize>) {
    let muted = cx.theme().muted();
    let mut children = Vec::with_capacity(rows.len());
    let mut positions = Vec::with_capacity(rows.len());
    let mut current: Option<&SharedString> = None;
    for (option, row) in options.iter().zip(rows) {
        if option.group.is_some() && option.group.as_ref() != current {
            current = option.group.as_ref();
            children.push(
                div()
                    .flex_none()
                    .px(px(8.))
                    .pt(px(if children.is_empty() { 4. } else { 10. }))
                    .pb(px(2.))
                    .text_size(TEXT_XS)
                    .font_weight(gpui::FontWeight::MEDIUM)
                    .text_color(muted)
                    .children(current.cloned())
                    .into_any_element(),
            );
        }
        positions.push(children.len());
        children.push(row);
    }
    (children, positions)
}

/// The scrolling part of a select or combobox list. It sits inside the surface's padding
/// because gpui clips scrolled content to a plain rectangle at the border, so rows scrolled
/// into the padding would paint over the surface's rounded corners.
pub(crate) fn scroll_list(
    id: ElementId,
    scroll: Option<&ScrollHandle>,
    children: Vec<AnyElement>,
) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id)
        .when_some(scroll, |this, scroll| this.track_scroll(scroll))
        .max_h(px(272.))
        .overflow_y_scroll()
        .flex()
        .flex_col()
        .children(children)
}

/// The next option a key press lands on, shared by Select and Combobox: it steps over
/// disabled options and wraps at either end. With nothing highlighted, forward finds the
/// first enabled option and backward the last.
pub(crate) fn next_enabled(
    options: &[SelectOption],
    from: Option<usize>,
    forward: bool,
) -> Option<usize> {
    let len = options.len();
    if len == 0 {
        return None;
    }
    let mut ix = from.unwrap_or(if forward { len - 1 } else { 0 });
    for _ in 0..len {
        ix = if forward {
            (ix + 1) % len
        } else {
            (ix + len - 1) % len
        };
        if !options[ix].disabled {
            return Some(ix);
        }
    }
    None
}

/// Scrolls a list so the option at `ix` is in view. `positions` maps options to their rows,
/// which differ once group headings are in between.
pub(crate) fn scroll_to_option(scroll: &ScrollHandle, positions: &[usize], ix: Option<usize>) {
    if let Some(position) = ix.and_then(|ix| positions.get(ix)) {
        scroll.scroll_to_item(*position);
    }
}

const TYPE_AHEAD_RESET: Duration = Duration::from_millis(700);

/// The letters typed into an open list, so "ru" jumps to "Rust".
#[derive(Default)]
struct TypeAhead {
    text: String,
    at: Option<Instant>,
}

impl TypeAhead {
    /// Adds the typed character and returns the first enabled option starting with the
    /// letters so far.
    fn push(&mut self, event: &KeyDownEvent, options: &[SelectOption]) -> Option<usize> {
        let stroke = &event.keystroke;
        let modifiers = &stroke.modifiers;
        if modifiers.control || modifiers.platform || modifiers.alt {
            return None;
        }
        let typed = stroke.key_char.as_deref()?;
        if typed.chars().any(char::is_control) {
            return None;
        }
        let now = Instant::now();
        if self
            .at
            .is_none_or(|at| now.duration_since(at) > TYPE_AHEAD_RESET)
        {
            self.text.clear();
        }
        if self.text.is_empty() && typed.trim().is_empty() {
            return None;
        }
        self.at = Some(now);
        self.text.push_str(&typed.to_lowercase());
        options.iter().position(|option| {
            !option.disabled && option.label.to_lowercase().starts_with(&self.text)
        })
    }
}

pub(crate) fn field_colors(variant: InputVariant, cx: &App) -> (gpui::Hsla, Option<gpui::Hsla>) {
    let theme = cx.theme();
    match variant {
        InputVariant::Flat => (theme.field_bg(), None),
        InputVariant::Faded => (theme.field_bg(), Some(theme.colors.border)),
        InputVariant::Outline | InputVariant::Underline => {
            (gpui::transparent_black(), Some(theme.colors.border))
        }
        InputVariant::Plain => (gpui::transparent_black(), None),
    }
}

/// A dropdown list of options. Single choice with `selected` and `on_change`, or several with
/// `selected_values` and `on_values_change`, shown as chips in the trigger.
#[derive(IntoElement)]
pub struct Select {
    id: ElementId,
    label: SharedString,
    show_label: bool,
    description: Option<SharedString>,
    error: Option<SharedString>,
    placeholder: SharedString,
    options: Vec<SelectOption>,
    values: Vec<SharedString>,
    multiple: bool,
    variant: InputVariant,
    size: Size,
    disabled: bool,
    full_width: bool,
    on_change: Option<ChangeHandler<SharedString>>,
    on_values_change: Option<ChangeHandler<Vec<SharedString>>>,
}

impl Select {
    /// `label` names it for screen readers. It isn't drawn until `show_label`.
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            show_label: false,
            description: None,
            error: None,
            placeholder: "Select".into(),
            options: Vec::new(),
            values: Vec::new(),
            multiple: false,
            variant: InputVariant::Flat,
            size: Size::Md,
            disabled: false,
            full_width: false,
            on_change: None,
            on_values_change: None,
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

    pub fn option(mut self, option: impl Into<SelectOption>) -> Self {
        self.options.push(option.into());
        self
    }

    pub fn options<O: Into<SelectOption>>(mut self, options: impl IntoIterator<Item = O>) -> Self {
        self.options.extend(options.into_iter().map(Into::into));
        self
    }

    /// Options under a heading. Groups show in the order they're added.
    pub fn group<O: Into<SelectOption>>(
        mut self,
        title: impl Into<SharedString>,
        options: impl IntoIterator<Item = O>,
    ) -> Self {
        let title = title.into();
        self.options.extend(options.into_iter().map(|option| {
            let mut option = option.into();
            option.group = Some(title.clone());
            option
        }));
        self
    }

    pub fn selected(mut self, value: Option<impl Into<SharedString>>) -> Self {
        self.values = value.map(Into::into).into_iter().collect();
        self
    }

    /// Makes it a multi-select with these values picked.
    pub fn selected_values(
        mut self,
        values: impl IntoIterator<Item = impl Into<SharedString>>,
    ) -> Self {
        self.multiple = true;
        self.values = values.into_iter().map(Into::into).collect();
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

    pub fn on_change(
        mut self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// Called with the whole new list when a multi-select changes.
    pub fn on_values_change(
        mut self,
        handler: impl Fn(&Vec<SharedString>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_values_change = Some(Rc::new(handler));
        self
    }
}

type PickHandler = Rc<dyn Fn(usize, &mut Window, &mut App)>;

impl RenderOnce for Select {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let floating = Floating::use_state(&self.id, window, cx);
        let trigger_focus = use_focus(&child_id(&self.id, "trigger"), window, cx);
        let open = floating.is_open(cx);
        let shown = presence(child_id(&self.id, "presence"), open, window, cx);
        floating.track_surface(shown.is_some(), window, cx);
        let chevron = motion::tween(
            child_id(&self.id, "chevron"),
            if open { 1. } else { 0. },
            duration::GLIDE,
            ease::out_quint,
            window,
            cx,
        );
        let highlighted: Entity<Option<usize>> =
            window.use_keyed_state(child_id(&self.id, "highlighted"), cx, |_, _| None);
        let type_ahead: Entity<TypeAhead> =
            window.use_keyed_state(child_id(&self.id, "type-ahead"), cx, |_, _| {
                TypeAhead::default()
            });
        let scroll: ScrollHandle = window
            .use_keyed_state(child_id(&self.id, "scroll"), cx, |_, _| ScrollHandle::new())
            .read(cx)
            .clone();
        let options = Rc::new(self.options);
        let values = Rc::new(self.values);
        let multiple = self.multiple;
        let first_selected = values
            .first()
            .and_then(|value| options.iter().position(|option| &option.value == value));

        let pick: PickHandler = {
            let (options, values, floating, trigger_focus) = (
                options.clone(),
                values.clone(),
                floating.clone(),
                trigger_focus.clone(),
            );
            let (on_change, on_values_change) =
                (self.on_change.clone(), self.on_values_change.clone());
            Rc::new(move |ix, window, cx| {
                let Some(option) = options.get(ix).filter(|option| !option.disabled) else {
                    return;
                };
                if multiple {
                    let mut next = (*values).clone();
                    match next.iter().position(|value| value == &option.value) {
                        Some(at) => {
                            next.remove(at);
                        }
                        None => next.push(option.value.clone()),
                    }
                    if let Some(handler) = on_values_change.as_ref() {
                        handler(&next, window, cx);
                    }
                } else {
                    floating.set_open(false, window, cx);
                    window.focus(&trigger_focus, cx);
                    if let Some(handler) = on_change.as_ref() {
                        handler(&option.value, window, cx);
                    }
                }
            })
        };

        let theme = cx.theme();
        let (bg, border) = field_colors(self.variant, cx);
        let border = if self.error.is_some() {
            Some(theme.colors.danger)
        } else if open {
            Some(theme.colors.focus)
        } else {
            border
        };
        let muted = theme.muted();
        let foreground = theme.colors.foreground;
        let hover_bg = theme.colors.content3;
        let current = *highlighted.read(cx);

        let open_list = {
            let (floating, highlighted) = (floating.clone(), highlighted.clone());
            move |window: &mut Window, cx: &mut App| {
                highlighted.update(cx, |value, _| *value = first_selected);
                floating.toggle(window, cx);
            }
        };
        let (press, press_focus) = (floating.clone(), trigger_focus.clone());
        let (mouse_open, click_open, key_open) = (open_list.clone(), open_list.clone(), open_list);

        let selected_labels: Vec<(SharedString, SharedString)> = values
            .iter()
            .filter_map(|value| {
                options
                    .iter()
                    .find(|option| &option.value == value)
                    .map(|option| (option.value.clone(), option.label.clone()))
            })
            .collect();
        let selected_text = selected_labels
            .iter()
            .map(|(_, label)| label.as_ref())
            .collect::<Vec<_>>()
            .join(", ");
        let content = if selected_labels.is_empty() {
            div()
                .flex_1()
                .text_color(muted)
                .truncate()
                .child(self.placeholder.clone())
                .into_any_element()
        } else if multiple {
            let on_values_change = self.on_values_change.clone();
            h_flex()
                .flex_1()
                .flex_wrap()
                .gap(px(4.))
                .children(
                    selected_labels
                        .iter()
                        .enumerate()
                        .map(|(ix, (value, label))| {
                            let (values, value, on_values_change) =
                                (values.clone(), value.clone(), on_values_change.clone());
                            Chip::new(("selected", ix), label.clone())
                                .size(Size::Sm)
                                .when(!self.disabled, |chip| {
                                    chip.on_close(move |_, window, cx| {
                                        let next: Vec<SharedString> = values
                                            .iter()
                                            .filter(|v| **v != value)
                                            .cloned()
                                            .collect();
                                        if let Some(handler) = on_values_change.as_ref() {
                                            handler(&next, window, cx);
                                        }
                                    })
                                })
                        }),
                )
                .into_any_element()
        } else {
            div()
                .flex_1()
                .text_color(foreground)
                .truncate()
                .child(selected_labels[0].1.clone())
                .into_any_element()
        };

        let trigger = h_flex()
            .id(child_id(&self.id, "trigger"))
            .map(|this| {
                if multiple {
                    this.min_h(self.size.control_height()).py(px(3.))
                } else {
                    this.h(self.size.control_height())
                }
            })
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
            .role(gpui::accesskit::Role::ComboBox)
            .aria_label(self.label.clone())
            .aria_value(selected_text)
            .aria_expanded(open)
            .when(self.disabled, |this| this.opacity(0.5))
            .when(!self.disabled, |this| {
                focusable(this, &trigger_focus, cx)
                    .cursor_pointer()
                    .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                        mouse_open(window, cx);
                        press.keep_focus_after_press(&press_focus, window, cx);
                    })
                    // Mouse presses already toggled on the way down.
                    .on_click(move |event, window, cx| {
                        if matches!(event, ClickEvent::Keyboard(_)) {
                            click_open(window, cx);
                        }
                    })
                    .on_key_down(move |event, window, cx| {
                        if matches!(event.keystroke.key.as_str(), "down" | "up") {
                            cx.stop_propagation();
                            key_open(window, cx);
                        }
                    })
            })
            .child(content)
            .child(
                Icon::new(IconName::ChevronDown)
                    .size(self.size.icon_size())
                    .color(muted)
                    .rotation(0.5 * chevron),
            );

        let list = shown.map(|t| {
            let width = floating.trigger_bounds().map(|bounds| bounds.size.width);
            let rows: Vec<AnyElement> = options
                .iter()
                .enumerate()
                .map(|(ix, option)| {
                    let selected = values.contains(&option.value);
                    let row = option_row(ix, option, selected, current == Some(ix), cx);
                    let hover_state = highlighted.clone();
                    let pick = pick.clone();
                    row.when(!option.disabled, |this| {
                        this.on_hover(move |hovered, _, cx| {
                            if *hovered {
                                hover_state.update(cx, |value, cx| {
                                    *value = Some(ix);
                                    cx.notify();
                                });
                            }
                        })
                        .on_click(move |_, window, cx| pick(ix, window, cx))
                    })
                    .into_any_element()
                })
                .collect();
            let (children, positions) = with_group_headers(&options, rows, cx);

            let move_highlight = {
                let (highlighted, scroll) = (highlighted.clone(), scroll.clone());
                move |to: Option<usize>, cx: &mut App| {
                    highlighted.update(cx, |value, cx| {
                        *value = to;
                        cx.notify();
                    });
                    scroll_to_option(&scroll, &positions, to);
                }
            };
            let (next_move, prev_move, type_move) = (
                move_highlight.clone(),
                move_highlight.clone(),
                move_highlight,
            );
            let (next_options, prev_options, type_options) =
                (options.clone(), options.clone(), options.clone());
            let (next_state, prev_state, confirm_state) = (
                highlighted.clone(),
                highlighted.clone(),
                highlighted.clone(),
            );
            let (dismiss, dismiss_focus) = (floating.clone(), trigger_focus.clone());
            let confirm_pick = pick.clone();
            let type_ahead = type_ahead.clone();

            let surface = floating_surface(cx)
                .id(child_id(&self.id, "list"))
                .occlude()
                .track_focus(&floating.focus)
                .key_context(MENU_CONTEXT)
                .when_some(width, |this, width| this.min_w(width))
                .p(px(4.))
                .text_size(self.size.text_size())
                .role(gpui::accesskit::Role::ListBox)
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .on_action(move |_: &Dismiss, window, cx| {
                    dismiss.set_open(false, window, cx);
                    window.focus(&dismiss_focus, cx);
                })
                .on_action(move |_: &SelectNext, _, cx| {
                    let from = *next_state.read(cx);
                    next_move(next_enabled(&next_options, from, true), cx);
                })
                .on_action(move |_: &SelectPrevious, _, cx| {
                    let from = *prev_state.read(cx);
                    prev_move(next_enabled(&prev_options, from, false), cx);
                })
                .on_action(move |_: &Confirm, window, cx| {
                    if let Some(ix) = *confirm_state.read(cx) {
                        confirm_pick(ix, window, cx);
                    }
                })
                .on_key_down(move |event, _, cx| {
                    let found = type_ahead.update(cx, |state, _| state.push(event, &type_options));
                    if found.is_some() {
                        type_move(found, cx);
                    }
                })
                .child(scroll_list(
                    child_id(&self.id, "rows"),
                    Some(&scroll),
                    children,
                ));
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
                .children(list),
        )
        .full_width(self.full_width)
        .label_opt(self.show_label.then_some(self.label))
        .description_opt(self.description)
        .error_opt(self.error)
    }
}
