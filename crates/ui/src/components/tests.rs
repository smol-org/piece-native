//! Focus, keyboard and layout across components, driven through gpui's test window.

use std::{cell::RefCell, rc::Rc};

use gpui::{
    AnyElement, App, Bounds, Context, KeyUpEvent, Keystroke, Modifiers, Pixels, Render,
    TestAppContext, VisualTestContext, Window, div, prelude::*, px,
};

use super::*;

const LONG: &str = "A description that is much too long to fit on one line of a narrow container, so it has to wrap onto several of them.";

type Build = Rc<dyn Fn(&mut Window, &mut App) -> AnyElement>;

struct Page(Build);

impl Render for Page {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div().size_full().child((self.0)(window, cx))
    }
}

fn page<E: IntoElement + 'static>(
    cx: &mut TestAppContext,
    build: impl Fn(&mut Window, &mut App) -> E + 'static,
) -> &mut VisualTestContext {
    cx.update(|cx| {
        crate::init(cx);
        cx.set_reduce_motion(true);
    });
    let (_, cx) = cx.add_window_view(|_, _| {
        Page(Rc::new(move |window, cx| {
            build(window, cx).into_any_element()
        }))
    });
    cx.run_until_parked();
    cx
}

fn bounds(cx: &mut VisualTestContext, name: &'static str) -> Bounds<Pixels> {
    cx.debug_bounds(name)
        .unwrap_or_else(|| panic!("{name} isn't on screen"))
}

fn click(cx: &mut VisualTestContext, name: &'static str) {
    let at = bounds(cx, name).center();
    cx.simulate_click(at, Modifiers::default());
    cx.run_until_parked();
}

fn press(cx: &mut VisualTestContext, key: &'static str) {
    cx.simulate_keystrokes(key);
    cx.simulate_event(KeyUpEvent {
        keystroke: Keystroke::parse(key).unwrap(),
    });
    cx.run_until_parked();
}

fn focus_first(cx: &mut VisualTestContext) -> FocusHandle {
    cx.update(|window, cx| {
        window.focus_next(cx);
        window.focused(cx).expect("nothing takes focus")
    })
}

fn has_focus(cx: &mut VisualTestContext, focus: &FocusHandle) -> bool {
    cx.update(|window, _| focus.is_focused(window))
}

type Log<T> = Rc<RefCell<Vec<T>>>;

/// Collects what a component's callback reports: one handle for the callback, one to read.
fn log<T>() -> (Log<T>, Log<T>) {
    let log = Log::default();
    (log.clone(), log)
}

fn popover(disabled: bool) -> impl IntoElement {
    div().flex().child(
        div().debug_selector(|| "trigger".into()).child(
            Popover::new("popover")
                .trigger(Button::new("open", "Open").disabled(disabled))
                .content(|_, _| div().debug_selector(|| "content".into()).size(px(50.))),
        ),
    )
}

#[gpui::test]
fn popover_opens_and_closes_from_the_keyboard(cx: &mut TestAppContext) {
    for key in ["enter", "space"] {
        let cx = page(cx, |_, _| popover(false));
        let trigger = focus_first(cx);
        press(cx, key);
        assert!(cx.debug_bounds("content").is_some(), "{key}");
        assert!(!has_focus(cx, &trigger));
        press(cx, "escape");
        assert!(has_focus(cx, &trigger));
        press(cx, key);
        assert!(!has_focus(cx, &trigger));
    }
}

#[gpui::test]
fn keys_in_a_popover_do_not_close_it(cx: &mut TestAppContext) {
    let cx = page(cx, |_, _| popover(false));
    let trigger = focus_first(cx);
    press(cx, "enter");
    press(cx, "enter");
    press(cx, "space");
    assert!(!has_focus(cx, &trigger));
    assert!(cx.debug_bounds("content").is_some());
}

#[gpui::test]
fn a_disabled_trigger_opens_nothing(cx: &mut TestAppContext) {
    let cx = page(cx, |_, _| popover(true));
    click(cx, "trigger");
    assert!(cx.debug_bounds("content").is_none());
}

#[gpui::test]
fn a_disabled_menu_button_opens_nothing(cx: &mut TestAppContext) {
    let cx = page(cx, |_, _| {
        div().flex().child(
            div().debug_selector(|| "trigger".into()).child(
                DropdownMenu::new("menu")
                    .button(Button::new("open", "Open").disabled(true))
                    .item(MenuItem::new("One", |_, _| {})),
            ),
        )
    });
    click(cx, "trigger");
    assert!(cx.update(|window, cx| window.focused(cx).is_none()));
}

#[gpui::test]
fn menu_runs_from_the_keyboard_and_gives_focus_back(cx: &mut TestAppContext) {
    let (ran, seen) = log::<&str>();
    let cx = page(cx, move |_, _| {
        let (one, two) = (ran.clone(), ran.clone());
        DropdownMenu::new("menu")
            .button(Button::new("open", "Open"))
            .item(MenuItem::new("One", move |_, _| {
                one.borrow_mut().push("one")
            }))
            .item(MenuItem::new("Two", move |_, _| {
                two.borrow_mut().push("two")
            }))
    });
    let trigger = focus_first(cx);
    press(cx, "enter");
    assert!(seen.borrow().is_empty());
    press(cx, "down");
    press(cx, "down");
    press(cx, "enter");
    assert_eq!(*seen.borrow(), ["two"]);
    assert!(has_focus(cx, &trigger));
}

#[gpui::test]
fn a_plain_trigger_in_a_modal_keeps_the_surface_focused(cx: &mut TestAppContext) {
    let (ran, seen) = log::<()>();
    let cx = page(cx, move |_, _| {
        let ran = ran.clone();
        Modal::new("modal").open(true).child(
            DropdownMenu::new("menu")
                .trigger(div().debug_selector(|| "trigger".into()).size(px(20.)))
                .item(MenuItem::new("One", move |_, _| ran.borrow_mut().push(()))),
        )
    });
    click(cx, "trigger");
    press(cx, "down");
    press(cx, "enter");
    assert_eq!(seen.borrow().len(), 1);
}

#[gpui::test]
fn select_takes_arrow_keys_after_a_click(cx: &mut TestAppContext) {
    let (picked, seen) = log::<String>();
    let cx = page(cx, move |_, _| {
        let picked = picked.clone();
        div().debug_selector(|| "trigger".into()).child(
            Select::new("select", "Letter")
                .full_width(true)
                .options([SelectOption::new("a", "A"), SelectOption::new("b", "B")])
                .selected(Some("a"))
                .on_change(move |value, _, _| picked.borrow_mut().push(value.to_string())),
        )
    });
    click(cx, "trigger");
    press(cx, "down");
    press(cx, "enter");
    assert_eq!(*seen.borrow(), ["b"]);

    // A second press on the trigger closes it, and focus ends up on the trigger.
    let trigger = cx.update(|window, cx| window.focused(cx)).unwrap();
    click(cx, "trigger");
    assert!(!has_focus(cx, &trigger));
    click(cx, "trigger");
    assert!(has_focus(cx, &trigger));
}

#[gpui::test]
fn date_picker_takes_arrow_keys_after_a_click(cx: &mut TestAppContext) {
    let (picked, seen) = log::<Date>();
    let day = Date::new(2026, 3, 10).unwrap();
    let cx = page(cx, move |_, _| {
        let picked = picked.clone();
        div().debug_selector(|| "trigger".into()).child(
            DatePicker::new("date", "Due")
                .full_width(true)
                .selected(Some(day))
                .on_change(move |date, _, _| picked.borrow_mut().push(*date)),
        )
    });
    click(cx, "trigger");
    press(cx, "right");
    press(cx, "enter");
    assert_eq!(*seen.borrow(), [day.add_days(1)]);
}

#[gpui::test]
fn number_input_keeps_a_stepped_value_on_enter(cx: &mut TestAppContext) {
    let (changes, seen) = log::<f64>();
    let value = Rc::new(std::cell::Cell::new(5.));
    let cx = page(cx, move |_, _| {
        let (changes, value) = (changes.clone(), value.clone());
        div().debug_selector(|| "field".into()).child(
            NumberInput::new("number", "Number")
                .value(value.get())
                .range(0., 100.)
                .on_change(move |next, window, _| {
                    value.set(*next);
                    changes.borrow_mut().push(*next);
                    window.refresh();
                }),
        )
    });
    click(cx, "field");
    press(cx, "up");
    press(cx, "up");
    press(cx, "down");
    press(cx, "enter");
    assert_eq!(*seen.borrow(), [6., 7., 6.]);

    // Steps from what's typed, not from the last value that was committed.
    press(cx, "ctrl-a");
    cx.simulate_input("50");
    press(cx, "up");
    press(cx, "enter");
    assert_eq!(*seen.borrow(), [6., 7., 6., 51.]);
}

/// How far down the body starts, or how tall the element is, with a short and a long description.
fn grows_with_description<E: IntoElement + 'static>(
    cx: &mut TestAppContext,
    measure: fn(Bounds<Pixels>) -> Pixels,
    build: fn(&'static str) -> E,
) -> bool {
    let short = {
        let cx = page(cx, move |_, _| build("Short"));
        measure(bounds(cx, "measured"))
    };
    let cx = page(cx, move |_, _| build(LONG));
    measure(bounds(cx, "measured")) > short + px(10.)
}

#[gpui::test]
fn dialog_descriptions_wrap(cx: &mut TestAppContext) {
    // The panels are centered or full height, so the header is measured by the gap it leaves.
    fn marker() -> impl IntoElement {
        div().debug_selector(|| "measured".into()).h(px(10.))
    }
    assert!(grows_with_description(
        cx,
        |bounds| bounds.top(),
        |text| Drawer::new("drawer")
            .open(true)
            .title("Title")
            .description(text)
            .child(marker())
    ));
    assert!(grows_with_description(
        cx,
        |bounds| bounds.top(),
        |text| Modal::new("modal")
            .open(true)
            .title("Title")
            .description(text)
            .child(marker())
    ));
}

#[gpui::test]
fn choice_descriptions_wrap(cx: &mut TestAppContext) {
    assert!(grows_with_description(
        cx,
        |bounds| bounds.size.height,
        |text| div().flex().flex_col().w(px(200.)).child(
            div().debug_selector(|| "measured".into()).child(
                Checkbox::new("check", "Label")
                    .show_label()
                    .description(text)
            )
        )
    ));
    assert!(grows_with_description(
        cx,
        |bounds| bounds.size.height,
        |text| div().flex().flex_col().w(px(200.)).child(
            div().debug_selector(|| "measured".into()).child(
                RadioGroup::new("radio", "Plan")
                    .option(RadioOption::new("a", "Label").description(text))
            )
        )
    ));
}

#[gpui::test]
fn a_select_in_a_dialog_or_popover_takes_arrow_keys_after_a_click(cx: &mut TestAppContext) {
    fn select(picked: Log<String>) -> impl IntoElement {
        div().debug_selector(|| "select".into()).w(px(200.)).child(
            Select::new("select", "Letter")
                .full_width(true)
                .options([SelectOption::new("a", "A"), SelectOption::new("b", "B")])
                .selected(Some("a"))
                .on_change(move |value, _, _| picked.borrow_mut().push(value.to_string())),
        )
    }
    let (picked, seen) = log::<String>();
    for case in ["modal", "drawer", "popover"] {
        let picked = picked.clone();
        let cx = page(cx, move |_, _| {
            let picked = picked.clone();
            match case {
                "modal" => Modal::new(case)
                    .open(true)
                    .child(select(picked))
                    .into_any_element(),
                "drawer" => Drawer::new(case)
                    .open(true)
                    .child(select(picked))
                    .into_any_element(),
                _ => Popover::new(case)
                    .trigger(Button::new("open", "Open"))
                    .content(move |_, _| select(picked.clone()))
                    .into_any_element(),
            }
        });
        if case == "popover" {
            focus_first(cx);
            press(cx, "enter");
        }
        click(cx, "select");
        press(cx, "down");
        press(cx, "enter");
        assert_eq!(seen.borrow_mut().pop().as_deref(), Some("b"), "{case}");
    }
}

/// What a screen reader is told about the control named `label`, as JSON.
fn aria(cx: &mut VisualTestContext, label: &str) -> String {
    cx.simulate_accessibility_activation();
    cx.update(|window, _| window.refresh());
    cx.run_until_parked();
    let tree = cx
        .update(|window, _| window.debug_a11y_tree_json())
        .expect("accessibility is on");
    let at = tree
        .find(&format!("\"label\": \"{label}\""))
        .unwrap_or_else(|| panic!("nothing is named {label}"));
    let start = tree[..at].rfind("\"aria\"").unwrap();
    let end = at + tree[at..].find('}').unwrap();
    tree[start..end].to_string()
}

fn assert_aria(cx: &mut VisualTestContext, cases: &[(&str, &str)]) {
    for (label, expected) in cases {
        let found = aria(cx, label);
        assert!(
            found.contains(expected),
            "{label}: no {expected} in {found}"
        );
    }
}

#[gpui::test]
fn screen_readers_get_names_and_states(cx: &mut TestAppContext) {
    let cx = page(cx, |_, _| {
        div()
            .child(Switch::new("on", "Switch on").checked(true))
            .child(Switch::new("off", "Switch off"))
            .child(Checkbox::new("checked", "Checked").checked(true))
            .child(Checkbox::new("mixed", "Mixed").indeterminate(true))
            .child(
                Slider::new("slider", "Volume")
                    .range(0., 80.)
                    .value(40.)
                    .format(|value| format!("{value}%").into()),
            )
            .child(
                SegmentedControl::new("segments", "View")
                    .items([
                        SegmentItem::new("list", "List"),
                        SegmentItem::new("grid", "Grid"),
                    ])
                    .selected("list"),
            )
            .child(
                ToggleGroup::new("toggles", "Text style")
                    .items([
                        ToggleItem::new("bold", "Bold"),
                        ToggleItem::new("italic", "Italic"),
                    ])
                    .selected(["bold"]),
            )
            .child(
                RadioGroup::new("radio", "Billing")
                    .options([
                        RadioOption::new("month", "Monthly"),
                        RadioOption::new("year", "Yearly"),
                    ])
                    .selected("month"),
            )
            .child(
                Tabs::new("tabs")
                    .items([
                        TabItem::new("one", "Tab one"),
                        TabItem::new("two", "Tab two"),
                    ])
                    .selected("one"),
            )
            .child(
                Accordion::new("accordion")
                    .item(AccordionItem::new("open", "Section open", div()))
                    .item(AccordionItem::new("closed", "Section closed", div()))
                    .default_expanded("open"),
            )
            .child(
                Tree::new("tree")
                    .item(TreeItem::new("src", "src").child(TreeItem::new("lib", "lib.rs")))
                    .default_expanded(["src"])
                    .selected(Some("lib")),
            )
    });
    let (on, off) = ("\"toggled\": \"True\"", "\"toggled\": \"False\"");
    let (selected, unselected) = ("\"selected\": true", "\"selected\": false");
    let (expanded, collapsed) = ("\"expanded\": true", "\"expanded\": false");
    assert_aria(
        cx,
        &[
            ("Switch on", on),
            ("Switch off", off),
            ("Checked", on),
            ("Mixed", "\"toggled\": \"Mixed\""),
            ("Volume", "\"value\": \"40%\""),
            ("Volume", "\"max_numeric_value\": 80.0"),
            ("View", "\"role\": \"RadioGroup\""),
            ("List", on),
            ("Grid", off),
            ("Text style", "\"role\": \"Toolbar\""),
            ("Bold", on),
            ("Italic", off),
            ("Billing", "\"role\": \"RadioGroup\""),
            ("Monthly", on),
            ("Yearly", off),
            ("Tab one", selected),
            ("Tab two", unselected),
            ("Section open", expanded),
            ("Section closed", collapsed),
            ("src", expanded),
            ("src", unselected),
            ("lib.rs", selected),
        ],
    );
    assert!(!aria(cx, "lib.rs").contains("expanded"));
}

#[gpui::test]
fn screen_readers_get_open_lists_and_menus(cx: &mut TestAppContext) {
    let (expanded, collapsed) = ("\"expanded\": true", "\"expanded\": false");
    let select = page(cx, |_, _| {
        div().debug_selector(|| "trigger".into()).child(
            Select::new("select", "Letter")
                .full_width(true)
                .options([
                    SelectOption::new("a", "Alpha"),
                    SelectOption::new("b", "Beta"),
                ])
                .selected(Some("a")),
        )
    });
    assert_aria(
        select,
        &[("Letter", collapsed), ("Letter", "\"value\": \"Alpha\"")],
    );
    click(select, "trigger");
    assert_aria(
        select,
        &[
            ("Letter", expanded),
            ("Alpha", "\"selected\": true"),
            ("Beta", "\"selected\": false"),
        ],
    );

    let menu = page(cx, |_, _| {
        div().flex().child(
            div().debug_selector(|| "trigger".into()).child(
                DropdownMenu::new("menu")
                    .trigger(Button::new("open", "Open"))
                    .items([
                        MenuItem::checkbox("Grid lines", true, |_, _| {}),
                        MenuItem::radio("Small", false, |_, _| {}),
                        MenuItem::submenu("More", [MenuItem::new("Export", |_, _| {})]),
                    ]),
            ),
        )
    });
    click(menu, "trigger");
    assert_aria(
        menu,
        &[
            ("Grid lines", "\"toggled\": \"True\""),
            ("Small", "\"toggled\": \"False\""),
            ("More", collapsed),
        ],
    );
}

#[gpui::test]
fn labels_are_drawn_only_when_asked(cx: &mut TestAppContext) {
    fn width(cx: &mut TestAppContext, show: bool) -> Pixels {
        let cx = page(cx, move |_, _| {
            let switch = Switch::new("switch", "Wi-Fi");
            div()
                .flex()
                .child(div().debug_selector(|| "measured".into()).child(if show {
                    switch.show_label()
                } else {
                    switch
                }))
        });
        bounds(cx, "measured").size.width
    }
    // The track alone is 35px wide.
    assert_eq!(width(cx, false), px(35.));
    assert!(width(cx, true) > px(50.));
}

#[gpui::test]
fn a_field_row_keeps_the_control_at_the_right_edge(cx: &mut TestAppContext) {
    for text in ["Short", LONG] {
        let cx = page(cx, move |_, _| {
            div().w(px(300.)).child(
                div().debug_selector(|| "row".into()).child(
                    Field::row("Wi-Fi", |label| {
                        div()
                            .debug_selector(|| "control".into())
                            .child(Switch::new("wifi", label).checked(true))
                    })
                    .description(text),
                ),
            )
        });
        let (row, control) = (bounds(cx, "row"), bounds(cx, "control"));
        assert_eq!(row.size.width, px(300.));
        assert_eq!(control.right(), row.right());
        assert_eq!(control.size.width, px(35.));
        assert_aria(cx, &[("Wi-Fi", "\"toggled\": \"True\"")]);
    }
}

#[gpui::test]
fn fields_are_named_without_a_drawn_label(cx: &mut TestAppContext) {
    let cx = page(cx, |window, cx| {
        let state = window.use_keyed_state("state", cx, InputState::new);
        div()
            .child(Input::new(&state).aria_label("Nickname"))
            .child(NumberInput::new("gap", "Gap"))
            .child(NumberInput::new("width", "Width").show_label())
            .child(Combobox::new("language", "Language"))
            .child(DatePicker::new("due", "Due date"))
            .child(ColorPicker::new("accent", "Accent"))
    });
    assert_aria(
        cx,
        &[
            ("Nickname", "\"role\": \"TextInput\""),
            ("Gap", "\"role\": \"TextInput\""),
            ("Width", "\"role\": \"TextInput\""),
            ("Language", "\"role\": \"TextInput\""),
            ("Due date", "\"role\": \"DateInput\""),
            ("Accent", "\"role\": \"Group\""),
        ],
    );
}
