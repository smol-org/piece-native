mod assets;
mod components;
pub mod custom;
mod icon;
pub mod motion;
mod names;
pub mod theme;
mod util;

use gpui::{
    App, Bounds, Pixels, SharedString, Size, TitlebarOptions, WindowBackgroundAppearance,
    WindowBounds, WindowDecorations, WindowOptions, point, px,
};

pub use assets::Assets;
pub use components::{
    Accordion, AccordionItem, AccordionVariant, Alert, AnchoredTooltip, Avatar, AvatarGroup, Badge,
    BreadcrumbItem, Breadcrumbs, Button, Calendar, Card, Checkbox, Chip, CircularProgress,
    ColorPicker, Combobox, Command, CommandPalette, ContextMenu, Date, DatePicker, Divider, Drawer,
    DrawerPlacement, DrawerSize, DropdownMenu, EmptyState, Field, Input, InputEvent, InputState,
    InputVariant, Kbd, ListRow, Markdown, MenuItem, Modal, ModalSize, NumberInput, Orientation,
    Pagination, Placement, Popover, Progress, RadioGroup, RadioOption, Root, ScrollSource,
    Scrollbar, ScrubField, SegmentItem, SegmentedControl, Select, SelectOption, SelectionMode,
    Sidebar, SidebarItem, SidebarSection, Skeleton, Slider, SortDirection, Spinner, SplitPane,
    Step, Steps, Switch, TabItem, Table, TableColumn, Tabs, TabsVariant, TitleBar, Toast,
    ToggleGroup, ToggleItem, Tooltip, TooltipPlacement, Tree, TreeItem, dismiss_toast, toast,
    toast_promise, update_toast,
};
pub use gpui;
pub use icon::{Icon, IconName, IconVariant};
pub use theme::{
    Accent, ActiveTheme, Appearance, Color, Radius, Size as ControlSize, Theme, ThemePreference,
    Variant,
};
pub use util::{h_flex, mix, tabular_figures, v_flex};

/// Call once at startup, before opening a window.
pub fn init(cx: &mut App) {
    if let Some(font) = assets::Fonts::get("fonts/InterVariable.ttf")
        && let Err(error) = cx.text_system().add_fonts(vec![font.data])
    {
        log::error!("failed to load Inter: {error:#}");
    }
    theme::Theme::init(cx);
    components::input::bind_keys(cx);
    components::bind_keys(cx);
}

/// Window options for a frameless window that `Root` and `TitleBar` draw the chrome for.
pub fn window_options(
    title: impl Into<SharedString>,
    size: Size<Pixels>,
    cx: &App,
) -> WindowOptions {
    WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(Bounds::centered(None, size, cx))),
        titlebar: Some(TitlebarOptions {
            title: Some(title.into()),
            appears_transparent: true,
            traffic_light_position: Some(point(px(12.), px(12.))),
        }),
        window_background: WindowBackgroundAppearance::Transparent,
        window_decorations: Some(WindowDecorations::Client),
        window_min_size: Some(gpui::size(px(360.), px(240.))),
        ..Default::default()
    }
}
