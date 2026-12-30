use crate::gallery::Page;

/// A short example of each component, shown under its preview. Kept by hand, so it shows the
/// usual call rather than every option the page wires up.
pub fn snippet(page: Page) -> &'static str {
    match page {
        Page::Button => {
            r#"Button::new("save", "Save changes")
    .variant(Variant::Solid)
    .color(Color::Primary)
    .start_icon(IconName::Plus)
    .on_click(|_, _, cx| save(cx))

// Icon-only buttons take their label up front. It becomes the tooltip.
Button::icon_only("settings", IconName::Settings, "Settings")"#
        }
        Page::Checkbox => {
            r#"Checkbox::new("terms", "Accept the terms")
    .show_label()
    .description("We'll only email you about your account.")
    .checked(self.accepted)
    .on_change(cx.listener(|this, value: &bool, _, cx| {
        this.accepted = *value;
        cx.notify();
    }))"#
        }
        Page::ColorPicker => {
            r#"ColorPicker::new("accent", "Accent")
    .show_label()
    .description("Used for buttons and links")
    .value(self.accent)
    .swatches([gpui::rgb(0xff0000), gpui::rgb(0x00e1ff), gpui::rgb(0xffffff)])
    .on_change(cx.listener(|this, color: &gpui::Hsla, _, cx| {
        this.accent = *color;
        cx.notify();
    }))"#
        }
        Page::Combobox => {
            r#"Combobox::new("language", "Language")
    .show_label()
    .placeholder("Search languages")
    .options([SelectOption::new("rust", "Rust"), SelectOption::new("go", "Go")])
    .selected(self.language.clone())
    .on_change(cx.listener(|this, value: &SharedString, _, cx| {
        this.language = Some(value.clone());
        cx.notify();
    }))

// Multi-select: picks show as chips under the field.
Combobox::new("languages", "Languages")
    .options(options)
    .selected_values(self.languages.clone())
    .on_values_change(cx.listener(|this, values: &Vec<SharedString>, _, cx| {
        this.languages = values.clone();
        cx.notify();
    }))"#
        }
        Page::DatePicker => {
            r#"DatePicker::new("due", "Due date")
    .show_label()
    .placeholder("Pick a date")
    .selected(self.due)
    .min(Date::today())
    .format(|date| format!("{}.{}.{}", date.day(), date.month(), date.year()).into())
    .on_change(cx.listener(|this, date: &Date, _, cx| {
        this.due = Some(*date);
        cx.notify();
    }))"#
        }
        Page::Input => {
            r#"// The text lives in an entity the app owns.
let name = cx.new(|cx| InputState::new(window, cx).placeholder("Ada Lovelace"));

Input::new(&name)
    .label("Name")
    .description("Shown on your profile.")
    .clearable(true)
    .error(taken.then_some("This name is already taken"))"#
        }
        Page::ScrubField => {
            r#"ScrubField::new("opacity", "Opacity")
    .value(self.opacity)
    .range(0., 100.)
    .suffix("%")
    .on_change(cx.listener(|this, value: &f64, _, cx| {
        this.opacity = *value;
        cx.notify();
    }))"#
        }
        Page::ListRow => {
            r#"ListRow::new("glow", "Glow")
    .start(Icon::new(IconName::Sparkles).size(px(14.)))
    .end(div().text_color(cx.theme().muted()).child("3"))
    .selected(self.selected == "glow")
    .on_click(cx.listener(|this, _, _, cx| {
        this.selected = "glow".into();
        cx.notify();
    }))"#
        }
        Page::NumberInput => {
            r#"NumberInput::new("gap", "Gap")
    .show_label()
    .value(self.gap)
    .range(0., 64.)
    .step(2.)
    .suffix("px")
    .on_change(cx.listener(|this, value: &f64, _, cx| {
        this.gap = *value;
        cx.notify();
    }))"#
        }
        Page::Radio => {
            r#"RadioGroup::new("plan", "Billing")
    .show_label()
    .options([
        RadioOption::new("monthly", "Monthly"),
        RadioOption::new("yearly", "Yearly").description("Two months free"),
    ])
    .selected(self.plan.clone())
    .on_change(cx.listener(|this, value: &SharedString, _, cx| {
        this.plan = value.clone();
        cx.notify();
    }))"#
        }
        Page::SegmentedControl => {
            r#"SegmentedControl::new("view", "View")
    .items([
        SegmentItem::new("list", "List").icon(IconName::List),
        SegmentItem::new("grid", "Grid").icon(IconName::Grid),
        SegmentItem::icon_only("calendar", IconName::Calendar, "Calendar"),
    ])
    .selected(self.view.clone())
    .on_change(cx.listener(|this, value: &SharedString, _, cx| {
        this.view = value.clone();
        cx.notify();
    }))"#
        }
        Page::Select => {
            r#"Select::new("language", "Language")
    .show_label()
    .group("Systems", [SelectOption::new("rust", "Rust"), SelectOption::new("zig", "Zig")])
    .group("Application", [SelectOption::new("python", "Python")])
    .selected(self.language.clone())
    .on_change(cx.listener(|this, value: &SharedString, _, cx| {
        this.language = Some(value.clone());
        cx.notify();
    }))

// selected_values makes it a multi-select.
Select::new("languages", "Languages")
    .options(options)
    .selected_values(self.languages.clone())
    .on_values_change(cx.listener(|this, values: &Vec<SharedString>, _, cx| {
        this.languages = values.clone();
        cx.notify();
    }))"#
        }
        Page::Slider => {
            r#"Slider::new("volume", "Volume")
    .show_label()
    .show_value(true)
    .value(self.volume)
    .range(0., 100.)
    .format(|value| format!("{value:.0}%").into())
    .on_change(cx.listener(|this, value: &f32, _, cx| {
        this.volume = *value;
        cx.notify();
    }))

// Two thumbs, with labeled marks under the track.
Slider::new("price", "Price range")
    .values(self.low, self.high)
    .labeled_mark(0., "$0")
    .labeled_mark(100., "$100")
    .on_values_change(cx.listener(|this, (low, high): &(f32, f32), _, cx| {
        (this.low, this.high) = (*low, *high);
        cx.notify();
    }))"#
        }
        Page::Switch => {
            r#"Switch::new("wifi", "Wi-Fi")
    .show_label()
    .description("Connect to known networks automatically.")
    .checked(self.wifi)
    .on_change(cx.listener(|this, value: &bool, _, cx| {
        this.wifi = *value;
        cx.notify();
    }))"#
        }
        Page::Textarea => {
            r#"let notes = cx.new(|cx| {
    InputState::new(window, cx)
        .placeholder("Write a few lines")
        .multiline(3, 6)
        .max_length(280)
});

Input::new(&notes).label("Notes").show_count(true)"#
        }
        Page::ToggleGroup => {
            r#"ToggleGroup::new("format", "Text style")
    .items([
        ToggleItem::new("bold", "Bold"),
        ToggleItem::new("italic", "Italic"),
    ])
    .selected(self.formats.clone())
    .on_change(cx.listener(|this, values: &Vec<SharedString>, _, cx| {
        this.formats = values.clone();
        cx.notify();
    }))"#
        }
        Page::Alert => {
            r#"Alert::new("Update available")
    .description("Restart to finish installing.")
    .color(Color::Primary)
    .on_close(|_, cx| dismiss(cx))"#
        }
        Page::Avatar => {
            r#"Avatar::new()
    .name("Ada Lovelace")

AvatarGroup::new()
    .max(4)
    .avatars(people.iter().map(|person| Avatar::new().name(person.name.clone())))"#
        }
        Page::Badge => {
            r#"Badge::new(Avatar::new().name("Ada Lovelace"))
    .content("5")
    .color(Color::Danger)"#
        }
        Page::Calendar => {
            r#"Calendar::new("calendar")
    .selected(self.date)
    .min(Date::today())
    .on_change(cx.listener(|this, date: &Date, _, cx| {
        this.date = Some(*date);
        cx.notify();
    }))"#
        }
        Page::Card => {
            r#"Card::new()
    .title("Storage")
    .description("42 GB of 128 GB used")
    .child(Progress::new("storage").value(Some(0.33)))
    .footer(Button::new("manage", "Manage").variant(Variant::Faded))"#
        }
        Page::Chip => {
            r#"Chip::new("rust", "Rust")
    .color(Color::Primary)
    .on_close(cx.listener(|this, _, _, cx| {
        this.tags.retain(|tag| tag != "Rust");
        cx.notify();
    }))"#
        }
        Page::Divider => r#"v_flex().child(top).child(Divider::new()).child(bottom)"#,
        Page::EmptyState => {
            r#"EmptyState::new("No messages")
    .description("New mail shows up here.")
    .icon(IconName::Inbox)"#
        }
        Page::Kbd => {
            r#"// gpui's keystroke spelling. "secondary" is Cmd on macOS and Ctrl elsewhere.
Kbd::new("secondary-k")
Kbd::new("ctrl-shift-p")"#
        }
        Page::Progress => {
            r#"Progress::new("upload")
    // None runs the indeterminate animation.
    .value(Some(0.42))"#
        }
        Page::Skeleton => r#"Skeleton::new().w(px(220.)).h(px(14.))"#,
        Page::Markdown => r#"Markdown::new("notes", self.notes.clone())"#,
        Page::Scrollbar => {
            r#"// The handle lives in your view: scroll: ScrollHandle::new()
div()
    .relative()
    .size_full()
    .child(
        div()
            .id("log")
            .size_full()
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            .children(lines),
    )
    .child(Scrollbar::new("log-scrollbar", &self.scroll))

// A gpui list takes one too.
Scrollbar::new("chat-scrollbar", &self.list_state)"#
        }
        Page::Spinner => r#"Spinner::new()"#,
        Page::SplitPane => {
            r#"SplitPane::new("split", Orientation::Horizontal, sidebar, editor)
    .default_split(0.3)
    .min_first(px(120.))
    .min_second(px(200.))"#
        }
        Page::Table => {
            r#"Table::new("people")
    .columns([
        TableColumn::new("name", "Name").sortable(),
        TableColumn::new("born", "Born").width(px(90.)).align_end(),
    ])
    .rows(self.people.iter().map(|person| person.id.clone()))
    .cell(|row, column, _, _| cell_text(row, column))
    .sort(self.sort.clone())
    .on_sort(cx.listener(|this, sort: &(SharedString, SortDirection), _, cx| {
        this.sort = Some(sort.clone());
        cx.notify();
    }))
    .selection_mode(SelectionMode::Multiple)
    .selected(self.selected.clone())
    .on_selection_change(cx.listener(|this, keys: &Vec<SharedString>, _, cx| {
        this.selected = keys.clone();
        cx.notify();
    }))"#
        }
        Page::Field => {
            r#"let topics = ToggleGroup::new("notify", "Notify me about")
    .items([
        ToggleItem::new("mentions", "Mentions"),
        ToggleItem::new("replies", "Replies"),
        ToggleItem::new("releases", "Releases"),
    ])
    .selected(self.topics.clone())
    .on_change(cx.listener(|this, values: &Vec<SharedString>, _, cx| {
        this.topics = values.clone();
        cx.notify();
    }));

Field::new(topics)
    .label("Notify me about")
    .description("Sent to your email")

// A settings line. The label goes to the control too, for screen readers.
Field::row("Start with the computer", |label| {
    Switch::new("autostart", label).checked(self.autostart)
})
.description("Starts in the tray when you log in")

// Input fills its width, so it needs one here.
Field::row("Name", |label| {
    div().w(px(160.)).child(Input::new(&self.name).aria_label(label))
})"#
        }
        Page::Icon => {
            r#"Icon::new(IconName::Settings)
    .color(cx.theme().muted())

// Stroke, solid or duotone for every icon at once. One icon can override it with .variant().
Theme::set_icon_variant(IconVariant::Solid, cx);"#
        }
        Page::TitleBar => {
            r#"// At the top of the window's content, inside Root.
TitleBar::new()
    .title("Notes")
    .center(Input::new(&self.search).size(ControlSize::Sm))
    .child(div().flex_1())
    .child(Button::icon_only("new-note", IconName::Plus, "New note"))

// .preview(true) draws it without acting on the window, like on this page."#
        }
        Page::Tree => {
            r#"Tree::new("files")
    .items([
        TreeItem::new("src", "src").children([
            TreeItem::new("main", "main.rs").icon(IconName::File),
        ]),
    ])
    .default_expanded(["src"])
    .selected(self.file.clone())
    .on_change(cx.listener(|this, key: &SharedString, _, cx| {
        this.file = Some(key.clone());
        cx.notify();
    }))"#
        }
        Page::Accordion => {
            r#"Accordion::new("settings")
    .variant(AccordionVariant::Bordered)
    .default_expanded("general")
    .item(AccordionItem::new("general", "General", "Name and language."))
    .item(AccordionItem::new("advanced", "Advanced", "Nothing here yet.").disabled(true))"#
        }
        Page::Breadcrumbs => {
            r#"Breadcrumbs::new("crumbs")
    .items([
        BreadcrumbItem::icon_only("home", IconName::Home, "Home"),
        BreadcrumbItem::new("projects", "Projects"),
        BreadcrumbItem::new("readme", "README.md"),
    ])
    .on_click(cx.listener(|this, key: &SharedString, _, cx| this.open(key, cx)))"#
        }
        Page::Pagination => {
            r#"Pagination::new("pages")
    .total(24)
    .page(self.page)
    .on_change(cx.listener(|this, page: &usize, _, cx| {
        this.page = *page;
        cx.notify();
    }))"#
        }
        Page::Sidebar => {
            r#"Sidebar::new()
    .child(
        SidebarSection::new()
            .title("Workspace")
            .child(SidebarItem::new("home", "Home").icon(IconName::Home).selected(true))
            .child(SidebarItem::new("inbox", "Inbox").icon(IconName::Inbox)),
    )"#
        }
        Page::Steps => {
            r#"Steps::new("setup")
    .steps([
        Step::new("Account").description("Name and email"),
        Step::new("Workspace"),
        Step::new("Done"),
    ])
    .current(self.step)
    .on_change(cx.listener(|this, step: &usize, _, cx| {
        this.step = *step;
        cx.notify();
    }))"#
        }
        Page::Tabs => {
            r#"Tabs::new("tabs")
    .items([
        TabItem::new("overview", "Overview"),
        TabItem::new("files", "Files").icon(IconName::Folder),
    ])
    .selected(self.tab.clone())
    .on_change(cx.listener(|this, key: &SharedString, _, cx| {
        this.tab = key.clone();
        cx.notify();
    }))"#
        }
        Page::CommandPalette => {
            r#"// Bind your own shortcut to an action that sets palette_open.
CommandPalette::new("palette")
    .open(self.palette_open)
    .commands([
        Command::new("New file", |_, cx| new_file(cx))
            .group("File")
            .icon(IconName::Plus)
            .shortcut("secondary-n"),
        Command::new("Settings", |_, cx| open_settings(cx)).keywords("preferences"),
    ])
    .on_close(close_palette)"#
        }
        Page::ContextMenu => {
            r#"ContextMenu::new("area-menu", area)
    .items([
        MenuItem::new("Duplicate", |_, cx| duplicate(cx)).shortcut("Ctrl+D"),
        MenuItem::separator(),
        MenuItem::new("Delete", |_, cx| delete(cx)).danger(true),
    ])"#
        }
        Page::Drawer => {
            r#"Drawer::new("filters")
    .open(self.drawer_open)
    .placement(DrawerPlacement::Right)
    .title("Filters")
    .child(filters)
    .footer(Button::new("apply", "Apply"))
    .on_close(close_drawer)"#
        }
        Page::Dropdown => {
            r#"DropdownMenu::new("file-menu")
    .button(Button::new("file", "File"))
    .items([
        MenuItem::new("New file", |_, cx| new_file(cx)).shortcut("Ctrl+N"),
        MenuItem::checkbox("Show grid", self.show_grid, toggle_grid),
        MenuItem::submenu("Sort by", [
            MenuItem::radio("Name", self.sort == "name", sort_by_name),
            MenuItem::radio("Size", self.sort == "size", sort_by_size),
        ]),
    ])"#
        }
        Page::Modal => {
            r#"Modal::new("confirm-delete")
    .open(self.modal_open)
    .size(ModalSize::Sm)
    .title("Delete this project?")
    .footer(Button::new("delete", "Delete").color(Color::Danger))
    .on_close(close_modal)"#
        }
        Page::Popover => {
            r#"Popover::new("details")
    .trigger(Button::new("details-trigger", "Open popover"))
    .content(|_, _| div().w(px(240.)).child("Any content goes here."))"#
        }
        Page::Toast => {
            r#"toast(Toast::success("Settings saved"), cx);

toast(Toast::new("Message archived").action("Undo", |_, cx| restore(cx)), cx);

// Loading until the task finishes, then success or failure.
toast_promise(
    Toast::loading("Uploading files"),
    upload_task,
    |count| Toast::success(format!("Uploaded {count} files")),
    |error| Toast::danger("Upload failed").description(error.clone()),
    cx,
);"#
        }
        Page::Tooltip => {
            r#"div().id("save").tooltip(Tooltip::with_shortcut("Save", "Ctrl+S"))

div().id("storage").tooltip(Tooltip::rich(|_, _| storage_summary()))

// A fixed side instead of following the mouse.
AnchoredTooltip::new("side", Button::new("b", "Below"), "Shows below")
    .placement(TooltipPlacement::Bottom)"#
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Token {
    Keyword,
    Type,
    Function,
    String,
    Number,
    Comment,
}

const KEYWORDS: &[&str] = &[
    "as", "async", "await", "break", "const", "continue", "crate", "else", "enum", "false", "fn",
    "for", "if", "impl", "in", "let", "loop", "match", "mod", "move", "mut", "pub", "ref",
    "return", "self", "Self", "static", "struct", "super", "trait", "true", "type", "use", "where",
    "while",
];

/// Splits a Rust snippet into colored spans. Only covers what the snippets above use, it
/// isn't a full lexer: no raw strings, char literals or nested comments.
pub fn tokens(code: &str) -> Vec<(std::ops::Range<usize>, Token)> {
    let bytes = code.as_bytes();
    let mut spans = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        let start = i;
        let c = bytes[i];
        if code[i..].starts_with("//") {
            i = code[i..].find('\n').map_or(bytes.len(), |end| i + end);
            spans.push((start..i, Token::Comment));
        } else if c == b'"' {
            i += 1;
            while i < bytes.len() && bytes[i] != b'"' {
                i += if bytes[i] == b'\\' { 2 } else { 1 };
            }
            i = (i + 1).min(bytes.len());
            spans.push((start..i, Token::String));
        } else if c.is_ascii_digit() {
            while i < bytes.len() && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') {
                i += 1;
            }
            // A decimal point, but not the start of a method call like `0.max(..)`.
            if i + 1 < bytes.len() && bytes[i] == b'.' && bytes[i + 1].is_ascii_digit() {
                i += 1;
                while i < bytes.len() && bytes[i].is_ascii_digit() {
                    i += 1;
                }
            } else if i < bytes.len() && bytes[i] == b'.' && !is_ident_start(bytes.get(i + 1)) {
                i += 1;
            }
            spans.push((start..i, Token::Number));
        } else if is_ident_start(Some(&c)) {
            while i < bytes.len() && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') {
                i += 1;
            }
            let word = &code[start..i];
            let token = if KEYWORDS.contains(&word) {
                Some(Token::Keyword)
            } else if c.is_ascii_uppercase() {
                Some(Token::Type)
            } else if matches!(bytes.get(i), Some(b'(' | b'!')) {
                Some(Token::Function)
            } else {
                None
            };
            if let Some(token) = token {
                // A macro's `!` belongs to its name.
                if token == Token::Function && bytes.get(i) == Some(&b'!') {
                    i += 1;
                }
                spans.push((start..i, token));
            }
        } else {
            // Step over a whole character so ranges stay on UTF-8 boundaries.
            i += code[i..].chars().next().map_or(1, char::len_utf8);
        }
    }
    spans
}

fn is_ident_start(c: Option<&u8>) -> bool {
    c.is_some_and(|c| c.is_ascii_alphabetic() || *c == b'_')
}
