use std::rc::Rc;

use gpui::{
    AnyElement, App, Context, ElementId, Entity, Focusable, IntoElement, MouseButton, RenderOnce,
    ScrollHandle, SharedString, Styled, Subscription, Window, div, prelude::*, px,
};

use crate::{
    components::{
        ChangeHandler, Chip, Dismiss, Field, floating_surface,
        input::{self, Input, InputEvent, InputState, InputVariant},
        pop_in,
        popover::{Placement, anchored_layer, track_layer},
        presence,
        select::{
            SelectOption, next_enabled, option_row, scroll_list, scroll_to_option,
            with_group_headers,
        },
    },
    icon::{Icon, IconName},
    motion::child_id,
    theme::{ActiveTheme, Size},
    util::{BoundsCell, h_flex, measure, v_flex},
};

/// A text field that filters a list as you type. Pick one with `selected` and `on_change`,
/// or several with `selected_values` and `on_values_change`, shown as chips under the field.
#[derive(IntoElement)]
pub struct Combobox {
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
    empty_text: SharedString,
    on_change: Option<ChangeHandler<SharedString>>,
    on_values_change: Option<ChangeHandler<Vec<SharedString>>>,
}

struct ComboState {
    input: Entity<InputState>,
    open: bool,
    // None until the next render picks the first enabled option for the current filter.
    highlighted: Option<usize>,
    scroll: ScrollHandle,
    // Refreshed every render so the subscription below always sees the latest props.
    filtered: Vec<SelectOption>,
    values: Vec<SharedString>,
    multiple: bool,
    on_change: Option<ChangeHandler<SharedString>>,
    on_values_change: Option<ChangeHandler<Vec<SharedString>>>,
    field: BoundsCell,
    // Events arrive after the update that emitted them, so a value set by the combobox
    // itself would otherwise reopen the list.
    ignore_next_change: bool,
    _subscription: Subscription,
}

impl ComboState {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let input = cx.new(|cx| InputState::new(window, cx));
        let subscription = cx.subscribe_in(&input, window, |this, _, event, window, cx| {
            match event {
                InputEvent::Change(_) if this.ignore_next_change => this.ignore_next_change = false,
                InputEvent::Change(_) | InputEvent::Focus => {
                    this.open = true;
                    this.highlighted = None;
                }
                InputEvent::Blur => this.open = false,
                InputEvent::Submit => {
                    if let Some(ix) = this.highlighted {
                        this.pick(ix, window, cx);
                    }
                }
            }
            cx.notify();
        });
        Self {
            input,
            open: false,
            highlighted: None,
            scroll: ScrollHandle::new(),
            filtered: Vec::new(),
            values: Vec::new(),
            multiple: false,
            on_change: None,
            on_values_change: None,
            field: BoundsCell::default(),
            ignore_next_change: false,
            _subscription: subscription,
        }
    }

    fn pick(&mut self, ix: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(option) = self
            .filtered
            .get(ix)
            .filter(|option| !option.disabled)
            .cloned()
        else {
            return;
        };
        if self.multiple {
            let mut next = self.values.clone();
            match next.iter().position(|value| value == &option.value) {
                Some(at) => {
                    next.remove(at);
                }
                None => next.push(option.value.clone()),
            }
            // Clear the query for the next pick and keep the list open. The click blurred the
            // field on its way down, so take focus back.
            self.set_text(SharedString::default(), cx);
            let handle = self.input.read(cx).focus_handle(cx);
            window.focus(&handle, cx);
            if let Some(on_values_change) = self.on_values_change.clone() {
                on_values_change(&next, window, cx);
            }
        } else {
            self.open = false;
            self.set_text(option.label.clone(), cx);
            if let Some(on_change) = self.on_change.clone() {
                on_change(&option.value, window, cx);
            }
        }
        cx.notify();
    }

    fn set_text(&mut self, text: SharedString, cx: &mut Context<Self>) {
        if *self.input.read(cx).value() == text {
            return;
        }
        self.ignore_next_change = true;
        self.input.update(cx, |input, cx| input.set_value(text, cx));
    }
}

impl Combobox {
    /// `label` names it for screen readers. It isn't drawn until `show_label`.
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            show_label: false,
            description: None,
            error: None,
            placeholder: "Search".into(),
            options: Vec::new(),
            values: Vec::new(),
            multiple: false,
            variant: InputVariant::Flat,
            size: Size::Md,
            disabled: false,
            empty_text: "No results".into(),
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

    /// Makes it a multi-select with these values picked.
    pub fn selected_values(
        mut self,
        values: impl IntoIterator<Item = impl Into<SharedString>>,
    ) -> Self {
        self.multiple = true;
        self.values = values.into_iter().map(Into::into).collect();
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

    pub fn selected(mut self, value: Option<impl Into<SharedString>>) -> Self {
        self.values = value.map(Into::into).into_iter().collect();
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

    pub fn empty_text(mut self, text: impl Into<SharedString>) -> Self {
        self.empty_text = text.into();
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

impl RenderOnce for Combobox {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = window.use_keyed_state(child_id(&self.id, "state"), cx, ComboState::new);
        let input = state.read(cx).input.clone();
        let focused = input.read(cx).is_focused(window);
        let multiple = self.multiple;
        let selected_label = self
            .values
            .first()
            .filter(|_| !multiple)
            .and_then(|value| self.options.iter().find(|option| &option.value == value))
            .map(|option| option.label.clone());

        // Show the selected label while the field isn't being typed in. A multi-select shows
        // its picks as chips instead, so the field stays empty.
        if !focused {
            let wanted = selected_label.clone().unwrap_or_default();
            state.update(cx, |state, cx| state.set_text(wanted, cx));
        }
        input.update(cx, |input, cx| {
            input.set_placeholder(self.placeholder.clone(), cx)
        });

        let query = input.read(cx).value().to_lowercase();
        let showing_selection = selected_label
            .as_ref()
            .is_some_and(|label| label.to_lowercase() == query);
        let filtered: Vec<SelectOption> = self
            .options
            .iter()
            .filter(|option| {
                showing_selection
                    || query.is_empty()
                    || option.label.to_lowercase().contains(&query)
            })
            .cloned()
            .collect();
        let field = state.update(cx, |state, _| {
            state.filtered = filtered.clone();
            state.values = self.values.clone();
            state.multiple = multiple;
            state.on_change = self.on_change.clone();
            state.on_values_change = self.on_values_change.clone();
            let usable = state
                .highlighted
                .and_then(|ix| filtered.get(ix))
                .is_some_and(|option| !option.disabled);
            if !usable {
                state.highlighted = next_enabled(&filtered, None, true);
            }
            if !focused {
                state.open = false;
            }
            state.field.clone()
        });
        let (open, highlighted, scroll) = {
            let state = state.read(cx);
            (state.open, state.highlighted, state.scroll.clone())
        };
        let shown = presence(
            child_id(&self.id, "presence"),
            open && !self.disabled,
            window,
            cx,
        );
        // The list closes on the field's blur rather than an outside click, but it's tracked so a
        // Popover around the combobox lets clicks on it through.
        let list_bounds = window
            .use_keyed_state(child_id(&self.id, "list-bounds"), cx, |_, _| {
                BoundsCell::default()
            })
            .read(cx)
            .clone();
        track_layer(&list_bounds, shown.is_some(), window, cx);
        let muted = cx.theme().muted();

        let mut positions = Vec::new();
        let list = shown.map(|t| {
            let rows: Vec<AnyElement> = if filtered.is_empty() {
                vec![
                    div()
                        .px(px(8.))
                        .py(px(6.))
                        .text_color(muted)
                        .child(self.empty_text.clone())
                        .into_any_element(),
                ]
            } else {
                filtered
                    .iter()
                    .enumerate()
                    .map(|(ix, option)| {
                        let hover_state = state.clone();
                        let pick_state = state.clone();
                        let selected = self.values.contains(&option.value);
                        option_row(ix, option, selected, Some(ix) == highlighted, cx)
                            .when(!option.disabled, |this| {
                                this.on_hover(move |hovered, _, cx| {
                                    if *hovered {
                                        hover_state.update(cx, |state, cx| {
                                            state.highlighted = Some(ix);
                                            cx.notify();
                                        });
                                    }
                                })
                                // Mouse down, so the pick lands before the field's blur closes the list.
                                .on_mouse_down(
                                    MouseButton::Left,
                                    move |_, window, cx| {
                                        cx.stop_propagation();
                                        pick_state
                                            .update(cx, |state, cx| state.pick(ix, window, cx));
                                    },
                                )
                            })
                            .into_any_element()
                    })
                    .collect()
            };
            let rows = if filtered.is_empty() {
                rows
            } else {
                let (rows, row_positions) = with_group_headers(&filtered, rows, cx);
                positions = row_positions;
                rows
            };
            let width = field.get().map(|bounds| bounds.size.width);
            let surface = floating_surface(cx)
                .id(child_id(&self.id, "list"))
                .occlude()
                .when_some(width, |this, width| this.min_w(width))
                .p(px(4.))
                .text_size(self.size.text_size())
                .role(gpui::accesskit::Role::ListBox)
                .child(scroll_list(child_id(&self.id, "rows"), Some(&scroll), rows))
                .child(measure(list_bounds));
            anchored_layer(
                Placement::BottomStart,
                pop_in(surface, t, Placement::BottomStart.origin()),
            )
        });

        let (down_state, up_state, dismiss_state) = (state.clone(), state.clone(), state.clone());
        let (down_options, up_options) = (filtered.clone(), filtered);
        let (down_positions, up_positions) = (positions.clone(), positions);
        let chips = multiple.then(|| {
            let labels: Vec<(SharedString, SharedString)> = self
                .values
                .iter()
                .filter_map(|value| {
                    self.options
                        .iter()
                        .find(|option| &option.value == value)
                        .map(|option| (option.value.clone(), option.label.clone()))
                })
                .collect();
            h_flex()
                .flex_wrap()
                .gap(px(4.))
                .children(labels.into_iter().enumerate().map(|(ix, (value, label))| {
                    let values = self.values.clone();
                    let on_values_change = self.on_values_change.clone();
                    Chip::new(("picked", ix), label)
                        .size(Size::Sm)
                        .when(!self.disabled, |chip| {
                            chip.on_close(move |_, window, cx| {
                                let next: Vec<SharedString> =
                                    values.iter().filter(|v| **v != value).cloned().collect();
                                if let Some(handler) = on_values_change.as_ref() {
                                    handler(&next, window, cx);
                                }
                            })
                        })
                }))
        });
        let control = v_flex()
            .id(self.id.clone())
            .gap(px(6.))
            .w_full()
            .child(
                div()
                    .relative()
                    .on_action(move |_: &input::Down, _, cx| {
                        down_state.update(cx, |state, cx| {
                            state.open = true;
                            state.highlighted =
                                next_enabled(&down_options, state.highlighted, true);
                            scroll_to_option(&state.scroll, &down_positions, state.highlighted);
                            cx.notify();
                        })
                    })
                    .on_action(move |_: &input::Up, _, cx| {
                        up_state.update(cx, |state, cx| {
                            state.highlighted = next_enabled(&up_options, state.highlighted, false);
                            scroll_to_option(&state.scroll, &up_positions, state.highlighted);
                            cx.notify();
                        })
                    })
                    .on_action(move |_: &Dismiss, _, cx| {
                        dismiss_state.update(cx, |state, cx| {
                            state.open = false;
                            cx.notify();
                        })
                    })
                    .child(measure(field))
                    .child(
                        Input::new(&input)
                            .aria_label(self.label.clone())
                            .variant(self.variant)
                            .size(self.size)
                            .disabled(self.disabled)
                            .end_slot(
                                Icon::new(IconName::ChevronDown)
                                    .size(self.size.icon_size())
                                    .color(muted)
                                    .rotation(if open { 0.5 } else { 0. }),
                            ),
                    )
                    .children(list),
            )
            .children(chips);
        Field::new(control)
            .label_opt(self.show_label.then_some(self.label))
            .description_opt(self.description)
            .error_opt(self.error)
    }
}
