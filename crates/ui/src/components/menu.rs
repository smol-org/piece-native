use std::{cell::RefCell, rc::Rc};

use gpui::{
    Anchor, AnyElement, App, Bounds, ElementId, Entity, FocusHandle, IntoElement, MouseButton,
    Pixels, Point, RenderOnce, SharedString, Styled, Window, anchored, canvas, deferred, div,
    point, prelude::*, px,
};

use crate::{
    components::{
        Button, CloseSubmenu, Confirm, Dismiss, MENU_CONTEXT, OpenSubmenu, SelectNext,
        SelectPrevious, floating_surface, pop_in,
        popover::{Floating, Placement, anchored_layer},
        presence,
    },
    icon::{Icon, IconName},
    motion::{self, child_id, duration, ease},
    theme::{ActiveTheme, TEXT_BASE, TEXT_XS, radius},
    util::{h_flex, measure},
};

type ItemHandler = Rc<dyn Fn(&mut Window, &mut App)>;

const ROW_PADDING: Pixels = px(8.);
const ROW_GAP: Pixels = px(8.);
const MARK_SIZE: Pixels = px(14.);
const ICON_SIZE: Pixels = px(15.);

#[derive(Clone)]
enum ItemKind {
    Action,
    Check(bool),
    Radio(bool),
    Submenu(Rc<Vec<MenuItem>>),
    Separator,
    Label,
}

#[derive(Clone)]
pub struct MenuItem {
    kind: ItemKind,
    label: SharedString,
    icon: Option<Icon>,
    shortcut: Option<SharedString>,
    danger: bool,
    disabled: bool,
    handler: Option<ItemHandler>,
}

impl MenuItem {
    fn with_kind(kind: ItemKind, label: SharedString, handler: Option<ItemHandler>) -> Self {
        Self {
            kind,
            label,
            icon: None,
            shortcut: None,
            danger: false,
            disabled: false,
            handler,
        }
    }

    pub fn new(
        label: impl Into<SharedString>,
        handler: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        Self::with_kind(ItemKind::Action, label.into(), Some(Rc::new(handler)))
    }

    /// An item with a check mark while `checked`. The handler flips it; the menu doesn't.
    pub fn checkbox(
        label: impl Into<SharedString>,
        checked: bool,
        handler: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        Self::with_kind(
            ItemKind::Check(checked),
            label.into(),
            Some(Rc::new(handler)),
        )
    }

    /// One of a set where a single item is picked, marked with a dot.
    pub fn radio(
        label: impl Into<SharedString>,
        selected: bool,
        handler: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        Self::with_kind(
            ItemKind::Radio(selected),
            label.into(),
            Some(Rc::new(handler)),
        )
    }

    /// Opens `items` beside this one on hover, Enter or the right arrow key.
    pub fn submenu(
        label: impl Into<SharedString>,
        items: impl IntoIterator<Item = MenuItem>,
    ) -> Self {
        Self::with_kind(
            ItemKind::Submenu(Rc::new(items.into_iter().collect())),
            label.into(),
            None,
        )
    }

    pub fn separator() -> Self {
        let mut item = Self::with_kind(ItemKind::Separator, SharedString::default(), None);
        item.disabled = true;
        item
    }

    /// A small heading over the items after it.
    pub fn label(text: impl Into<SharedString>) -> Self {
        let mut item = Self::with_kind(ItemKind::Label, text.into(), None);
        item.disabled = true;
        item
    }

    pub fn icon(mut self, icon: impl Into<Icon>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// Shown on the right. Only a hint, it doesn't bind the key.
    pub fn shortcut(mut self, shortcut: impl Into<SharedString>) -> Self {
        self.shortcut = Some(shortcut.into());
        self
    }

    pub fn danger(mut self, danger: bool) -> Self {
        self.danger = danger;
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    fn selectable(&self) -> bool {
        !matches!(self.kind, ItemKind::Separator | ItemKind::Label) && !self.disabled
    }

    fn has_mark(&self) -> bool {
        matches!(self.kind, ItemKind::Check(_) | ItemKind::Radio(_))
    }

    fn is_submenu(&self) -> bool {
        matches!(self.kind, ItemKind::Submenu(_))
    }
}

fn step(items: &[MenuItem], from: Option<usize>, forward: bool) -> Option<usize> {
    let len = items.len();
    if len == 0 {
        return None;
    }
    let mut ix = from.unwrap_or(if forward { len - 1 } else { 0 });
    for _ in 0..len {
        ix = if forward {
            (ix + 1) % len
        } else {
            (ix + len - 1) % len
        };
        if items[ix].selectable() {
            return Some(ix);
        }
    }
    None
}

/// Where the open submenus are drawn this frame. They sit outside the top surface, so its
/// outside-click check has to let presses inside them through.
type OpenAreas = Rc<RefCell<Vec<Bounds<Pixels>>>>;

/// What every level of one menu shares: the open flag that closes them all, and the submenu
/// areas.
#[derive(Clone)]
struct MenuRoot {
    floating: Floating,
    areas: OpenAreas,
}

impl MenuRoot {
    fn use_state(id: &ElementId, floating: Floating, window: &mut Window, cx: &mut App) -> Self {
        let areas = window
            .use_keyed_state(child_id(id, "areas"), cx, |_, _| OpenAreas::default())
            .read(cx)
            .clone();
        areas.borrow_mut().clear();
        Self { floating, areas }
    }

    fn close_on_outside_click<E: InteractiveElement + ParentElement>(&self, element: E) -> E {
        let (floating, areas) = (self.floating.clone(), self.areas.clone());
        element
            .child(measure(floating.surface.clone()))
            .on_mouse_down_out(move |event, window, cx| {
                let in_submenu = areas
                    .borrow()
                    .iter()
                    .any(|bounds| bounds.contains(&event.position));
                if !in_submenu && !floating.is_click_inside(event.position, window, cx) {
                    floating.set_open(false, window, cx);
                }
            })
    }

    fn run(&self, item: &MenuItem, window: &mut Window, cx: &mut App) {
        self.floating.close(window, cx);
        if let Some(handler) = item.handler.as_ref() {
            handler(window, cx);
        }
    }
}

/// The state a level keeps for the submenu open from it.
#[derive(Clone)]
struct SubmenuState {
    open: Entity<Option<usize>>,
    focus: FocusHandle,
    // Set when the keyboard opened it, so its first item starts highlighted.
    highlight_first: Entity<bool>,
}

impl SubmenuState {
    fn enter(&self, ix: usize, items: &[MenuItem], window: &mut Window, cx: &mut App) -> bool {
        if !items.get(ix).is_some_and(MenuItem::is_submenu) {
            return false;
        }
        self.open.update(cx, |value, cx| {
            *value = Some(ix);
            cx.notify();
        });
        self.highlight_first.update(cx, |value, _| *value = true);
        window.focus(&self.focus, cx);
        true
    }
}

/// How a submenu level gets back to the level that opened it.
struct Parent {
    focus: FocusHandle,
    submenu: SubmenuState,
}

/// One level of a menu: the list with hover and arrow-key highlighting, and the submenu that's
/// open from it.
fn menu_surface(
    id: &ElementId,
    items: Rc<Vec<MenuItem>>,
    root: &MenuRoot,
    focus: &FocusHandle,
    parent: Option<Parent>,
    window: &mut Window,
    cx: &mut App,
) -> gpui::Stateful<gpui::Div> {
    let highlighted: Entity<Option<usize>> =
        window.use_keyed_state(child_id(id, "highlighted"), cx, |_, _| None);
    if let Some(parent) = parent.as_ref()
        && *parent.submenu.highlight_first.read(cx)
    {
        parent
            .submenu
            .highlight_first
            .update(cx, |value, _| *value = false);
        let first = step(&items, None, true);
        highlighted.update(cx, |value, _| *value = first);
    }
    let submenu = SubmenuState {
        open: window.use_keyed_state(child_id(id, "submenu"), cx, |_, _| None),
        focus: window
            .use_keyed_state(child_id(id, "submenu-focus"), cx, |_, cx| cx.focus_handle())
            .read(cx)
            .clone(),
        highlight_first: window.use_keyed_state(child_id(id, "highlight-first"), cx, |_, _| false),
    };
    let current = *highlighted.read(cx);
    let open_submenu = *submenu.open.read(cx);
    // Marks and icons share one leading column: a checked item shows its mark there, anything
    // else its icon. Two columns left a wide empty gutter in menus that mix both.
    let leading = items
        .iter()
        .any(|item| item.has_mark() || item.icon.is_some());

    let mut rows: Vec<AnyElement> = Vec::with_capacity(items.len());
    for (ix, item) in items.iter().enumerate() {
        let theme = cx.theme();
        let (hover_bg, muted, danger, border, foreground, primary) = (
            theme.hover(),
            theme.muted(),
            theme.colors.danger,
            theme.colors.border,
            theme.colors.foreground,
            theme.colors.primary,
        );
        let row =
            match &item.kind {
                ItemKind::Separator => div()
                    .h(px(1.))
                    .mx(px(-4.))
                    .my(px(4.))
                    .bg(border)
                    .into_any_element(),
                // Headings start at the row edge, like the icons. Indented to the item text they
                // floated between the icon column and the labels.
                ItemKind::Label => div()
                    .px(ROW_PADDING)
                    .pt(px(6.))
                    .pb(px(2.))
                    .text_size(TEXT_XS)
                    .font_weight(gpui::FontWeight::MEDIUM)
                    .text_color(muted)
                    .child(item.label.clone())
                    .into_any_element(),
                kind => {
                    let is_open = open_submenu == Some(ix);
                    let is_highlighted = (current == Some(ix) || is_open) && item.selectable();
                    let text_color = if item.danger { danger } else { foreground };
                    let (hover_state, hover_submenu) = (highlighted.clone(), submenu.open.clone());
                    let level_focus = focus.clone();
                    let is_submenu = item.is_submenu();
                    let (run_root, run_item) = (root.clone(), item.clone());
                    let mark = match kind {
                        ItemKind::Check(true) => Some(
                            Icon::new(IconName::Check)
                                .size(MARK_SIZE)
                                .color(primary)
                                .into_any_element(),
                        ),
                        ItemKind::Radio(true) => Some(
                            div()
                                .size(px(6.))
                                .rounded_full()
                                .bg(primary)
                                .into_any_element(),
                        ),
                        _ => None,
                    };
                    let role = match kind {
                        ItemKind::Check(_) => gpui::accesskit::Role::MenuItemCheckBox,
                        ItemKind::Radio(_) => gpui::accesskit::Role::MenuItemRadio,
                        _ => gpui::accesskit::Role::MenuItem,
                    };
                    let toggled = match kind {
                        ItemKind::Check(on) | ItemKind::Radio(on) => Some(*on),
                        _ => None,
                    };
                    let nested = match (kind, is_open) {
                        (ItemKind::Submenu(children), true) => {
                            let nested_id = ElementId::NamedChild(
                                std::sync::Arc::new(id.clone()),
                                item.label.clone(),
                            );
                            let surface = menu_surface(
                                &nested_id,
                                children.clone(),
                                root,
                                &submenu.focus,
                                Some(Parent {
                                    focus: focus.clone(),
                                    submenu: submenu.clone(),
                                }),
                                window,
                                cx,
                            );
                            Some(submenu_layer(surface, root.areas.clone()))
                        }
                        _ => None,
                    };
                    h_flex()
                        .id(("menu-item", ix))
                        .relative()
                        .h(px(28.))
                        .px(ROW_PADDING)
                        .gap(ROW_GAP)
                        .rounded(radius::SM)
                        .text_color(text_color)
                        .when(is_highlighted, |this| {
                            this.bg(if item.danger {
                                danger.opacity(0.12)
                            } else {
                                hover_bg
                            })
                        })
                        .when(item.disabled, |this| this.opacity(0.45))
                        .role(role)
                        .aria_label(item.label.clone())
                        .when_some(toggled, |this, on| this.aria_toggled(on.into()))
                        .when(is_submenu, |this| this.aria_expanded(is_open))
                        .when(item.selectable(), |this| {
                            this.cursor_pointer()
                                .on_hover(move |hovered, window, cx| {
                                    if *hovered {
                                        hover_state.update(cx, |value, cx| {
                                            *value = Some(ix);
                                            cx.notify();
                                        });
                                        hover_submenu.update(cx, |value, cx| {
                                            *value = is_submenu.then_some(ix);
                                            cx.notify();
                                        });
                                        // Keys go to the level under the pointer.
                                        if !level_focus.is_focused(window) {
                                            window.focus(&level_focus, cx);
                                        }
                                    }
                                })
                                .when(!is_submenu, |this| {
                                    this.on_click(move |_, window, cx| {
                                        run_root.run(&run_item, window, cx)
                                    })
                                })
                        })
                        .when(leading, |this| {
                            let icon = item
                                .icon
                                .clone()
                                .map(|icon| icon.size_if_unset(ICON_SIZE).into_any_element());
                            this.child(
                                div()
                                    .size(ICON_SIZE)
                                    .flex_none()
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .children(mark.or(icon)),
                            )
                        })
                        .child(div().flex_1().child(item.label.clone()))
                        .children(item.shortcut.clone().map(|shortcut| {
                            div().text_size(TEXT_XS).text_color(muted).child(shortcut)
                        }))
                        .when(is_submenu, |this| {
                            this.child(Icon::new(IconName::ChevronRight).size(px(14.)).color(muted))
                        })
                        .children(nested)
                        .into_any_element()
                }
            };
        rows.push(row);
    }

    let (next_items, prev_items, confirm_items, open_items) =
        (items.clone(), items.clone(), items.clone(), items);
    let (next_state, prev_state, confirm_state, open_state) = (
        highlighted.clone(),
        highlighted.clone(),
        highlighted.clone(),
        highlighted,
    );
    let (confirm_submenu, open_submenu_state) = (submenu.clone(), submenu);
    let (dismiss, confirm_root) = (root.floating.clone(), root.clone());

    floating_surface(cx)
        .id(child_id(id, "surface"))
        .occlude()
        .track_focus(focus)
        .key_context(MENU_CONTEXT)
        .min_w(px(180.))
        .p(px(4.))
        .flex()
        .flex_col()
        .text_size(TEXT_BASE)
        .role(gpui::accesskit::Role::Menu)
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .on_action(move |_: &Dismiss, window, cx| dismiss.close(window, cx))
        .on_action(move |_: &SelectNext, _, cx| {
            next_state.update(cx, |value, cx| {
                *value = step(&next_items, *value, true);
                cx.notify();
            })
        })
        .on_action(move |_: &SelectPrevious, _, cx| {
            prev_state.update(cx, |value, cx| {
                *value = step(&prev_items, *value, false);
                cx.notify();
            })
        })
        .on_action(move |_: &Confirm, window, cx| {
            let Some(ix) = *confirm_state.read(cx) else {
                return;
            };
            if confirm_submenu.enter(ix, &confirm_items, window, cx) {
                return;
            }
            if let Some(item) = confirm_items.get(ix).filter(|item| item.selectable()) {
                confirm_root.run(item, window, cx);
            }
        })
        .on_action(move |_: &OpenSubmenu, window, cx| {
            if let Some(ix) = *open_state.read(cx) {
                open_submenu_state.enter(ix, &open_items, window, cx);
            }
        })
        .when_some(parent, |this, parent| {
            this.on_action(move |_: &CloseSubmenu, window, cx| {
                parent.submenu.open.update(cx, |value, cx| {
                    *value = None;
                    cx.notify();
                });
                window.focus(&parent.focus, cx);
            })
        })
        .children(rows)
}

/// Places a submenu just right of the row it opens from, and records where it landed.
fn submenu_layer(surface: gpui::Stateful<gpui::Div>, areas: OpenAreas) -> impl IntoElement {
    div().absolute().top(px(-5.)).left_full().child(
        deferred(
            anchored()
                .anchor(Anchor::TopLeft)
                .offset(point(px(4.), px(0.)))
                .snap_to_window_with_margin(px(8.))
                .child(
                    div().relative().child(surface).child(
                        canvas(
                            move |bounds, _, _| areas.borrow_mut().push(bounds),
                            |_, _, _, _| {},
                        )
                        .absolute()
                        .inset_0(),
                    ),
                ),
        )
        .with_priority(2),
    )
}

#[derive(IntoElement)]
pub struct DropdownMenu {
    id: ElementId,
    trigger: Option<AnyElement>,
    button: Option<Button>,
    items: Vec<MenuItem>,
    placement: Placement,
}

impl DropdownMenu {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            trigger: None,
            button: None,
            items: Vec::new(),
            placement: Placement::BottomStart,
        }
    }

    pub fn trigger(mut self, trigger: impl IntoElement) -> Self {
        self.trigger = Some(trigger.into_any_element());
        self
    }

    /// A button as the trigger, with a chevron at its end that turns while the menu is open.
    pub fn button(mut self, button: Button) -> Self {
        self.button = Some(button);
        self
    }

    pub fn item(mut self, item: MenuItem) -> Self {
        self.items.push(item);
        self
    }

    pub fn items(mut self, items: impl IntoIterator<Item = MenuItem>) -> Self {
        self.items.extend(items);
        self
    }

    pub fn placement(mut self, placement: Placement) -> Self {
        self.placement = placement;
        self
    }
}

impl RenderOnce for DropdownMenu {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let floating = Floating::use_state(&self.id, window, cx);
        let root = MenuRoot::use_state(&self.id, floating.clone(), window, cx);
        let shown = presence(
            child_id(&self.id, "presence"),
            floating.is_open(cx),
            window,
            cx,
        );
        floating.track_surface(shown.is_some(), window, cx);
        let chevron = motion::tween(
            child_id(&self.id, "chevron"),
            if floating.is_open(cx) { 1. } else { 0. },
            duration::GLIDE,
            ease::out_quint,
            window,
            cx,
        );
        let button = self.button.map(|button| {
            button.end_icon(Icon::new(IconName::ChevronDown).rotation(0.5 * chevron))
        });
        let placement = self.placement;
        let items = Rc::new(self.items);

        floating
            .toggle_from_trigger(div().id(self.id.clone()))
            .relative()
            .flex_none()
            .child(floating.measure_trigger())
            .children(self.trigger)
            .children(button)
            .when_some(shown, |this, t| {
                let surface = root.close_on_outside_click(menu_surface(
                    &self.id,
                    items,
                    &root,
                    &floating.focus,
                    None,
                    window,
                    cx,
                ));
                this.child(anchored_layer(
                    placement,
                    pop_in(surface, t, placement.origin()),
                ))
            })
    }
}

/// Opens a menu at the pointer on right click anywhere over its child.
#[derive(IntoElement)]
pub struct ContextMenu {
    id: ElementId,
    child: Option<AnyElement>,
    items: Vec<MenuItem>,
}

impl ContextMenu {
    pub fn new(id: impl Into<ElementId>, child: impl IntoElement) -> Self {
        Self {
            id: id.into(),
            child: Some(child.into_any_element()),
            items: Vec::new(),
        }
    }

    pub fn item(mut self, item: MenuItem) -> Self {
        self.items.push(item);
        self
    }

    pub fn items(mut self, items: impl IntoIterator<Item = MenuItem>) -> Self {
        self.items.extend(items);
        self
    }
}

impl RenderOnce for ContextMenu {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let floating = Floating::use_state(&self.id, window, cx);
        let root = MenuRoot::use_state(&self.id, floating.clone(), window, cx);
        let position: Entity<Point<Pixels>> =
            window.use_keyed_state(child_id(&self.id, "position"), cx, |_, _| Point::default());
        let shown = presence(
            child_id(&self.id, "presence"),
            floating.is_open(cx),
            window,
            cx,
        );
        floating.track_surface(shown.is_some(), window, cx);
        let opener = floating.clone();
        let set_position = position.clone();
        let at = *position.read(cx);
        let items = Rc::new(self.items);

        div()
            .id(self.id.clone())
            .on_mouse_down(MouseButton::Right, move |event, window, cx| {
                set_position.update(cx, |value, _| *value = event.position);
                opener.set_open(true, window, cx);
                cx.stop_propagation();
            })
            .children(self.child)
            .when_some(shown, |this, t| {
                let surface = root.close_on_outside_click(menu_surface(
                    &self.id,
                    items,
                    &root,
                    &floating.focus,
                    None,
                    window,
                    cx,
                ));
                this.child(
                    deferred(
                        anchored()
                            .position(at)
                            .snap_to_window_with_margin(px(8.))
                            .child(pop_in(surface, t, Placement::BottomStart.origin())),
                    )
                    .with_priority(1),
                )
            })
    }
}
