pub(crate) mod accordion;
pub(crate) mod alert;
pub(crate) mod avatar;
pub(crate) mod badge;
pub(crate) mod breadcrumbs;
pub(crate) mod button;
pub(crate) mod calendar;
pub(crate) mod card;
pub(crate) mod checkbox;
pub(crate) mod chip;
pub(crate) mod color_picker;
pub(crate) mod combobox;
pub(crate) mod command_palette;
pub(crate) mod date_picker;
pub(crate) mod divider;
pub(crate) mod drawer;
pub(crate) mod empty_state;
pub(crate) mod field;
pub(crate) mod input;
pub(crate) mod kbd;
pub(crate) mod list_row;
pub(crate) mod markdown;
pub(crate) mod menu;
pub(crate) mod modal;
pub(crate) mod number_input;
pub(crate) mod pagination;
pub(crate) mod popover;
pub(crate) mod progress;
pub(crate) mod radio;
pub(crate) mod root;
pub(crate) mod scrollbar;
pub(crate) mod scrub_field;
pub(crate) mod segmented;
pub(crate) mod select;
pub(crate) mod selectable;
pub(crate) mod sidebar;
pub(crate) mod skeleton;
pub(crate) mod slider;
pub(crate) mod spinner;
pub(crate) mod split;
pub(crate) mod steps;
pub(crate) mod switch;
pub(crate) mod table;
pub(crate) mod tabs;
#[cfg(test)]
mod tests;
pub(crate) mod title_bar;
pub(crate) mod toast;
pub(crate) mod toggle_group;
pub(crate) mod tooltip;
pub(crate) mod tree;

use std::rc::Rc;

use gpui::{
    App, BoxShadow, Div, ElementId, FocusHandle, KeyBinding, Point, Styled, Window, actions, point,
    px,
};

use crate::{
    motion::{self, duration, ease},
    theme::{ActiveTheme, BLUR},
};

pub use accordion::{Accordion, AccordionItem, AccordionVariant};
pub use alert::Alert;
pub use avatar::{Avatar, AvatarGroup};
pub use badge::Badge;
pub use breadcrumbs::{BreadcrumbItem, Breadcrumbs};
pub use button::Button;
pub use calendar::{Calendar, Date};
pub use card::Card;
pub use checkbox::Checkbox;
pub use chip::Chip;
pub use color_picker::ColorPicker;
pub use combobox::Combobox;
pub use command_palette::{Command, CommandPalette};
pub use date_picker::DatePicker;
pub use divider::Divider;
pub use drawer::{Drawer, DrawerPlacement, DrawerSize};
pub use empty_state::EmptyState;
pub use field::Field;
pub use input::{Input, InputEvent, InputState, InputVariant};
pub use kbd::Kbd;
pub use list_row::ListRow;
pub use markdown::Markdown;
pub use menu::{ContextMenu, DropdownMenu, MenuItem};
pub use modal::{Modal, ModalSize};
pub use number_input::NumberInput;
pub use pagination::Pagination;
pub use popover::{Placement, Popover};
pub use progress::{CircularProgress, Progress};
pub use radio::{Orientation, RadioGroup, RadioOption};
pub use root::Root;
pub use scrollbar::{ScrollSource, Scrollbar};
pub use scrub_field::ScrubField;
pub use segmented::{SegmentItem, SegmentedControl};
pub use select::{Select, SelectOption};
pub use sidebar::{Sidebar, SidebarItem, SidebarSection};
pub use skeleton::Skeleton;
pub use slider::Slider;
pub use spinner::Spinner;
pub use split::SplitPane;
pub use steps::{Step, Steps};
pub use switch::Switch;
pub use table::{SelectionMode, SortDirection, Table, TableColumn};
pub use tabs::{TabItem, Tabs, TabsVariant};
pub use title_bar::TitleBar;
pub use toast::{Toast, dismiss_toast, toast, toast_promise, update_toast};
pub use toggle_group::{ToggleGroup, ToggleItem};
pub use tooltip::{AnchoredTooltip, Tooltip, TooltipPlacement};
pub use tree::{Tree, TreeItem};

actions!(
    piece_native,
    [
        Dismiss,
        SelectNext,
        SelectPrevious,
        Confirm,
        OpenSubmenu,
        CloseSubmenu,
        FocusNext,
        FocusPrevious,
        StepUp,
        StepDown
    ]
);

pub(crate) use crate::names::{MENU_CONTEXT, MODAL_CONTEXT, STEPPER_CONTEXT};

pub(crate) fn bind_keys(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("escape", Dismiss, Some(MENU_CONTEXT)),
        KeyBinding::new("down", SelectNext, Some(MENU_CONTEXT)),
        KeyBinding::new("up", SelectPrevious, Some(MENU_CONTEXT)),
        KeyBinding::new("enter", Confirm, Some(MENU_CONTEXT)),
        KeyBinding::new("right", OpenSubmenu, Some(MENU_CONTEXT)),
        KeyBinding::new("left", CloseSubmenu, Some(MENU_CONTEXT)),
        KeyBinding::new("escape", Dismiss, Some(MODAL_CONTEXT)),
        KeyBinding::new("right", StepUp, Some(STEPPER_CONTEXT)),
        KeyBinding::new("up", StepUp, Some(STEPPER_CONTEXT)),
        KeyBinding::new("left", StepDown, Some(STEPPER_CONTEXT)),
        KeyBinding::new("down", StepDown, Some(STEPPER_CONTEXT)),
        KeyBinding::new("tab", FocusNext, None),
        KeyBinding::new("shift-tab", FocusPrevious, None),
    ]);
}

/// A tab stop kept across frames under `id`, for a control that takes keyboard focus.
pub fn use_focus(id: &ElementId, window: &mut Window, cx: &mut App) -> FocusHandle {
    window
        .use_keyed_state(motion::child_id(id, "focus"), cx, |_, cx| {
            cx.focus_handle().tab_stop(true)
        })
        .read(cx)
        .clone()
}

/// The ring a control shows while it has keyboard focus. Clicks don't show it.
pub fn focus_ring(cx: &App) -> BoxShadow {
    BoxShadow {
        color: cx.theme().colors.focus.opacity(0.6),
        offset: point(px(0.), px(0.)),
        blur_radius: px(0.),
        spread_radius: px(2.),
        inset: false,
    }
}

/// Makes `element` a tab stop with a focus ring. gpui turns Space and Enter on a focused
/// element into a click, so `on_click` handlers work from the keyboard as they are.
pub fn focusable<E>(element: E, focus: &FocusHandle, cx: &App) -> E
where
    E: gpui::InteractiveElement + Styled,
{
    let ring = focus_ring(cx);
    element
        .track_focus(focus)
        .focus_visible(move |style| style.shadow(vec![ring]))
}

/// Moves focus to the next (or previous) tab stop inside `container`, wrapping around, so Tab
/// can't leave an open modal. gpui has no focus trap, so this steps through the window's tab
/// order until focus lands inside, and falls back to `container` when nothing inside takes it.
pub(crate) fn cycle_focus_within(
    container: &FocusHandle,
    forward: bool,
    window: &mut Window,
    cx: &mut App,
) {
    let mut first = None;
    loop {
        if forward {
            window.focus_next(cx);
        } else {
            window.focus_prev(cx);
        }
        let Some(focused) = window.focused(cx) else {
            break;
        };
        if container.contains(&focused, window) {
            return;
        }
        match &first {
            None => first = Some(focused),
            Some(start) if *start == focused => break,
            Some(_) => {}
        }
    }
    window.focus(container, cx);
}

/// Whether `focus` should show its ring, for a control that draws the ring on a part of itself
/// rather than its whole focusable row.
pub(crate) fn shows_focus(focus: &FocusHandle, window: &Window) -> bool {
    focus.is_focused(window) && window.last_input_was_keyboard()
}

pub(crate) type ChangeHandler<T> = Rc<dyn Fn(&T, &mut Window, &mut App)>;
pub(crate) type ClickHandler = Rc<dyn Fn(&gpui::ClickEvent, &mut Window, &mut App)>;

/// How far a floating surface is through opening, while it is open or still fading out.
/// `None` once it has fully closed and can stop rendering.
pub(crate) fn presence(
    id: ElementId,
    open: bool,
    window: &mut Window,
    cx: &mut App,
) -> Option<f32> {
    let t = motion::tween_in_out(
        id,
        open,
        window,
        cx,
        (duration::POPOVER_FADE, ease::out_quint),
        (duration::POPOVER_CLOSE, ease::in_quint),
    );
    (open || t > 0.001).then_some(t)
}

/// The look of popovers, menus and select lists: translucent over a backdrop blur.
pub fn floating_surface(cx: &App) -> Div {
    let theme = cx.theme();
    gpui::div()
        .bg(theme.floating_bg())
        .backdrop_blur(BLUR)
        .border_1()
        .border_color(theme.floating_border())
        .rounded(crate::theme::radius::LG)
        .shadow_lg()
        .text_color(theme.colors.foreground)
}

/// Fades and scales a surface from 0.92 at the edge it opens from.
pub(crate) fn pop_in<E: Styled>(element: E, t: f32, origin: Point<f32>) -> E {
    let scale = 0.92 + 0.08 * t;
    element
        .opacity(t)
        .layer_scale(scale.max(0.01))
        .layer_scale_origin(origin)
}

pub(crate) fn top_origin() -> Point<f32> {
    point(0.5, 0.)
}
