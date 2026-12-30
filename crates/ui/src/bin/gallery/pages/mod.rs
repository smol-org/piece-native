mod display;
mod inputs;
mod navigation;
mod overlays;

use gpui::{AnyElement, Context, Window};

use crate::gallery::{Gallery, Page};

pub fn render(gallery: &mut Gallery, window: &mut Window, cx: &mut Context<Gallery>) -> AnyElement {
    match gallery.page {
        Page::Button
        | Page::Checkbox
        | Page::ColorPicker
        | Page::Combobox
        | Page::DatePicker
        | Page::Field
        | Page::Input
        | Page::NumberInput
        | Page::Radio
        | Page::ScrubField
        | Page::SegmentedControl
        | Page::Select
        | Page::Slider
        | Page::Switch
        | Page::Textarea
        | Page::ToggleGroup => inputs::render(gallery, window, cx),
        Page::Alert
        | Page::Avatar
        | Page::Badge
        | Page::Calendar
        | Page::Card
        | Page::Chip
        | Page::Divider
        | Page::EmptyState
        | Page::Icon
        | Page::Kbd
        | Page::ListRow
        | Page::Markdown
        | Page::Progress
        | Page::Scrollbar
        | Page::Skeleton
        | Page::Spinner
        | Page::SplitPane
        | Page::Table
        | Page::Tree => display::render(gallery, window, cx),
        Page::Accordion
        | Page::Breadcrumbs
        | Page::Pagination
        | Page::Sidebar
        | Page::Steps
        | Page::Tabs
        | Page::TitleBar => navigation::render(gallery, window, cx),
        Page::CommandPalette
        | Page::ContextMenu
        | Page::Drawer
        | Page::Dropdown
        | Page::Modal
        | Page::Popover
        | Page::Toast
        | Page::Tooltip => overlays::render(gallery, window, cx),
    }
}
