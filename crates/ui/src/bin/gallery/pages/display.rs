use std::time::Duration;

use gpui::SharedString;
use gpui::{AnyElement, ClipboardItem, Context, IntoElement, Window, div, prelude::*, px};
use piece_native::{
    ActiveTheme, Alert, Avatar, AvatarGroup, Badge, Button, Calendar, Card, Chip, CircularProgress,
    Color, ControlSize, Date, Divider, EmptyState, Icon, IconName, Input, InputState, Kbd, ListRow,
    Markdown, Orientation, Progress, Scrollbar, SelectionMode, Skeleton, SortDirection, Spinner,
    SplitPane, Table, TableColumn, Toast, Tree, TreeItem, Variant, h_flex, theme, toast, v_flex,
};

use crate::gallery::{Gallery, Page};
use crate::props;

const MARKDOWN: &str = "## What changed\n\nThe list now **keeps its place** when `items` changes. See [the notes](https://example.com).\n\n- Faster first draw\n- Fewer reads\n  1. from disk\n  2. from the network\n\n```rust\nlet list = List::new(items);\nlist.scroll_to(12);\n```\n\n| Before | After |\n|---|---|\n| 40 ms | 6 ms |\n\n> Measured on a laptop.";
const MARKDOWN_MORE: &str = "\n\nNothing else has to change in the code that uses it. The old name still works, and the next version takes it out.\n\n- What's selected above\n- stays selected";

pub fn render(g: &mut Gallery, window: &mut Window, cx: &mut Context<Gallery>) -> AnyElement {
    let preview: AnyElement = match g.page {
        Page::Card => h_flex()
            .gap(px(16.))
            .items_start()
            .child(
                div().w(px(320.)).child(
                    Card::new()
                        .title("Storage")
                        .description("42 GB of 128 GB used")
                        .header_end(Button::icon_only(
                            "card-more",
                            IconName::MoreHorizontal,
                            "More",
                        ))
                        .child(Progress::new("card-progress").value(Some(0.33)))
                        .footer(Button::new("card-manage", "Manage").variant(Variant::Faded)),
                ),
            )
            .child(
                div().w(px(260.)).child(
                    Card::new()
                        .shadow(true)
                        .child(
                            div()
                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                .child("Just a body"),
                        )
                        .child(
                            div()
                                .text_color(cx.theme().muted())
                                .child("No header or footer, with a shadow."),
                        ),
                ),
            )
            .into_any_element(),
        Page::Badge => h_flex()
            .gap(px(28.))
            .child(
                Badge::new(Avatar::new().name("Ada Lovelace").size(g.props.size))
                    .content("5")
                    .color(g.props.color),
            )
            .child(
                Badge::new(
                    Button::icon_only("bell", IconName::Bell, "Notifications")
                        .variant(Variant::Faded),
                )
                .color(g.props.color),
            )
            .child(
                Badge::new(
                    Avatar::new()
                        .name("Grace Hopper")
                        .size(g.props.size)
                        .color(Color::Secondary),
                )
                .content("99+")
                .color(g.props.color),
            )
            .into_any_element(),
        Page::Chip => {
            let chips = g.chips.clone();
            v_flex()
                .gap(px(14.))
                .child(h_flex().gap(px(8.)).flex_wrap().children(
                    chips.into_iter().enumerate().map(|(ix, label)| {
                        let remove = label.clone();
                        Chip::new(("chip", ix), label)
                            .variant(g.props.variant)
                            .color(g.props.color)
                            .size(g.props.size)
                            .on_close(cx.listener(move |this, _, _, cx| {
                                this.chips.retain(|chip| chip != &remove);
                                cx.notify();
                            }))
                    }),
                ))
                .child(
                    h_flex()
                        .gap(px(8.))
                        .child(
                            Chip::new("online", "Online")
                                .dot(true)
                                .color(Color::Success)
                                .size(g.props.size),
                        )
                        .child(
                            Chip::new("away", "Away")
                                .dot(true)
                                .color(Color::Warning)
                                .size(g.props.size),
                        )
                        .child(
                            Chip::new("rust", "Rust")
                                .start_icon(IconName::Layers)
                                .variant(g.props.variant)
                                .color(g.props.color)
                                .size(g.props.size),
                        ),
                )
                .into_any_element()
        }
        Page::Divider => v_flex()
            .gap(px(14.))
            .child("Above")
            .child(Divider::horizontal())
            .child(Divider::horizontal().label("or"))
            .child(
                h_flex()
                    .h(px(24.))
                    .gap(px(12.))
                    .child("Left")
                    .child(Divider::vertical())
                    .child("Right"),
            )
            .into_any_element(),
        Page::Progress => v_flex()
            .gap(px(20.))
            .max_w(px(420.))
            .child(
                Progress::new("upload")
                    .label("Uploading")
                    .show_value(true)
                    .value((!g.props.indeterminate).then_some(g.progress))
                    .color(g.props.color)
                    .size(g.props.size),
            )
            .child(
                h_flex()
                    .gap(px(16.))
                    .child(
                        CircularProgress::new("ring")
                            .value((!g.props.indeterminate).then_some(g.progress))
                            .color(g.props.color)
                            .show_value(true)
                            .diameter(px(44.)),
                    )
                    .child(
                        CircularProgress::new("ring-sm")
                            .value((!g.props.indeterminate).then_some(g.progress))
                            .color(g.props.color)
                            .diameter(px(24.)),
                    ),
            )
            .into_any_element(),
        Page::Skeleton => h_flex()
            .gap(px(14.))
            .items_start()
            .child(Skeleton::new().circle(px(40.)))
            .child(
                v_flex()
                    .flex_1()
                    .gap(px(8.))
                    .max_w(px(360.))
                    .child(Skeleton::new().width(px(180.)).height(px(14.)))
                    .child(Skeleton::new().height(px(10.)))
                    .child(Skeleton::new().width(px(240.)).height(px(10.))),
            )
            .into_any_element(),
        Page::Avatar => v_flex()
            .gap(px(18.))
            .child(
                h_flex()
                    .gap(px(12.))
                    .child(Avatar::new().name("Ada Lovelace").size(g.props.size))
                    .child(
                        Avatar::new()
                            .name("Linus")
                            .size(g.props.size)
                            .color(g.props.color),
                    )
                    .child(Avatar::new().size(g.props.size))
                    .child(
                        Avatar::new()
                            .name("Square Corners")
                            .square(true)
                            .size(g.props.size)
                            .color(Color::Secondary),
                    ),
            )
            .child(
                AvatarGroup::new().size(g.props.size).max(4).avatars(
                    [
                        "Ada Lovelace",
                        "Grace Hopper",
                        "Alan Turing",
                        "Edsger Dijkstra",
                        "Barbara Liskov",
                        "Ken Thompson",
                    ]
                    .into_iter()
                    .map(|name| Avatar::new().name(name).color(g.props.color)),
                ),
            )
            .into_any_element(),
        Page::Alert => v_flex()
            .gap(px(12.))
            .when(g.alert_visible, |this| {
                this.child(
                    Alert::new("Update available")
                        .description("Version 2.4 fixes the sync issue from last week.")
                        .color(g.props.color)
                        .variant(g.props.variant)
                        .child(
                            Button::new("alert-update", "Update now")
                                .size(ControlSize::Sm)
                                .color(g.props.color)
                                .variant(Variant::Solid),
                        )
                        .on_close(cx.listener(|this, _, _, cx| {
                            this.alert_visible = false;
                            cx.notify();
                        })),
                )
            })
            .child(
                Alert::new("Saved")
                    .color(Color::Success)
                    .variant(g.props.variant),
            )
            .child(
                Alert::new("Disk almost full")
                    .description("Less than 2 GB left.")
                    .color(Color::Warning)
                    .variant(g.props.variant),
            )
            .child(
                Alert::new("Couldn't connect")
                    .description("Check that the server is running.")
                    .color(Color::Danger)
                    .variant(g.props.variant),
            )
            .into_any_element(),
        Page::EmptyState => EmptyState::new("No messages yet")
            .icon(IconName::Inbox)
            .description("When someone writes to you, it shows up here.")
            .child(
                Button::new("empty-compose", "Write one")
                    .color(Color::Primary)
                    .start_icon(IconName::Edit),
            )
            .child(Button::new("empty-refresh", "Refresh").variant(Variant::Ghost))
            .into_any_element(),
        Page::Markdown => {
            let words = window.use_keyed_state("markdown-words", cx, |_, _| 0usize);
            let count = *words.read(cx);
            let reply = window.use_keyed_state("markdown-reply", cx, |window, cx| {
                InputState::new(window, cx)
                    .placeholder("Type, select text above, click away, type on")
            });
            let total = MARKDOWN_MORE.split_inclusive(' ').count();
            let arrived: Vec<_> = MARKDOWN_MORE.split_inclusive(' ').take(count).collect();
            v_flex()
                .gap(px(16.))
                .child(Markdown::new(
                    "markdown",
                    format!("{MARKDOWN}{}", arrived.concat()),
                ))
                .child(
                    h_flex().child(
                        Button::new("markdown-more", "Let more arrive")
                            .disabled(count > 0 && count < total)
                            .variant(Variant::Faded)
                            .on_click(move |_, _, cx| {
                                words.update(cx, |words, cx| {
                                    *words = 1;
                                    cx.notify();
                                    cx.spawn(async move |words, cx| {
                                        for _ in 1..total {
                                            // Slow, so there's time to select something meanwhile.
                                            cx.background_executor()
                                                .timer(Duration::from_millis(300))
                                                .await;
                                            let shown = words.update(cx, |words, cx| {
                                                *words += 1;
                                                cx.notify();
                                            });
                                            if shown.is_err() {
                                                break;
                                            }
                                        }
                                    })
                                    .detach();
                                })
                            }),
                    ),
                )
                .child(Input::new(&reply))
                .into_any_element()
        }
        Page::Scrollbar => {
            let scroll = window
                .use_keyed_state("scrollbar-demo", cx, |_, _| gpui::ScrollHandle::new())
                .read(cx)
                .clone();
            div()
                .relative()
                .h(px(200.))
                .w_full()
                .child(
                    v_flex()
                        .id("scrollbar-rows")
                        .size_full()
                        .overflow_y_scroll()
                        .track_scroll(&scroll)
                        .children(
                            (1..=40).map(|n| ListRow::new(("row", n as u64), format!("Row {n}"))),
                        ),
                )
                .child(Scrollbar::new("scrollbar", &scroll))
                .into_any_element()
        }
        Page::Spinner => h_flex()
            .gap(px(20.))
            .text_color(cx.theme().color(g.props.color))
            .child(Spinner::new().size(ControlSize::Sm))
            .child(Spinner::new().size(ControlSize::Md))
            .child(Spinner::new().size(ControlSize::Lg))
            .child(Spinner::new().pixels(px(28.)))
            .into_any_element(),
        Page::Calendar => h_flex()
            .gap(px(24.))
            .items_start()
            .child(
                Calendar::new("calendar")
                    .selected(g.date)
                    .on_change(cx.listener(|this, value: &Date, _, cx| {
                        this.date = Some(*value);
                        cx.notify();
                    })),
            )
            .child(
                v_flex()
                    .gap(px(4.))
                    .child(
                        div()
                            .text_size(theme::TEXT_SM)
                            .text_color(cx.theme().muted())
                            .child("Selected"),
                    )
                    .child(
                        g.date
                            .map(|date| date.to_string())
                            .unwrap_or_else(|| "Nothing yet".into()),
                    ),
            )
            .into_any_element(),
        Page::Kbd => h_flex()
            .gap(px(16.))
            .child(Kbd::new("secondary-k"))
            .child(Kbd::new("ctrl-shift-p"))
            .child(Kbd::new("alt-enter"))
            .child(Kbd::new("escape"))
            .child(Kbd::new("up-down"))
            .into_any_element(),
        Page::SplitPane => div()
            .h(px(320.))
            .rounded(theme::radius::LG)
            .border_1()
            .border_color(cx.theme().colors.border)
            .overflow_hidden()
            .child(
                SplitPane::new(
                    "split",
                    Orientation::Horizontal,
                    pane("Sidebar", cx.theme().muted()),
                    SplitPane::new(
                        "split-inner",
                        Orientation::Vertical,
                        pane("Editor", cx.theme().muted()),
                        pane("Terminal", cx.theme().muted()),
                    )
                    .default_split(0.65),
                )
                .default_split(0.3)
                .min_first(px(120.))
                .min_second(px(200.)),
            )
            .into_any_element(),
        Page::Table => table(g, cx).into_any_element(),
        Page::ListRow => {
            let rows = [
                ("glow", "Glow", IconName::Sparkles, "3", 0),
                ("waves", "Waves", IconName::Waves, "2", 0),
                ("fire", "Fire", IconName::Fire, "", 1),
                ("night", "Night light", IconName::Moon, "", 0),
            ];
            let muted = cx.theme().muted();
            v_flex()
                .gap(px(2.))
                .children(rows.into_iter().map(|(id, label, icon, count, depth)| {
                    ListRow::new(id, label)
                        .start(Icon::new(icon).size(px(14.)))
                        .when(!count.is_empty(), |row| {
                            row.end(div().text_color(muted).child(count))
                        })
                        .when(id == "night", |row| row.detail("Off until sunset"))
                        .depth(depth)
                        .selected(g.list_selected == id)
                        .dimmed(id == "night")
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.list_selected = id.into();
                            cx.notify();
                        }))
                }))
                .into_any_element()
        }
        Page::Icon => icons(g, cx),
        Page::Tree => div()
            .w(px(280.))
            .child(
                Tree::new("files")
                    .items([
                        TreeItem::new("src", "src").children([
                            TreeItem::new("main", "main.rs").icon(IconName::File),
                            TreeItem::new("lib", "lib.rs").icon(IconName::File),
                            TreeItem::new("components", "components").children([
                                TreeItem::new("button", "button.rs").icon(IconName::File),
                                TreeItem::new("tree", "tree.rs").icon(IconName::File),
                            ]),
                        ]),
                        TreeItem::new("assets", "assets").children([
                            TreeItem::new("fonts", "fonts"),
                            TreeItem::new("icons", "icons"),
                        ]),
                        TreeItem::new("cargo", "Cargo.toml").icon(IconName::File),
                    ])
                    .default_expanded(["src"])
                    .selected(g.tree_selected.clone())
                    .on_change(cx.listener(|this, key: &SharedString, _, cx| {
                        this.tree_selected = Some(key.clone());
                        cx.notify();
                    })),
            )
            .into_any_element(),
        _ => unreachable!("not a display page"),
    };
    preview
}

/// Every built-in icon in the current look, filtered by name. A click copies the enum path.
fn icons(g: &Gallery, cx: &mut Context<Gallery>) -> AnyElement {
    let query = g.icon_filter.read(cx).value().to_lowercase();
    let size = px(props::icon_size(g.props.size));
    let theme = cx.theme();
    let (muted, hover) = (theme.muted(), theme.hover());
    let tiles: Vec<_> = IconName::ALL
        .iter()
        .copied()
        .map(|name| (name, format!("{name:?}")))
        .filter(|(name, label)| {
            label.to_lowercase().contains(&query) || name.file_name().contains(&query)
        })
        .enumerate()
        .map(|(ix, (name, label))| {
            let path = format!("IconName::{label}");
            v_flex()
                .id(("icon-tile", ix))
                .w(px(96.))
                .h(px(72.))
                .gap(px(8.))
                .items_center()
                .justify_center()
                .rounded(theme::radius::MD)
                .cursor_pointer()
                .hover(move |style| style.bg(hover))
                .role(gpui::accesskit::Role::Button)
                .aria_label(label.clone())
                .child(Icon::new(name).size(size))
                .child(
                    div()
                        .max_w_full()
                        .px(px(4.))
                        .truncate()
                        .text_size(theme::TEXT_XS)
                        .text_color(muted)
                        .child(label),
                )
                .on_click(move |_, _, cx| {
                    cx.write_to_clipboard(ClipboardItem::new_string(path.clone()));
                    toast(Toast::new(format!("Copied {path}")), cx);
                })
        })
        .collect();
    let empty = tiles.is_empty();
    v_flex()
        .gap(px(16.))
        .child(
            h_flex()
                .gap(px(12.))
                .child(
                    div().w(px(240.)).child(
                        Input::new(&g.icon_filter)
                            .size(ControlSize::Sm)
                            .start_icon(IconName::Search)
                            .clearable(true),
                    ),
                )
                .child(
                    div()
                        .text_size(theme::TEXT_SM)
                        .text_color(muted)
                        .child("Click one to copy its name."),
                ),
        )
        .when(empty, |this| {
            this.child(div().text_color(muted).child("No icon matches."))
        })
        .child(h_flex().flex_wrap().gap(px(4.)).children(tiles))
        .into_any_element()
}

fn pane(title: &'static str, muted: gpui::Hsla) -> impl IntoElement {
    div()
        .size_full()
        .flex()
        .items_center()
        .justify_center()
        .text_size(theme::TEXT_SM)
        .text_color(muted)
        .child(title)
}

const PEOPLE: [(&str, &str, &str, u32); 8] = [
    ("ada", "Ada Lovelace", "Analyst", 1815),
    ("alan", "Alan Turing", "Cryptanalyst", 1912),
    ("barbara", "Barbara Liskov", "Professor", 1939),
    ("edsger", "Edsger Dijkstra", "Professor", 1930),
    ("grace", "Grace Hopper", "Rear admiral", 1906),
    ("ken", "Ken Thompson", "Engineer", 1943),
    ("margaret", "Margaret Hamilton", "Director", 1936),
    ("dennis", "Dennis Ritchie", "Engineer", 1941),
];

fn table(g: &Gallery, cx: &mut Context<Gallery>) -> impl IntoElement {
    let mut rows: Vec<_> = PEOPLE.iter().collect();
    if let Some((column, direction)) = &g.table_sort {
        rows.sort_by(|a, b| match column.as_ref() {
            "born" => a.3.cmp(&b.3),
            "role" => a.2.cmp(b.2),
            _ => a.1.cmp(b.1),
        });
        if *direction == SortDirection::Descending {
            rows.reverse();
        }
    }
    Table::new("people")
        .columns([
            TableColumn::new("name", "Name").sortable(),
            TableColumn::new("role", "Role").sortable(),
            TableColumn::new("born", "Born")
                .width(px(90.))
                .sortable()
                .align_end(),
        ])
        .rows(rows.iter().map(|person| person.0))
        .cell(|row, column, _, _| {
            let person = PEOPLE.iter().find(|person| person.0 == row.as_ref());
            let text: SharedString = match (person, column.as_ref()) {
                (Some(person), "name") => person.1.into(),
                (Some(person), "role") => person.2.into(),
                (Some(person), "born") => person.3.to_string().into(),
                _ => SharedString::default(),
            };
            text
        })
        .sort(g.table_sort.clone())
        .on_sort(
            cx.listener(|this, sort: &(SharedString, SortDirection), _, cx| {
                this.table_sort = Some(sort.clone());
                cx.notify();
            }),
        )
        .selection_mode(if g.props.multiple {
            SelectionMode::Multiple
        } else {
            SelectionMode::Single
        })
        .selected(g.table_selected.clone())
        .on_selection_change(cx.listener(|this, keys: &Vec<SharedString>, _, cx| {
            this.table_selected = keys.clone();
            cx.notify();
        }))
        .on_row_action(|key, _, cx| {
            toast(Toast::new(format!("Opened {key}")), cx);
        })
        .striped(true)
        .max_height(px(280.))
}
