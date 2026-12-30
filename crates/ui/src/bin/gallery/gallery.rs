use std::collections::{HashMap, HashSet};

use gpui::{
    AnyElement, ClipboardItem, Context, Entity, FocusHandle, IntoElement, Render, SharedString,
    Window, actions, div, prelude::*, px,
};
use piece_native::{
    Accent, ActiveTheme, Button, Color, Command, CommandPalette, ControlSize, Date,
    DrawerPlacement, Icon, IconName, IconVariant, Input, InputEvent, InputState, Kbd, Root,
    SegmentItem, SegmentedControl, Select, SelectOption, Sidebar, SidebarItem, SortDirection,
    Switch, Theme, ThemePreference, TitleBar, Toast, Tooltip, Variant, h_flex, theme, toast,
    v_flex,
};

use crate::props::{self, COLORS, Prop, Props, SIZES, VARIANTS};

actions!(gallery, [OpenPalette, NextPage, PreviousPage]);

/// The gallery's own shortcuts, bound once at startup.
pub fn bind_keys(cx: &mut gpui::App) {
    let open = if cfg!(target_os = "macos") {
        "cmd-k"
    } else {
        "ctrl-k"
    };
    cx.bind_keys([
        gpui::KeyBinding::new(open, OpenPalette, None),
        gpui::KeyBinding::new("down", NextPage, Some(LIST_CONTEXT)),
        gpui::KeyBinding::new("up", PreviousPage, Some(LIST_CONTEXT)),
    ]);
}

use crate::{brand, pages};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Page {
    Button,
    Checkbox,
    ColorPicker,
    Combobox,
    DatePicker,
    Field,
    Input,
    NumberInput,
    Radio,
    ScrubField,
    SegmentedControl,
    Select,
    Slider,
    Switch,
    Textarea,
    ToggleGroup,
    Alert,
    Avatar,
    Badge,
    Calendar,
    Card,
    Chip,
    Divider,
    EmptyState,
    Icon,
    Kbd,
    ListRow,
    Markdown,
    Progress,
    Scrollbar,
    Skeleton,
    Spinner,
    SplitPane,
    Table,
    Tree,
    Accordion,
    Breadcrumbs,
    Pagination,
    Sidebar,
    Steps,
    Tabs,
    TitleBar,
    CommandPalette,
    ContextMenu,
    Drawer,
    Dropdown,
    Modal,
    Popover,
    Toast,
    Tooltip,
}

pub const GROUPS: &[(&str, &[Page])] = &[
    (
        "Inputs & Forms",
        &[
            Page::Button,
            Page::Checkbox,
            Page::ColorPicker,
            Page::Combobox,
            Page::DatePicker,
            Page::Field,
            Page::Input,
            Page::NumberInput,
            Page::Radio,
            Page::ScrubField,
            Page::SegmentedControl,
            Page::Select,
            Page::Slider,
            Page::Switch,
            Page::Textarea,
            Page::ToggleGroup,
        ],
    ),
    (
        "Display",
        &[
            Page::Alert,
            Page::Avatar,
            Page::Badge,
            Page::Calendar,
            Page::Card,
            Page::Chip,
            Page::Divider,
            Page::EmptyState,
            Page::Icon,
            Page::Kbd,
            Page::ListRow,
            Page::Markdown,
            Page::Progress,
            Page::Scrollbar,
            Page::Skeleton,
            Page::Spinner,
            Page::SplitPane,
            Page::Table,
            Page::Tree,
        ],
    ),
    (
        "Navigation",
        &[
            Page::Accordion,
            Page::Breadcrumbs,
            Page::Pagination,
            Page::Sidebar,
            Page::Steps,
            Page::Tabs,
            Page::TitleBar,
        ],
    ),
    (
        "Overlays & Feedback",
        &[
            Page::CommandPalette,
            Page::ContextMenu,
            Page::Drawer,
            Page::Dropdown,
            Page::Modal,
            Page::Popover,
            Page::Toast,
            Page::Tooltip,
        ],
    ),
];

impl Page {
    pub fn title(self) -> &'static str {
        match self {
            Page::Button => "Button",
            Page::Checkbox => "Checkbox",
            Page::ColorPicker => "Color picker",
            Page::Combobox => "Combobox",
            Page::DatePicker => "Date picker",
            Page::Field => "Field",
            Page::Icon => "Icon",
            Page::TitleBar => "Title bar",
            Page::Input => "Input",
            Page::NumberInput => "Number input",
            Page::ScrubField => "Scrub field",
            Page::ListRow => "List row",
            Page::Markdown => "Markdown",
            Page::Scrollbar => "Scrollbar",
            Page::Radio => "Radio group",
            Page::SegmentedControl => "Segmented control",
            Page::Select => "Select",
            Page::Slider => "Slider",
            Page::Switch => "Switch",
            Page::Textarea => "Textarea",
            Page::ToggleGroup => "Toggle group",
            Page::Alert => "Alert",
            Page::Avatar => "Avatar",
            Page::Badge => "Badge",
            Page::Calendar => "Calendar",
            Page::Card => "Card",
            Page::Chip => "Chip",
            Page::Divider => "Divider",
            Page::EmptyState => "Empty state",
            Page::Kbd => "Kbd",
            Page::Progress => "Progress",
            Page::Skeleton => "Skeleton",
            Page::Spinner => "Spinner",
            Page::SplitPane => "Split pane",
            Page::Table => "Table",
            Page::Tree => "Tree",
            Page::Accordion => "Accordion",
            Page::Breadcrumbs => "Breadcrumbs",
            Page::Pagination => "Pagination",
            Page::Sidebar => "Sidebar",
            Page::Steps => "Steps",
            Page::Tabs => "Tabs",
            Page::CommandPalette => "Command palette",
            Page::ContextMenu => "Context menu",
            Page::Drawer => "Drawer",
            Page::Dropdown => "Dropdown menu",
            Page::Modal => "Modal",
            Page::Popover => "Popover",
            Page::Toast => "Toast",
            Page::Tooltip => "Tooltip",
        }
    }

    pub fn group(self) -> &'static str {
        GROUPS
            .iter()
            .find(|(_, pages)| pages.contains(&self))
            .map_or("", |(group, _)| group)
    }

    pub fn icon(self) -> IconName {
        match self {
            Page::Button | Page::NumberInput => IconName::Plus,
            Page::Checkbox => IconName::Check,
            Page::ColorPicker => IconName::MagicWand,
            Page::Combobox | Page::CommandPalette => IconName::Search,
            Page::DatePicker | Page::Calendar => IconName::Calendar,
            Page::Input => IconName::Edit,
            Page::Radio | Page::Steps => IconName::Success,
            Page::SegmentedControl | Page::Card | Page::SplitPane => IconName::Grid,
            Page::Select | Page::Accordion | Page::Dropdown => IconName::ChevronDown,
            Page::Slider | Page::Drawer | Page::ScrubField | Page::Scrollbar => IconName::Move,
            Page::Switch => IconName::Flash,
            Page::Textarea | Page::Markdown => IconName::File,
            Page::ToggleGroup | Page::Skeleton | Page::Tabs => IconName::Layers,
            Page::Alert => IconName::Alert,
            Page::Avatar => IconName::User,
            Page::Badge | Page::Toast => IconName::Bell,
            Page::Chip => IconName::Chip,
            Page::Divider => IconName::Minus,
            Page::EmptyState => IconName::Inbox,
            Page::Kbd => IconName::Keyboard,
            Page::Progress | Page::Spinner => IconName::Refresh,
            Page::Table | Page::Sidebar | Page::ListRow => IconName::List,
            Page::Tree => IconName::Folder,
            Page::Field => IconName::Edit,
            Page::Icon => IconName::Sparkles,
            Page::TitleBar => IconName::WindowMaximize,
            Page::Breadcrumbs => IconName::ChevronRight,
            Page::Pagination => IconName::MoreHorizontal,
            Page::ContextMenu => IconName::MoreVertical,
            Page::Modal => IconName::Fullscreen,
            Page::Popover | Page::Tooltip => IconName::Info,
        }
    }

    /// The width a preview gets on the stage when it sizes to its container, like a field or a
    /// split pane. Without one it would shrink to nothing. Other previews keep their own size.
    pub fn stage_width(self) -> Option<gpui::Pixels> {
        match self {
            Page::Input
            | Page::Textarea
            | Page::NumberInput
            | Page::ScrubField
            | Page::ListRow
            | Page::Scrollbar
            | Page::Select
            | Page::Combobox
            | Page::DatePicker
            | Page::Slider
            | Page::Progress
            | Page::Field => Some(px(360.)),
            Page::SplitPane
            | Page::Table
            | Page::Tree
            | Page::Markdown
            | Page::Accordion
            | Page::Alert
            | Page::Skeleton
            | Page::Divider
            | Page::Tabs
            | Page::Steps
            | Page::Sidebar
            | Page::Icon
            | Page::TitleBar => Some(px(640.)),
            _ => None,
        }
    }

    /// When to reach for the component, shown at the top of the inspector.
    pub fn usage(self) -> &'static str {
        match self {
            Page::Button => {
                "For an action the user starts, like saving or opening something. Use solid for the one main action in a view, faded or light for the rest."
            }
            Page::Checkbox => {
                "For options that can be on together, or a yes or no that's confirmed later with a button, like accepting terms in a form."
            }
            Page::ColorPicker => {
                "When the user can pick any color, like an accent or a highlight. For a few fixed choices, a segmented control is quicker."
            }
            Page::Combobox => {
                "When the list is long enough that typing beats scrolling, roughly 15 options or more, or when the user can add their own value."
            }
            Page::DatePicker => {
                "For entering one date in a form. Typing works too, so dates far away are fine."
            }
            Page::Field => {
                "To give a control without its own label, like a toggle group, or one you built, the same label, description and error as the built-in fields. `Field::row` is for settings: the control sits at the right edge. Input, Select, Combobox and Date picker already have one."
            }
            Page::Icon => {
                "For a symbol beside a label, or alone in a compact control that names itself another way, like an icon button with its tooltip."
            }
            Page::TitleBar => {
                "As the top row of every window, with the title and the few actions used most. It moves, maximizes and closes the window, so there's one per window."
            }
            Page::Input => "For short free text on one line: names, titles, search terms.",
            Page::NumberInput => "For an exact number with known bounds, like a port or a count.",
            Page::Radio => {
                "For one choice out of two to five options that should all be visible at once."
            }
            Page::SegmentedControl => {
                "For switching between views or modes of the same content, like list and grid. Not for form values."
            }
            Page::Select => {
                "For one choice from a list that doesn't need to stay visible, up to about 15 options."
            }
            Page::Slider => {
                "For a value where the rough position matters more than the exact number, like volume or opacity."
            }
            Page::Switch => {
                "For a setting that takes effect the moment it's flipped. If it only applies after Save, it's a checkbox."
            }
            Page::Textarea => {
                "For free text over more than one line: notes, descriptions, messages."
            }
            Page::ToggleGroup => {
                "For a few on and off options shown as buttons, like bold and italic in a toolbar."
            }
            Page::Alert => {
                "For a message about the content right where it is that stays until it's resolved, like a failed sync."
            }
            Page::Avatar => {
                "To show who a person or account is, next to their name in lists, comments or the title bar."
            }
            Page::Badge => {
                "For a short status or count attached to something else, like Beta or 3 unread. Not clickable."
            }
            Page::Calendar => {
                "When the month itself is the content, like showing which days have events."
            }
            Page::Card => {
                "For one self-contained item among many, like a project in a grid. Not for laying out a page, that's panes."
            }
            Page::Chip => "For values the user added and can remove, like tags or active filters.",
            Page::Divider => {
                "To separate groups when spacing alone doesn't tell them apart. Spacing usually does the job."
            }
            Page::EmptyState => {
                "For a pane or list with nothing in it yet. Say why it's empty and what to do next."
            }
            Page::Kbd => "To show a keyboard shortcut in menus, tooltips and help text.",
            Page::ScrubField => {
                "For many numbers in a dense inspector, where a full number field per value would take too much room."
            }
            Page::ListRow => {
                "For a flat, selectable list in a side pane, like layers, presets or recent files."
            }
            Page::Markdown => {
                "For text someone else wrote as markdown, like a release note, a README or a chat message."
            }
            Page::Scrollbar => {
                "Next to anything that scrolls, so the user sees how much there is and can drag through it."
            }
            Page::Progress => {
                "For work that takes more than a couple of seconds and has a known end, like a download."
            }
            Page::Skeleton => {
                "While content loads and its shape is known, so the layout doesn't jump when it arrives."
            }
            Page::Spinner => {
                "For a short wait with no shape to stand in for and no progress to show, like a button saving."
            }
            Page::SplitPane => {
                "For two panes side by side where the user decides how much room each gets, like a list and its detail."
            }
            Page::Table => {
                "For records the user compares or sorts by column, like files or devices."
            }
            Page::Tree => {
                "For nested items the user expands, like folders, or a device and its zones."
            }
            Page::Accordion => {
                "For long settings or help where the user only needs a section or two at a time."
            }
            Page::Breadcrumbs => {
                "For showing where a page sits in a hierarchy and jumping back up it."
            }
            Page::Pagination => {
                "For results split into pages where the user may want a specific one. A feed loads more on scroll instead."
            }
            Page::Sidebar => "For the app's main navigation between its top-level pages.",
            Page::Steps => "For a fixed sequence the user goes through once, like first-run setup.",
            Page::Tabs => {
                "For switching between panels of related content in the same spot, like a detail view's Overview and Settings."
            }
            Page::CommandPalette => {
                "For reaching every action and page from the keyboard, once an app has more actions than fit on screen."
            }
            Page::ContextMenu => {
                "For actions on the thing under the pointer. Make them reachable another way too, right-click isn't discoverable."
            }
            Page::Drawer => {
                "For secondary detail or editing next to the content, without leaving the page."
            }
            Page::Dropdown => "For a handful of actions behind one button, like More.",
            Page::Modal => {
                "Only when the app can't go on without an answer. Inline confirmation or an Undo toast is usually better."
            }
            Page::Popover => {
                "For a small piece of UI tied to a trigger, like share options or a quick edit, that closes on outside click."
            }
            Page::Toast => {
                "To confirm something that happened, with Undo instead of asking first. It goes away by itself, so nothing that needs action."
            }
            Page::Tooltip => {
                "To name an icon-only control or show its shortcut. Never for something the user needs to finish a task."
            }
        }
    }

    /// What to use when this component doesn't fit, linked from the inspector.
    pub fn instead(self) -> &'static [Page] {
        match self {
            Page::Checkbox => &[Page::Switch, Page::Radio],
            Page::ColorPicker => &[Page::SegmentedControl],
            Page::Combobox => &[Page::Select],
            Page::DatePicker => &[Page::Calendar],
            Page::Input => &[Page::Textarea, Page::NumberInput],
            Page::NumberInput => &[Page::Slider, Page::ScrubField],
            Page::ScrubField => &[Page::NumberInput, Page::Slider],
            Page::ListRow => &[Page::Tree, Page::Table],
            Page::Radio => &[Page::Select, Page::SegmentedControl],
            Page::SegmentedControl => &[Page::Tabs, Page::Radio],
            Page::Select => &[Page::Combobox, Page::Radio],
            Page::Slider => &[Page::NumberInput],
            Page::Switch => &[Page::Checkbox],
            Page::Textarea => &[Page::Input],
            Page::ToggleGroup => &[Page::SegmentedControl, Page::Checkbox],
            Page::Alert => &[Page::Toast],
            Page::Badge => &[Page::Chip],
            Page::Calendar => &[Page::DatePicker],
            Page::Card => &[Page::SplitPane],
            Page::Chip => &[Page::Badge],
            Page::EmptyState => &[Page::Skeleton],
            Page::Progress => &[Page::Spinner],
            Page::Skeleton => &[Page::Spinner],
            Page::Spinner => &[Page::Progress, Page::Skeleton],
            Page::Table => &[Page::Tree],
            Page::Tree => &[Page::Table, Page::ListRow],
            Page::Accordion => &[Page::Tabs],
            Page::Sidebar => &[Page::Tabs],
            Page::Tabs => &[Page::SegmentedControl, Page::Accordion],
            Page::ContextMenu => &[Page::Dropdown],
            Page::Drawer => &[Page::Popover, Page::Modal],
            Page::Dropdown => &[Page::ContextMenu, Page::Select],
            Page::Modal => &[Page::Toast, Page::Popover],
            Page::Popover => &[Page::Drawer, Page::Tooltip],
            Page::Toast => &[Page::Alert],
            Page::Tooltip => &[Page::Popover],
            _ => &[],
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum DockTab {
    Code,
    Api,
}

/// Arrow keys step through the list only while focus is inside it, so they never fight a
/// slider or a menu on the stage.
const LIST_CONTEXT: &str = "GalleryList";
const LIST_WIDTH: gpui::Pixels = px(236.);
const INSPECTOR_WIDTH: gpui::Pixels = px(292.);
const DOCK_HEIGHT: gpui::Pixels = px(216.);
const PANE_HEADER_HEIGHT: gpui::Pixels = px(34.);

/// Everything the pages' live controls change. Shared across pages, so picking a color on one
/// page carries over to the next.
pub struct Gallery {
    pub page: Page,
    pub checked: bool,
    pub radio: SharedString,
    pub number: f64,
    pub slider: f32,
    pub color_value: gpui::Hsla,
    pub progress: f32,
    pub select: Option<SharedString>,
    pub combobox: Option<SharedString>,
    pub tab: SharedString,
    pub modal_open: bool,
    pub chips: Vec<SharedString>,
    pub alert_visible: bool,
    pub name_input: Entity<InputState>,
    pub search_input: Entity<InputState>,
    pub password_input: Entity<InputState>,
    pub notes_input: Entity<InputState>,
    pub props: Props,
    /// Props of the pages visited before, restored on the way back.
    saved: HashMap<Page, Props>,
    dock_tab: DockTab,
    dock_open: bool,
    list_focus: FocusHandle,
    pub filter: Entity<InputState>,
    /// Groups folded shut in the list. A filter shows every group regardless.
    pub closed_groups: HashSet<&'static str>,
    pub select_many: Vec<SharedString>,
    /// The Select inside a popover, which checks that picking keeps the popover open.
    pub popover_density: SharedString,
    pub combobox_many: Vec<SharedString>,
    pub range: (f32, f32),
    pub date: Option<Date>,
    pub segment: SharedString,
    pub toggles: Vec<SharedString>,
    pub page_number: usize,
    pub step: usize,
    pub drawer_open: bool,
    pub drawer_placement: DrawerPlacement,
    pub palette_open: bool,
    pub table_sort: Option<(SharedString, SortDirection)>,
    pub table_selected: Vec<SharedString>,
    pub tree_selected: Option<SharedString>,
    pub notify: Vec<SharedString>,
    pub icon_filter: Entity<InputState>,
    /// Pages left most recently, newest first, for the palette's Recent section.
    recent: Vec<Page>,
    pub list_selected: SharedString,
    pub scrub_width: f64,
    pub scrub_opacity: f64,
    pub show_grid: bool,
    pub menu_sort: SharedString,
}

impl Gallery {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let filter = cx.new(|cx| InputState::new(window, cx).placeholder("Filter"));
        cx.subscribe(&filter, |_, _, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Change(_)) {
                cx.notify();
            }
        })
        .detach();
        let icon_filter = cx.new(|cx| InputState::new(window, cx).placeholder("Search icons"));
        cx.subscribe(&icon_filter, |_, _, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Change(_)) {
                cx.notify();
            }
        })
        .detach();
        Self {
            page: Page::Button,
            checked: true,
            radio: "monthly".into(),
            number: 8.,
            slider: 40.,
            color_value: gpui::hsla(0.75, 0.8, 0.6, 1.),
            progress: 0.42,
            select: Some("rust".into()),
            combobox: None,
            tab: "overview".into(),
            modal_open: false,
            chips: vec![
                "Design".into(),
                "Rust".into(),
                "gpui".into(),
                "Native".into(),
            ],
            alert_visible: true,
            name_input: cx.new(|cx| InputState::new(window, cx).placeholder("Ada Lovelace")),
            search_input: cx.new(|cx| InputState::new(window, cx).placeholder("search for stuff")),
            password_input: cx.new(|cx| {
                InputState::new(window, cx)
                    .placeholder("Password")
                    .masked(true)
                    .default_value("hunter2")
            }),
            notes_input: cx.new(|cx| {
                InputState::new(window, cx)
                    .placeholder("Write a few lines. It grows until six rows, then scrolls.")
                    .multiline(3, 6)
                    .max_length(280)
            }),
            props: Props::start(Page::Button),
            saved: HashMap::new(),
            dock_tab: DockTab::Code,
            dock_open: true,
            list_focus: cx.focus_handle(),
            filter,
            closed_groups: HashSet::new(),
            select_many: vec!["rust".into(), "zig".into()],
            popover_density: "comfortable".into(),
            combobox_many: vec!["go".into()],
            range: (20., 80.),
            date: Date::new(2026, 12, 24),
            segment: "list".into(),
            toggles: vec!["bold".into()],
            page_number: 4,
            step: 1,
            drawer_open: false,
            drawer_placement: DrawerPlacement::Right,
            palette_open: false,
            table_sort: Some(("name".into(), SortDirection::Ascending)),
            table_selected: Vec::new(),
            tree_selected: Some("main".into()),
            notify: vec!["mentions".into()],
            icon_filter,
            recent: Vec::new(),
            list_selected: "glow".into(),
            scrub_width: 240.,
            scrub_opacity: 80.,
            show_grid: true,
            menu_sort: "name".into(),
        }
    }

    pub fn go(&mut self, page: Page) {
        if page == self.page {
            return;
        }
        self.saved.insert(self.page, self.props);
        self.recent.retain(|visited| *visited != self.page);
        self.recent.insert(0, self.page);
        self.recent.truncate(3);
        self.page = page;
        self.props = self
            .saved
            .get(&page)
            .copied()
            .unwrap_or_else(|| Props::start(page));
    }

    /// The pages the list shows right now, in order, for the arrow keys.
    fn visible_pages(&self, cx: &Context<Self>) -> Vec<Page> {
        let query = self.filter.read(cx).value().to_lowercase();
        GROUPS
            .iter()
            .filter(|(group, _)| !query.is_empty() || !self.closed_groups.contains(group))
            .flat_map(|(_, pages)| pages.iter().copied())
            .filter(|page| page.title().to_lowercase().contains(&query))
            .collect()
    }

    fn step(&mut self, by: isize, cx: &mut Context<Self>) {
        let pages = self.visible_pages(cx);
        let next = match pages.iter().position(|page| *page == self.page) {
            Some(ix) => ix.checked_add_signed(by).and_then(|ix| pages.get(ix)),
            None => pages.first(),
        };
        if let Some(page) = next.copied() {
            self.go(page);
            cx.notify();
        }
    }

    fn page_list(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let query = self.filter.read(cx).value().to_lowercase();
        let theme = cx.theme();
        let (muted, foreground) = (theme.muted(), theme.colors.foreground);
        let mut sidebar = Sidebar::new().width(LIST_WIDTH).header(
            Input::new(&self.filter)
                .size(ControlSize::Sm)
                .start_icon(IconName::Search)
                .clearable(true),
        );
        let mut any = false;
        for (group, pages) in GROUPS {
            let matches: Vec<Page> = pages
                .iter()
                .copied()
                .filter(|page| page.title().to_lowercase().contains(&query))
                .collect();
            if matches.is_empty() {
                continue;
            }
            any = true;
            let closed = query.is_empty() && self.closed_groups.contains(group);
            let header = h_flex()
                .id(*group)
                .h(px(26.))
                .px(px(6.))
                .gap(px(4.))
                .rounded(theme::radius::SM)
                .cursor_pointer()
                .text_size(theme::TEXT_XS)
                .font_weight(gpui::FontWeight::MEDIUM)
                .text_color(muted)
                .hover(move |style| style.text_color(foreground))
                .child(
                    Icon::new(IconName::ChevronDown)
                        .size(px(12.))
                        .rotation(if closed { -0.25 } else { 0. }),
                )
                .child(*group)
                .child(div().ml_auto().child(matches.len().to_string()))
                .on_click(cx.listener(move |this, _, _, cx| {
                    if !this.closed_groups.remove(group) {
                        this.closed_groups.insert(group);
                    }
                    cx.notify();
                }));
            let items = (!closed).then(|| {
                matches.into_iter().map(|page| {
                    SidebarItem::new(page.title(), page.title())
                        .icon(page.icon())
                        .selected(self.page == page)
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.go(page);
                            window.focus(&this.list_focus, cx);
                            cx.notify();
                        }))
                })
            });
            sidebar = sidebar.child(
                v_flex()
                    .gap(px(1.))
                    .child(header)
                    .children(items.into_iter().flatten()),
            );
        }
        if !any {
            sidebar = sidebar.child(div().px(px(8.)).text_color(muted).child("Nothing matches."));
        }
        sidebar
    }

    fn palette(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let gallery = cx.entity().downgrade();
        let update = move |change: fn(&mut Gallery)| {
            let gallery = gallery.clone();
            move |_: &mut Window, cx: &mut gpui::App| {
                gallery
                    .update(cx, |this, cx| {
                        change(this);
                        cx.notify();
                    })
                    .ok();
            }
        };
        let gallery = cx.entity().downgrade();
        let pages = GROUPS
            .iter()
            .flat_map(|(_, pages)| pages.iter().copied())
            .map(|page| {
                let gallery = gallery.clone();
                Command::new(page.title(), move |_, cx| {
                    gallery
                        .update(cx, |this, cx| {
                            this.go(page);
                            cx.notify();
                        })
                        .ok();
                })
                .group(page.group())
                .icon(page.icon())
            });
        let set_variant = |variant: IconVariant| {
            move |_: &mut Window, cx: &mut gpui::App| Theme::set_icon_variant(variant, cx)
        };
        CommandPalette::new("palette")
            .open(self.palette_open)
            .placeholder("Search pages and actions")
            .recent(self.recent.iter().map(|page| page.title()))
            .commands(pages)
            .commands([
                Command::new("Toggle neutral accent", |_, cx| {
                    let next = match cx.theme().accent {
                        Accent::Brand => Accent::Neutral,
                        Accent::Neutral => Accent::Brand,
                    };
                    Theme::set_accent(next, cx);
                })
                .group("Appearance")
                .icon(IconName::Sparkles)
                .keywords("theme color monochrome"),
                Command::new("Toggle dark mode", |_, cx| {
                    let next = if cx.theme().is_dark() {
                        ThemePreference::Light
                    } else {
                        ThemePreference::Dark
                    };
                    Theme::set_preference(next, cx);
                })
                .group("Appearance")
                .icon(IconName::Moon)
                .keywords("theme light"),
                Command::new("Stroke icons", set_variant(IconVariant::Stroke))
                    .group("Appearance")
                    .icon(IconName::Grid),
                Command::new("Solid icons", set_variant(IconVariant::Solid))
                    .group("Appearance")
                    .icon(IconName::Grid),
                Command::new("Duotone icons", set_variant(IconVariant::Duotone))
                    .group("Appearance")
                    .icon(IconName::Grid),
            ])
            .on_close(update(|this| this.palette_open = false))
    }
}

impl Render for Gallery {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let preview = pages::render(self, window, cx);
        Root::new(
            v_flex()
                .size_full()
                .on_action(cx.listener(|this, _: &OpenPalette, _, cx| {
                    this.palette_open = true;
                    cx.notify();
                }))
                .child(self.title_bar(cx))
                .child(
                    h_flex()
                        .flex_1()
                        .min_h(px(0.))
                        .items_start()
                        .child(
                            div()
                                .h_full()
                                .key_context(LIST_CONTEXT)
                                .track_focus(&self.list_focus)
                                .on_action(
                                    cx.listener(|this, _: &NextPage, _, cx| this.step(1, cx)),
                                )
                                .on_action(
                                    cx.listener(|this, _: &PreviousPage, _, cx| this.step(-1, cx)),
                                )
                                .child(self.page_list(cx)),
                        )
                        .child(
                            v_flex()
                                .flex_1()
                                .min_w(px(0.))
                                .h_full()
                                .child(self.stage(preview, cx))
                                .child(self.dock(cx)),
                        )
                        .child(self.inspector(cx)),
                )
                .child(self.status_bar(cx))
                .child(self.palette(cx)),
        )
    }
}

impl Gallery {
    fn title_bar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let dark = theme.is_dark();
        let (muted, field, hover) = (theme.muted(), theme.field_bg(), theme.hover());
        let find = h_flex()
            .id("find")
            .w(px(360.))
            .h(px(28.))
            .pl(px(10.))
            .pr(px(6.))
            .gap(px(8.))
            .rounded(theme::radius::MD)
            .bg(field)
            .text_color(muted)
            .cursor_pointer()
            .hover(move |style| style.bg(hover))
            .child(Icon::new(IconName::Search).size(px(14.)))
            .child(div().flex_1().child("Find a component or action"))
            .child(Kbd::new("ctrl-k"))
            .on_click(cx.listener(|this, _, _, cx| {
                this.palette_open = true;
                cx.notify();
            }));

        let variant = match theme.icon_variant {
            IconVariant::Stroke => "stroke",
            IconVariant::Solid => "solid",
            IconVariant::Duotone => "duotone",
        };
        let icon_switch = SegmentedControl::new("icon-variant", "Icon style")
            .size(ControlSize::Sm)
            .items([
                SegmentItem::new("stroke", "Stroke"),
                SegmentItem::new("solid", "Solid"),
                SegmentItem::new("duotone", "Duotone"),
            ])
            .selected(variant)
            .on_change(|value, _, cx| {
                let variant = match value.as_ref() {
                    "solid" => IconVariant::Solid,
                    "duotone" => IconVariant::Duotone,
                    _ => IconVariant::Stroke,
                };
                Theme::set_icon_variant(variant, cx);
            });
        let theme_toggle = Button::icon_only(
            "theme",
            if dark { IconName::Moon } else { IconName::Sun },
            "Toggle theme",
        )
        .size(ControlSize::Sm)
        .variant(Variant::Light)
        .color(Color::Default)
        .on_click(move |_, _, cx| {
            Theme::set_preference(
                if dark {
                    ThemePreference::Light
                } else {
                    ThemePreference::Dark
                },
                cx,
            )
        });

        TitleBar::new()
            .title(brand::NAME)
            .center(find)
            .child(div().flex_1())
            .child(icon_switch)
            .child(theme_toggle)
    }

    fn stage(&self, preview: AnyElement, cx: &mut Context<Self>) -> impl IntoElement {
        // The inner column grows to fill a short preview and to its content for a tall one, so
        // small previews sit centered and big ones scroll.
        div()
            .id(("stage", self.page as usize))
            .flex_1()
            .min_h(px(0.))
            .flex()
            .flex_col()
            .overflow_y_scroll()
            .bg(cx.theme().colors.background)
            .child(
                v_flex()
                    .flex_1()
                    .items_center()
                    .justify_center()
                    .p(px(40.))
                    .child(match self.page.stage_width() {
                        Some(width) => div()
                            .w_full()
                            .max_w(width)
                            .flex()
                            .flex_col()
                            .child(preview)
                            .into_any_element(),
                        None => preview,
                    }),
            )
    }

    fn dock(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let page = self.page;
        let code: SharedString = props::code(page, &self.props).into();
        let theme = cx.theme();
        let (border, muted) = (theme.colors.border, theme.muted());
        let (tab, open) = (self.dock_tab, self.dock_open);
        let header = h_flex()
            .h(PANE_HEADER_HEIGHT)
            .flex_none()
            .pl(px(8.))
            .pr(px(6.))
            .gap(px(4.))
            .when(open, |this| this.border_b_1().border_color(border))
            .child(
                SegmentedControl::new("dock-tab", "Dock")
                    .size(ControlSize::Sm)
                    .items([
                        SegmentItem::new("code", "Code"),
                        SegmentItem::new("api", "API"),
                    ])
                    .selected(if tab == DockTab::Code { "code" } else { "api" })
                    .on_change(cx.listener(|this, value: &SharedString, _, cx| {
                        this.dock_tab = if value.as_ref() == "api" {
                            DockTab::Api
                        } else {
                            DockTab::Code
                        };
                        this.dock_open = true;
                        cx.notify();
                    })),
            )
            .child(div().flex_1())
            .when(tab == DockTab::Code, |this| {
                let code = code.clone();
                this.child(
                    Button::icon_only("copy-code", IconName::Copy, "Copy code")
                        .size(ControlSize::Sm)
                        .variant(Variant::Light)
                        .color(Color::Default)
                        .on_click(move |_, _, cx| {
                            cx.write_to_clipboard(ClipboardItem::new_string(code.to_string()));
                            toast(Toast::new("Copied the snippet"), cx);
                        }),
                )
            })
            .child(
                Button::icon_only(
                    "dock-toggle",
                    if open {
                        IconName::ChevronDown
                    } else {
                        IconName::ChevronUp
                    },
                    if open { "Collapse" } else { "Expand" },
                )
                .size(ControlSize::Sm)
                .variant(Variant::Light)
                .color(Color::Default)
                .on_click(cx.listener(|this, _, _, cx| {
                    this.dock_open = !this.dock_open;
                    cx.notify();
                })),
            );
        let body = div()
            .id(("dock-body", page as usize))
            .flex_1()
            .min_h(px(0.))
            .overflow_y_scroll()
            .px(px(16.))
            .py(px(12.))
            .text_size(theme::TEXT_SM)
            .line_height(px(18.))
            .map(|this| match tab {
                DockTab::Code => code_font(this).child(highlighted(code, cx)),
                DockTab::Api => this.child(api_table(page, cx)),
            });
        v_flex()
            .h(if open {
                DOCK_HEIGHT
            } else {
                PANE_HEADER_HEIGHT
            })
            .flex_none()
            .border_t_1()
            .border_color(border)
            .bg(theme.colors.content1)
            .text_color(muted)
            .child(header)
            .when(open, |this| this.child(body))
    }

    fn inspector(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let page = self.page;
        let theme = cx.theme();
        let (border, muted, pane) = (theme.colors.border, theme.muted(), theme.colors.content1);
        let instead = page.instead();
        let alternatives = (!instead.is_empty()).then(|| {
            h_flex()
                .flex_wrap()
                .gap(px(6.))
                .pt(px(6.))
                .child(
                    div()
                        .text_size(theme::TEXT_SM)
                        .text_color(muted)
                        .child("Instead"),
                )
                .children(instead.iter().copied().enumerate().map(|(ix, other)| {
                    Button::new(("instead", ix), other.title())
                        .size(ControlSize::Sm)
                        .variant(Variant::Faded)
                        .color(Color::Default)
                        .start_icon(other.icon())
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.go(other);
                            cx.notify();
                        }))
                }))
        });

        let (look, flags): (Vec<Prop>, Vec<Prop>) = page
            .props()
            .iter()
            .copied()
            .partition(|prop| prop.flag(&self.props).is_none());
        let reset = Button::new("reset-props", "Reset")
            .size(ControlSize::Sm)
            .variant(Variant::Light)
            .color(Color::Default)
            .disabled(self.props == Props::start(page))
            .on_click(cx.listener(|this, _, _, cx| {
                this.props = Props::start(this.page);
                cx.notify();
            }));
        let mut reset = Some(reset);
        let mut sections = Vec::new();
        for (title, list) in [("Appearance", look), ("State", flags)] {
            if list.is_empty() {
                continue;
            }
            let rows: Vec<AnyElement> = list
                .into_iter()
                .map(|prop| prop_row(prop.label(), self.control(prop, cx), cx))
                .collect();
            sections.push(
                v_flex()
                    .py(px(10.))
                    .border_b_1()
                    .border_color(border)
                    .child(
                        h_flex()
                            .h(px(24.))
                            .pl(px(14.))
                            .pr(px(8.))
                            .text_size(theme::TEXT_XS)
                            .font_weight(gpui::FontWeight::MEDIUM)
                            .text_color(muted)
                            .child(title)
                            .child(div().flex_1())
                            .children(reset.take()),
                    )
                    .children(rows),
            );
        }
        if sections.is_empty() {
            sections.push(
                v_flex().p(px(14.)).child(
                    div()
                        .text_size(theme::TEXT_SM)
                        .text_color(muted)
                        .child("Nothing to set here. The preview shows the usual cases."),
                ),
            );
        }

        v_flex()
            .id(("inspector", page as usize))
            .w(INSPECTOR_WIDTH)
            .h_full()
            .flex_none()
            .overflow_y_scroll()
            .bg(pane)
            .border_l_1()
            .border_color(border)
            .child(
                v_flex()
                    .p(px(14.))
                    .gap(px(4.))
                    .border_b_1()
                    .border_color(border)
                    .child(
                        div()
                            .text_size(theme::TEXT_XS)
                            .text_color(muted)
                            .child(page.group()),
                    )
                    .child(
                        div()
                            .text_size(theme::TEXT_XL)
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .child(page.title()),
                    )
                    .child(
                        div()
                            .pt(px(2.))
                            .text_size(theme::TEXT_SM)
                            .line_height(px(18.))
                            .text_color(muted)
                            .child(page.usage()),
                    )
                    .children(alternatives),
            )
            .children(sections)
    }

    /// The inspector control for one prop: a select for variant, swatches for color, a
    /// segmented control for size and a switch for each flag.
    fn control(&self, prop: Prop, cx: &mut Context<Self>) -> AnyElement {
        let props = self.props;
        match prop {
            Prop::Variant => Select::new("prop-variant", prop.label())
                .size(ControlSize::Sm)
                .options(VARIANTS.iter().map(|variant| {
                    let name = format!("{variant:?}");
                    SelectOption::new(name.to_lowercase(), name)
                }))
                .selected(Some(SharedString::from(
                    format!("{:?}", props.variant).to_lowercase(),
                )))
                .on_change(cx.listener(|this, value: &SharedString, _, cx| {
                    if let Some(variant) = VARIANTS
                        .iter()
                        .find(|variant| format!("{variant:?}").eq_ignore_ascii_case(value))
                    {
                        this.props.variant = *variant;
                        cx.notify();
                    }
                }))
                .into_any_element(),
            Prop::Color => {
                let theme = cx.theme();
                let (ring, hover_ring) = (theme.colors.foreground, theme.colors.default);
                h_flex()
                    .gap(px(6.))
                    .children(COLORS.iter().copied().enumerate().map(|(ix, color)| {
                        let selected = color == props.color;
                        let name = format!("{color:?}");
                        div()
                            .id(("swatch", ix))
                            .size(px(22.))
                            .rounded(theme::radius::SM)
                            .border_2()
                            .border_color(if selected {
                                ring
                            } else {
                                gpui::transparent_black()
                            })
                            .p(px(2.))
                            .cursor_pointer()
                            .when(!selected, |this| {
                                this.hover(move |style| style.border_color(hover_ring))
                            })
                            .role(gpui::accesskit::Role::Button)
                            .aria_label(name.clone())
                            .tooltip(Tooltip::text(name))
                            .child(
                                div()
                                    .size_full()
                                    .rounded(px(3.))
                                    .bg(cx.theme().color(color)),
                            )
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.props.color = color;
                                cx.notify();
                            }))
                    }))
                    .into_any_element()
            }
            Prop::Size => SegmentedControl::new("prop-size", prop.label())
                .size(ControlSize::Sm)
                .full_width(true)
                .items(SIZES.iter().map(|size| {
                    let name = format!("{size:?}");
                    SegmentItem::new(name.to_lowercase(), name.to_uppercase())
                }))
                .selected(format!("{:?}", props.size).to_lowercase())
                .on_change(cx.listener(|this, value: &SharedString, _, cx| {
                    if let Some(size) = SIZES
                        .iter()
                        .find(|size| format!("{size:?}").eq_ignore_ascii_case(value))
                    {
                        this.props.size = *size;
                        cx.notify();
                    }
                }))
                .into_any_element(),
            flag => Switch::new(("prop-flag", flag as usize), flag.label())
                .size(ControlSize::Sm)
                .checked(flag.flag(&props).unwrap_or(false))
                .on_change(cx.listener(move |this, on: &bool, _, cx| {
                    flag.set_flag(&mut this.props, *on);
                    cx.notify();
                }))
                .into_any_element(),
        }
    }

    fn status_bar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let count: usize = GROUPS.iter().map(|(_, pages)| pages.len()).sum();
        h_flex()
            .h(px(26.))
            .flex_none()
            .px(px(12.))
            .gap(px(16.))
            .border_t_1()
            .border_color(theme.colors.border)
            .bg(theme.colors.content1)
            .text_size(theme::TEXT_SM)
            .text_color(theme.muted())
            .child(format!("{count} components"))
            .child(div().flex_1())
            .child(self.page.title())
            .child(if theme.is_dark() { "Dark" } else { "Light" })
    }
}

fn prop_row(label: &'static str, control: AnyElement, cx: &Context<Gallery>) -> AnyElement {
    h_flex()
        .min_h(px(32.))
        .px(px(14.))
        .gap(px(8.))
        .child(
            div()
                .w(px(88.))
                .flex_none()
                .text_color(cx.theme().muted())
                .child(label),
        )
        .child(div().flex_1().min_w(px(0.)).child(control))
        .into_any_element()
}

fn api_table(page: Page, cx: &Context<Gallery>) -> AnyElement {
    let theme = cx.theme();
    let (muted, primary, border) = (theme.muted(), theme.colors.primary, theme.colors.border);
    if page.props().is_empty() {
        return div()
            .child("Nothing beyond the snippet. Its constructor and the calls in it are the whole API.")
            .into_any_element();
    }
    let row = |method: AnyElement, ty: AnyElement, default: AnyElement| {
        h_flex()
            .min_h(px(26.))
            .gap(px(12.))
            .child(div().w(px(170.)).flex_none().child(method))
            .child(div().w(px(260.)).flex_none().child(ty))
            .child(div().flex_1().child(default))
    };
    let heading = |text: &'static str| {
        div()
            .text_size(theme::TEXT_XS)
            .font_weight(gpui::FontWeight::MEDIUM)
            .child(text)
            .into_any_element()
    };
    v_flex()
        .child(row(heading("Method"), heading("Type"), heading("Default")))
        .children(page.props().iter().map(|prop| {
            let (method, ty, default) = prop.api(page);
            row(
                code_font(div())
                    .text_color(primary)
                    .child(method)
                    .into_any_element(),
                code_font(div()).child(ty).into_any_element(),
                code_font(div())
                    .text_color(muted)
                    .child(default)
                    .into_any_element(),
            )
            .border_t_1()
            .border_color(border)
        }))
        .into_any_element()
}

fn code_font<E: Styled>(mut element: E) -> E {
    element.text_style().font_fallbacks = Some(gpui::FontFallbacks::from_fonts(
        CODE_FALLBACKS.iter().map(|font| font.to_string()).collect(),
    ));
    element.font_family(CODE_FONT)
}

fn highlighted(code: SharedString, cx: &Context<Gallery>) -> gpui::StyledText {
    use crate::code::Token;
    let theme = cx.theme();
    let colors = theme.colors;
    let highlights = crate::code::tokens(&code)
        .into_iter()
        .map(|(range, token)| {
            let color = match token {
                Token::Keyword => colors.secondary,
                Token::Type => colors.primary,
                Token::Function => colors.warning,
                Token::String => colors.success,
                Token::Number => colors.danger,
                Token::Comment => theme.subtle(),
            };
            let style = gpui::HighlightStyle {
                color: Some(color),
                font_style: (token == Token::Comment).then_some(gpui::FontStyle::Italic),
                ..Default::default()
            };
            (range, style)
        });
    gpui::StyledText::new(code).with_highlights(highlights)
}

// Only the gallery shows code, so the library doesn't ship a monospace font. The first of these
// that's installed wins.
const CODE_FONT: &str = "JetBrains Mono";
const CODE_FALLBACKS: &[&str] = &[
    "Fira Code",
    "DejaVu Sans Mono",
    "Noto Sans Mono",
    "Menlo",
    "Consolas",
];
