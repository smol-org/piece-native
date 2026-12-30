use gpui::{AnyElement, Context, IntoElement, SharedString, Window, div, prelude::*, px};
use piece_native::{
    Button, Checkbox, ColorPicker, Combobox, ControlSize, Date, DatePicker, Field, IconName, Input,
    InputVariant, NumberInput, Orientation, RadioGroup, RadioOption, Radius, ScrubField,
    SegmentItem, SegmentedControl, Select, SelectOption, Slider, Switch, ToggleGroup, ToggleItem,
    h_flex, v_flex,
};

use crate::gallery::{Gallery, Page};

const LANGUAGES: [(&str, &str); 8] = [
    ("rust", "Rust"),
    ("typescript", "TypeScript"),
    ("go", "Go"),
    ("zig", "Zig"),
    ("python", "Python"),
    ("kotlin", "Kotlin"),
    ("swift", "Swift"),
    ("elixir", "Elixir"),
];

// Fully saturated presets, the kind a lighting app would offer.
const SWATCHES: &[u32] = &[
    0xff0000, 0xff5500, 0xffc800, 0x00ff3c, 0x00e1ff, 0x0050ff, 0x7a00ff, 0xff00b4, 0xffffff,
];

pub fn render(g: &mut Gallery, _window: &mut Window, cx: &mut Context<Gallery>) -> AnyElement {
    let preview: AnyElement = match g.page {
        Page::Button => v_flex()
            .gap(px(16.))
            .child(
                h_flex()
                    .gap(px(10.))
                    .child(
                        Button::new("save", "Save changes")
                            .variant(g.props.variant)
                            .color(g.props.color)
                            .size(g.props.size)
                            .disabled(g.props.disabled)
                            .loading(g.props.loading),
                    )
                    .child(
                        Button::new("new", "New file")
                            .start_icon(IconName::Plus)
                            .variant(g.props.variant)
                            .color(g.props.color)
                            .size(g.props.size)
                            .disabled(g.props.disabled),
                    )
                    .child(
                        Button::new("next", "Continue")
                            .end_icon(IconName::ChevronRight)
                            .variant(g.props.variant)
                            .color(g.props.color)
                            .size(g.props.size)
                            .disabled(g.props.disabled),
                    )
                    .child(
                        Button::icon_only("settings", IconName::Settings, "Settings")
                            .variant(g.props.variant)
                            .color(g.props.color)
                            .size(g.props.size)
                            .disabled(g.props.disabled),
                    ),
            )
            .child(
                h_flex().gap(px(10.)).children(
                    [
                        piece_native::Variant::Solid,
                        piece_native::Variant::Faded,
                        piece_native::Variant::Outline,
                        piece_native::Variant::Ghost,
                        piece_native::Variant::Light,
                    ]
                    .into_iter()
                    .enumerate()
                    .map(|(ix, variant)| {
                        Button::new(("variant", ix), format!("{variant:?}"))
                            .variant(variant)
                            .color(g.props.color)
                            .size(g.props.size)
                    }),
                ),
            )
            .into_any_element(),
        Page::Checkbox => v_flex()
            .gap(px(12.))
            .child(
                Checkbox::new("terms", "Accept the terms")
                    .show_label()
                    .description("We'll only email you about your account.")
                    .checked(g.checked)
                    .indeterminate(g.props.indeterminate)
                    .color(g.props.color)
                    .size(g.props.size)
                    .disabled(g.props.disabled)
                    .on_change(cx.listener(|this, value: &bool, _, cx| {
                        this.checked = *value;
                        this.props.indeterminate = false;
                        cx.notify();
                    })),
            )
            .child(
                Checkbox::new("plain", "Without a description")
                    .show_label()
                    .checked(!g.checked)
                    .color(g.props.color)
                    .size(g.props.size),
            )
            .into_any_element(),
        Page::Switch => v_flex()
            .gap(px(14.))
            .child(
                Switch::new("wifi", "Wi-Fi")
                    .show_label()
                    .description("Connect to known networks automatically.")
                    .checked(g.checked)
                    .color(g.props.color)
                    .size(g.props.size)
                    .disabled(g.props.disabled)
                    .on_change(cx.listener(|this, value: &bool, _, cx| {
                        this.checked = *value;
                        cx.notify();
                    })),
            )
            .child(
                Switch::new("bluetooth", "Bluetooth")
                    .show_label()
                    .checked(!g.checked)
                    .color(g.props.color)
                    .size(g.props.size)
                    .disabled(g.props.disabled)
                    .on_change(cx.listener(|this, value: &bool, _, cx| {
                        this.checked = !*value;
                        cx.notify();
                    })),
            )
            .into_any_element(),
        Page::Radio => RadioGroup::new("plan", "Billing")
            .show_label()
            .options([
                RadioOption::new("monthly", "Monthly").description("Billed every month"),
                RadioOption::new("yearly", "Yearly").description("Two months free"),
                RadioOption::new("lifetime", "Lifetime").disabled(true),
            ])
            .selected(g.radio.clone())
            .orientation(if g.props.horizontal {
                Orientation::Horizontal
            } else {
                Orientation::Vertical
            })
            .color(g.props.color)
            .size(g.props.size)
            .disabled(g.props.disabled)
            .on_change(cx.listener(|this, value: &SharedString, _, cx| {
                this.radio = value.clone();
                cx.notify();
            }))
            .into_any_element(),
        Page::Field => {
            let topics = ToggleGroup::new("notify", "Notify me about")
                .items([
                    ToggleItem::new("mentions", "Mentions"),
                    ToggleItem::new("replies", "Replies"),
                    ToggleItem::new("releases", "Releases"),
                ])
                .selected(g.notify.clone())
                .on_change(cx.listener(|this, values: &Vec<SharedString>, _, cx| {
                    this.notify = values.clone();
                    cx.notify();
                }));
            let field = Field::new(topics)
                .when(g.props.label, |this| this.label("Notify me about"))
                .when(g.props.description, |this| {
                    this.description("Sent to your email")
                })
                .error(g.props.invalid.then_some("Pick at least one"));
            v_flex()
                .gap(px(32.))
                .child(field)
                .child(
                    v_flex()
                        .gap(px(16.))
                        .child(
                            Field::row("Start with the computer", |label| {
                                Switch::new("autostart", label)
                                    .checked(g.checked)
                                    .on_change(cx.listener(|this, value: &bool, _, cx| {
                                        this.checked = *value;
                                        cx.notify();
                                    }))
                            })
                            .description("Starts in the tray when you log in"),
                        )
                        .child(Field::row("View", |label| {
                            SegmentedControl::new("field-view", label)
                                .size(ControlSize::Sm)
                                .items([
                                    SegmentItem::new("list", "List"),
                                    SegmentItem::new("grid", "Grid"),
                                    SegmentItem::new("calendar", "Calendar"),
                                ])
                                .selected(g.segment.clone())
                                .on_change(cx.listener(|this, value: &SharedString, _, cx| {
                                    this.segment = value.clone();
                                    cx.notify();
                                }))
                        }))
                        .child(Field::row("Name", |label| {
                            div()
                                .w(px(160.))
                                .child(Input::new(&g.name_input).aria_label(label))
                        })),
                )
                .into_any_element()
        }
        Page::Input => v_flex()
            .gap(px(16.))
            .max_w(px(420.))
            .child(
                Input::new(&g.name_input)
                    .label("Name")
                    .description("Shown on your profile.")
                    .size(g.props.size)
                    .disabled(g.props.disabled)
                    .clearable(true)
                    .error(g.props.invalid.then_some("This name is already taken")),
            )
            .child(
                Input::new(&g.search_input)
                    .label("Command search")
                    .prefix("/say")
                    .start_icon(IconName::Search)
                    .size(g.props.size)
                    .variant(InputVariant::Faded)
                    .disabled(g.props.disabled),
            )
            .child(
                Input::new(&g.password_input)
                    .label("Password")
                    .variant(InputVariant::Outline)
                    .size(g.props.size)
                    .disabled(g.props.disabled)
                    .reveal_toggle(true),
            )
            .into_any_element(),
        Page::Textarea => div()
            .max_w(px(480.))
            .child(
                Input::new(&g.notes_input)
                    .label("Notes")
                    .show_count(true)
                    .size(g.props.size)
                    .disabled(g.props.disabled)
                    .error(g.props.invalid.then_some("Notes can't be empty")),
            )
            .into_any_element(),
        Page::ScrubField => v_flex()
            .w(px(240.))
            .gap(px(6.))
            .child(
                ScrubField::new("width", "Width")
                    .value(g.scrub_width)
                    .range(0., 1920.)
                    .suffix("px")
                    .disabled(g.props.disabled)
                    .on_change(cx.listener(|this, value: &f64, _, cx| {
                        this.scrub_width = *value;
                        cx.notify();
                    })),
            )
            .child(
                ScrubField::new("opacity", "Opacity")
                    .value(g.scrub_opacity)
                    .range(0., 100.)
                    .suffix("%")
                    .disabled(g.props.disabled)
                    .on_change(cx.listener(|this, value: &f64, _, cx| {
                        this.scrub_opacity = *value;
                        cx.notify();
                    })),
            )
            .into_any_element(),
        Page::NumberInput => div()
            .max_w(px(220.))
            .child(
                NumberInput::new("gap", "Gap")
                    .show_label()
                    .value(g.number)
                    .range(0., 64.)
                    .step(2.)
                    .suffix("px")
                    .size(g.props.size)
                    .disabled(g.props.disabled)
                    .on_change(cx.listener(|this, value: &f64, _, cx| {
                        this.number = *value;
                        cx.notify();
                    })),
            )
            .into_any_element(),
        Page::Slider => v_flex()
            .gap(px(28.))
            .max_w(px(420.))
            .child(
                Slider::new("volume", "Volume")
                    .show_label()
                    .show_value(true)
                    .value(g.slider)
                    .range(0., 100.)
                    .step(1.)
                    .format(|value| format!("{value:.0}%").into())
                    .color(g.props.color)
                    .size(g.props.size)
                    .disabled(g.props.disabled)
                    .on_change(cx.listener(|this, value: &f32, _, cx| {
                        this.slider = *value;
                        cx.notify();
                    })),
            )
            .child(
                Slider::new("price", "Price range")
                    .show_label()
                    .show_value(true)
                    .values(g.range.0, g.range.1)
                    .range(0., 100.)
                    .step(5.)
                    .format(|value| format!("${value:.0}").into())
                    .labeled_mark(0., "$0")
                    .labeled_mark(50., "$50")
                    .labeled_mark(100., "$100")
                    .color(g.props.color)
                    .size(g.props.size)
                    .disabled(g.props.disabled)
                    .on_values_change(cx.listener(|this, value: &(f32, f32), _, cx| {
                        this.range = *value;
                        cx.notify();
                    })),
            )
            .child(
                Slider::new("quality", "Quality")
                    .show_label()
                    .value(g.number as f32)
                    .range(0., 64.)
                    .step(8.)
                    .step_marks()
                    .color(g.props.color)
                    .size(g.props.size)
                    .disabled(g.props.disabled)
                    .on_change(cx.listener(|this, value: &f32, _, cx| {
                        this.number = *value as f64;
                        cx.notify();
                    })),
            )
            .into_any_element(),
        Page::Select => div()
            .max_w(px(320.))
            .child({
                let select = Select::new("language", "Language")
                    .show_label()
                    .description("Grouped by where the language is mostly used.")
                    .full_width(true)
                    .group("Systems", system_languages())
                    .group("Application", app_languages())
                    .option(
                        SelectOption::new("cobol", "COBOL")
                            .description("Not today")
                            .disabled(true),
                    )
                    .size(g.props.size)
                    .disabled(g.props.disabled);
                if g.props.multiple {
                    select
                        .placeholder("Pick a few")
                        .selected_values(g.select_many.clone())
                        .on_values_change(cx.listener(|this, values: &Vec<SharedString>, _, cx| {
                            this.select_many = values.clone();
                            cx.notify();
                        }))
                } else {
                    select.selected(g.select.clone()).on_change(cx.listener(
                        |this, value: &SharedString, _, cx| {
                            this.select = Some(value.clone());
                            cx.notify();
                        },
                    ))
                }
            })
            .into_any_element(),
        Page::ColorPicker => h_flex()
            .items_start()
            .gap(px(24.))
            .child(
                ColorPicker::new("accent", "Accent")
                    .show_label()
                    .description("Used for buttons and links")
                    .value(g.color_value)
                    .size(g.props.size)
                    .swatches(SWATCHES.iter().map(|&hex| gpui::rgb(hex)))
                    .disabled(g.props.disabled)
                    .on_change(cx.listener(|this, color: &gpui::Hsla, _, cx| {
                        this.color_value = *color;
                        cx.notify();
                    })),
            )
            .child(div().size(px(64.)).rounded(px(10.)).bg(g.color_value))
            .into_any_element(),
        Page::Combobox => div()
            .max_w(px(320.))
            .child({
                let combobox = Combobox::new("language-search", "Language")
                    .show_label()
                    .placeholder("Search languages")
                    .options(
                        LANGUAGES
                            .iter()
                            .map(|(value, label)| SelectOption::new(*value, *label)),
                    )
                    .size(g.props.size)
                    .disabled(g.props.disabled);
                if g.props.multiple {
                    combobox
                        .selected_values(g.combobox_many.clone())
                        .on_values_change(cx.listener(|this, values: &Vec<SharedString>, _, cx| {
                            this.combobox_many = values.clone();
                            cx.notify();
                        }))
                } else {
                    combobox.selected(g.combobox.clone()).on_change(cx.listener(
                        |this, value: &SharedString, _, cx| {
                            this.combobox = Some(value.clone());
                            cx.notify();
                        },
                    ))
                }
            })
            .into_any_element(),
        Page::DatePicker => div()
            .max_w(px(280.))
            .child(
                DatePicker::new("due", "Due date")
                    .show_label()
                    .description("Dates before today can't be picked.")
                    .placeholder("Pick a date")
                    .selected(g.date)
                    .min(Date::today())
                    .full_width(true)
                    .size(g.props.size)
                    .disabled(g.props.disabled)
                    .error(g.props.invalid.then_some("Pick a weekday"))
                    .on_change(cx.listener(|this, value: &Date, _, cx| {
                        this.date = Some(*value);
                        cx.notify();
                    })),
            )
            .into_any_element(),
        Page::SegmentedControl => v_flex()
            .gap(px(16.))
            .items_start()
            .child(
                SegmentedControl::new("view", "View")
                    .size(g.props.size)
                    .color(g.props.color)
                    .items([
                        SegmentItem::new("list", "List").icon(IconName::List),
                        SegmentItem::new("grid", "Grid").icon(IconName::Grid),
                        SegmentItem::new("calendar", "Calendar").icon(IconName::Calendar),
                    ])
                    .selected(g.segment.clone())
                    .on_change(cx.listener(|this, value: &SharedString, _, cx| {
                        this.segment = value.clone();
                        cx.notify();
                    })),
            )
            .child(
                SegmentedControl::new("view-icons", "View")
                    .size(g.props.size)
                    .color(g.props.color)
                    .radius(Radius::Full)
                    .items([
                        SegmentItem::icon_only("list", IconName::List, "List"),
                        SegmentItem::icon_only("grid", IconName::Grid, "Grid"),
                        SegmentItem::icon_only("calendar", IconName::Calendar, "Calendar")
                            .disabled(true),
                    ])
                    .selected(g.segment.clone())
                    .on_change(cx.listener(|this, value: &SharedString, _, cx| {
                        this.segment = value.clone();
                        cx.notify();
                    })),
            )
            .into_any_element(),
        Page::ToggleGroup => v_flex()
            .gap(px(16.))
            .items_start()
            .child(
                ToggleGroup::new("format", "Text style")
                    .size(g.props.size)
                    .items([
                        ToggleItem::new("bold", "Bold"),
                        ToggleItem::new("italic", "Italic"),
                        ToggleItem::new("underline", "Underline"),
                    ])
                    .selected(g.toggles.clone())
                    .on_change(cx.listener(|this, values: &Vec<SharedString>, _, cx| {
                        this.toggles = values.clone();
                        cx.notify();
                    })),
            )
            .child(
                ToggleGroup::new("notify-icons", "Notify me about")
                    .size(g.props.size)
                    .items([
                        ToggleItem::icon_only("mentions", IconName::User, "Mentions"),
                        ToggleItem::icon_only("replies", IconName::Mail, "Replies"),
                        ToggleItem::icon_only("releases", IconName::Tag, "Releases"),
                    ])
                    .selected(g.notify.clone())
                    .on_change(cx.listener(|this, values: &Vec<SharedString>, _, cx| {
                        this.notify = values.clone();
                        cx.notify();
                    })),
            )
            .into_any_element(),
        _ => unreachable!("not an input page"),
    };
    preview
}

fn system_languages() -> impl Iterator<Item = SelectOption> {
    languages(&["rust", "go", "zig", "swift"])
}

fn app_languages() -> impl Iterator<Item = SelectOption> {
    languages(&["typescript", "python", "kotlin", "elixir"])
}

fn languages(values: &'static [&'static str]) -> impl Iterator<Item = SelectOption> {
    LANGUAGES
        .iter()
        .filter(move |(value, _)| values.contains(value))
        .map(|(value, label)| SelectOption::new(*value, *label))
}
