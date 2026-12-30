use piece_native::{Color, ControlSize, Variant};

use crate::gallery::Page;

pub const VARIANTS: [Variant; 5] = [
    Variant::Solid,
    Variant::Faded,
    Variant::Outline,
    Variant::Ghost,
    Variant::Light,
];
pub const COLORS: [Color; 6] = [
    Color::Default,
    Color::Primary,
    Color::Secondary,
    Color::Success,
    Color::Warning,
    Color::Danger,
];
pub const SIZES: [ControlSize; 3] = [ControlSize::Sm, ControlSize::Md, ControlSize::Lg];

/// What the inspector can change on a page. Each page keeps its own copy, so coming back to a
/// page finds it the way it was left.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Props {
    pub variant: Variant,
    pub color: Color,
    pub size: ControlSize,
    pub disabled: bool,
    pub loading: bool,
    pub indeterminate: bool,
    pub horizontal: bool,
    pub invalid: bool,
    pub multiple: bool,
    pub underline: bool,
    pub collapsed: bool,
    pub label: bool,
    pub description: bool,
    pub title: bool,
    pub center: bool,
}

impl Props {
    /// The component's own defaults, so the code leaves out exactly what the builder already does.
    pub fn defaults(page: Page) -> Self {
        let base = Self {
            variant: Variant::Solid,
            color: Color::Primary,
            size: ControlSize::Md,
            disabled: false,
            loading: false,
            indeterminate: false,
            horizontal: false,
            invalid: false,
            multiple: false,
            underline: false,
            collapsed: false,
            label: false,
            description: false,
            title: false,
            center: false,
        };
        match page {
            Page::Button => Self {
                color: Color::Default,
                ..base
            },
            Page::Alert => Self {
                variant: Variant::Faded,
                ..base
            },
            Page::Badge => Self {
                color: Color::Danger,
                ..base
            },
            Page::Chip => Self {
                variant: Variant::Faded,
                color: Color::Default,
                ..base
            },
            Page::Avatar | Page::Spinner => Self {
                color: Color::Default,
                ..base
            },
            Page::Pagination => Self {
                size: ControlSize::Sm,
                ..base
            },
            _ => base,
        }
    }

    /// What a page shows when first opened or reset. A gray button undersells the page, so it
    /// starts in the primary color.
    pub fn start(page: Page) -> Self {
        match page {
            Page::Button => Self {
                color: Color::Primary,
                ..Self::defaults(page)
            },
            Page::Field => Self {
                label: true,
                description: true,
                ..Self::defaults(page)
            },
            Page::TitleBar => Self {
                title: true,
                center: true,
                ..Self::defaults(page)
            },
            _ => Self::defaults(page),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Prop {
    Variant,
    Color,
    Size,
    Disabled,
    Loading,
    Indeterminate,
    Horizontal,
    Invalid,
    Multiple,
    Underline,
    Collapsed,
    Label,
    Description,
    Title,
    Center,
}

impl Prop {
    pub fn label(self) -> &'static str {
        match self {
            Prop::Variant => "Variant",
            Prop::Color => "Color",
            Prop::Size => "Size",
            Prop::Disabled => "Disabled",
            Prop::Loading => "Loading",
            Prop::Indeterminate => "Indeterminate",
            Prop::Horizontal => "Horizontal",
            Prop::Invalid => "Invalid",
            Prop::Multiple => "Multiple",
            Prop::Underline => "Underline",
            Prop::Collapsed => "Collapsed",
            Prop::Label => "Label",
            Prop::Description => "Description",
            Prop::Title => "Title",
            Prop::Center => "Center",
        }
    }

    /// The on and off value of a flag prop. None for the three appearance props.
    pub fn flag(self, props: &Props) -> Option<bool> {
        match self {
            Prop::Variant | Prop::Color | Prop::Size => None,
            Prop::Disabled => Some(props.disabled),
            Prop::Loading => Some(props.loading),
            Prop::Indeterminate => Some(props.indeterminate),
            Prop::Horizontal => Some(props.horizontal),
            Prop::Invalid => Some(props.invalid),
            Prop::Multiple => Some(props.multiple),
            Prop::Underline => Some(props.underline),
            Prop::Collapsed => Some(props.collapsed),
            Prop::Label => Some(props.label),
            Prop::Description => Some(props.description),
            Prop::Title => Some(props.title),
            Prop::Center => Some(props.center),
        }
    }

    pub fn set_flag(self, props: &mut Props, on: bool) {
        match self {
            Prop::Variant | Prop::Color | Prop::Size => {}
            Prop::Disabled => props.disabled = on,
            Prop::Loading => props.loading = on,
            Prop::Indeterminate => props.indeterminate = on,
            Prop::Horizontal => props.horizontal = on,
            Prop::Invalid => props.invalid = on,
            Prop::Multiple => props.multiple = on,
            Prop::Underline => props.underline = on,
            Prop::Collapsed => props.collapsed = on,
            Prop::Label => props.label = on,
            Prop::Description => props.description = on,
            Prop::Title => props.title = on,
            Prop::Center => props.center = on,
        }
    }

    /// The builder call for the current value, or None when there's nothing to write because
    /// it's the default or the component takes it some other way.
    pub fn code(self, page: Page, props: &Props) -> Option<String> {
        let defaults = Props::defaults(page);
        let on = self.flag(props).unwrap_or(false);
        let flag_default = self.flag(&defaults).unwrap_or(false);
        match self {
            Prop::Variant => (props.variant != defaults.variant)
                .then(|| format!(".variant(Variant::{:?})", props.variant)),
            Prop::Color if props.color == defaults.color => None,
            Prop::Color if page == Page::Spinner => Some(format!(
                ".color(cx.theme().color(Color::{:?}))",
                props.color
            )),
            Prop::Color => Some(format!(".color(Color::{:?})", props.color)),
            // The Badge page's size goes to the avatar inside it.
            Prop::Size if page == Page::Badge => None,
            Prop::Size if page == Page::Icon => (props.size != defaults.size)
                .then(|| format!(".size(px({}.))", icon_size(props.size))),
            Prop::Size => (props.size != defaults.size)
                .then(|| format!(".size(ControlSize::{:?})", props.size)),
            // Table's single mode differs from its default of no selection, so it's always set.
            Prop::Multiple if page == Page::Table => Some(format!(
                ".selection_mode(SelectionMode::{})",
                if on { "Multiple" } else { "Single" }
            )),
            // Select and Combobox take several values through other methods, the snippet shows both.
            Prop::Multiple => None,
            _ if on == flag_default => None,
            Prop::Indeterminate if page == Page::Progress => Some(".value(None)".into()),
            Prop::Horizontal => Some(".orientation(Orientation::Horizontal)".into()),
            // Field's error is the message itself, not an Option like the controls take.
            Prop::Invalid if page == Page::Field => {
                Some(format!(".error(\"{}\")", error_message(page)))
            }
            Prop::Invalid => Some(format!(".error(Some(\"{}\"))", error_message(page))),
            Prop::Label => Some(".label(\"Notify me about\")".into()),
            Prop::Description => Some(".description(\"Sent to your email\")".into()),
            Prop::Title => Some(".title(\"Notes\")".into()),
            Prop::Center => Some(".center(Input::new(&self.search).size(ControlSize::Sm))".into()),
            Prop::Underline => Some(".variant(TabsVariant::Underline)".into()),
            _ => Some(format!(".{}(true)", self.method_name())),
        }
    }

    /// The method a snippet line is dropped for when this prop is back at its default. None
    /// where the snippet's own call should stay, like Progress's value.
    fn default_method(self, page: Page) -> Option<&'static str> {
        match (self, page) {
            (Prop::Multiple, _)
            | (Prop::Size, Page::Badge)
            | (Prop::Indeterminate, Page::Progress) => None,
            _ => Some(self.method_name()),
        }
    }

    fn method_name(self) -> &'static str {
        match self {
            Prop::Variant => "variant",
            Prop::Color => "color",
            Prop::Size => "size",
            Prop::Disabled => "disabled",
            Prop::Loading => "loading",
            Prop::Indeterminate => "indeterminate",
            Prop::Horizontal => "orientation",
            Prop::Invalid => "error",
            Prop::Multiple => "selection_mode",
            Prop::Underline => "variant",
            Prop::Collapsed => "collapsed",
            Prop::Label => "label",
            Prop::Description => "description",
            Prop::Title => "title",
            Prop::Center => "center",
        }
    }

    /// The method, its argument type and the component's default, for the API tab.
    pub fn api(self, page: Page) -> (String, &'static str, String) {
        let d = Props::defaults(page);
        let (method, ty, default): (&str, &str, String) = match self {
            Prop::Variant => ("variant", "Variant", format!("{:?}", d.variant)),
            Prop::Color if page == Page::Spinner => {
                ("color", "impl Into<Hsla>", "foreground".into())
            }
            Prop::Color => ("color", "Color", format!("{:?}", d.color)),
            Prop::Size if page == Page::Icon => ("size", "impl Into<Pixels>", "16px".into()),
            Prop::Size => ("size", "ControlSize", format!("{:?}", d.size)),
            Prop::Indeterminate if page == Page::Progress => {
                ("value", "Option<f32>", "Some(0.0)".into())
            }
            Prop::Horizontal => ("orientation", "Orientation", "Vertical".into()),
            Prop::Invalid if page == Page::Field => {
                ("error", "impl Into<SharedString>", "None".into())
            }
            Prop::Invalid => ("error", "Option<impl Into<SharedString>>", "None".into()),
            Prop::Label | Prop::Description | Prop::Title => {
                (self.method_name(), "impl Into<SharedString>", "None".into())
            }
            Prop::Center => ("center", "impl IntoElement", "None".into()),
            Prop::Multiple if page == Page::Table => {
                ("selection_mode", "SelectionMode", "None".into())
            }
            Prop::Multiple => ("selected_values", "Vec<SharedString>", "empty".into()),
            Prop::Underline => ("variant", "TabsVariant", "Solid".into()),
            _ => (self.method_name(), "bool", "false".into()),
        };
        (format!(".{method}()"), ty, default)
    }
}

/// The pixel size the Icon page's Size control stands for. Md is the icon's own default.
pub fn icon_size(size: ControlSize) -> f32 {
    match size {
        ControlSize::Sm => 14.,
        ControlSize::Md => 16.,
        ControlSize::Lg => 20.,
    }
}

fn error_message(page: Page) -> &'static str {
    match page {
        Page::Input => "This name is already taken",
        Page::Textarea => "Notes can't be empty",
        Page::DatePicker => "Pick a weekday",
        Page::Field => "Pick at least one",
        _ => "Something's wrong",
    }
}

impl Page {
    pub fn props(self) -> &'static [Prop] {
        use Prop::*;
        match self {
            Page::Button => &[Variant, Color, Size, Disabled, Loading],
            Page::Checkbox => &[Color, Size, Indeterminate, Disabled],
            Page::Switch | Page::Slider => &[Color, Size, Disabled],
            Page::Radio => &[Color, Size, Horizontal, Disabled],
            Page::Input | Page::Textarea | Page::DatePicker => &[Size, Invalid, Disabled],
            Page::NumberInput | Page::Pagination => &[Size, Disabled],
            Page::Select | Page::Combobox => &[Size, Multiple, Disabled],
            Page::ColorPicker => &[Size, Disabled],
            Page::ScrubField => &[Disabled],
            Page::SegmentedControl => &[Color, Size],
            Page::ToggleGroup => &[Size],
            Page::Badge | Page::Avatar => &[Color, Size],
            Page::Chip => &[Variant, Color, Size],
            Page::Progress => &[Color, Size, Indeterminate],
            Page::Alert => &[Variant, Color],
            Page::Spinner => &[Color],
            Page::Table => &[Multiple],
            Page::Tabs => &[Size, Underline],
            Page::Sidebar => &[Collapsed],
            Page::Field => &[Label, Description, Invalid],
            Page::TitleBar => &[Title, Center],
            Page::Icon => &[Size],
            _ => &[],
        }
    }
}

/// The page's snippet with its props applied: a call already in the first builder chain is
/// replaced, a missing one is added under the constructor.
pub fn code(page: Page, props: &Props) -> String {
    let snippet = crate::code::snippet(page);
    let mut lines: Vec<String> = snippet.lines().map(str::to_string).collect();
    let Some(start) = lines
        .iter()
        .position(|line| line.starts_with(|c: char| c.is_ascii_uppercase()) && line.contains("::"))
    else {
        return snippet.to_string();
    };
    let mut end = start + 1;
    while end < lines.len() && lines[end].starts_with("    ") {
        end += 1;
    }
    let mut insert_at = start + 1;
    for prop in page.props() {
        let call = prop.code(page, props);
        let method = match &call {
            Some(call) => call.split('(').next().unwrap_or_default().to_string(),
            None => match prop.default_method(page) {
                Some(method) => format!(".{method}"),
                None => continue,
            },
        } + "(";
        let existing = lines[start + 1..end]
            .iter()
            .position(|line| line.trim_start().starts_with(&method))
            .map(|ix| start + 1 + ix);
        match (call, existing) {
            (Some(call), Some(ix)) => lines[ix] = format!("    {call}"),
            (Some(call), None) => {
                lines.insert(insert_at, format!("    {call}"));
                insert_at += 1;
                end += 1;
            }
            (None, Some(ix)) => {
                lines.remove(ix);
                end -= 1;
                if ix < insert_at {
                    insert_at -= 1;
                }
            }
            (None, None) => {}
        }
    }
    lines.join("\n")
}
