use std::{collections::HashSet, rc::Rc};

use gpui::{
    AnyElement, App, ElementId, Entity, IntoElement, ListSizingBehavior, Pixels, RenderOnce,
    ScrollStrategy, SharedString, Styled, UniformListScrollHandle, Window, div, prelude::*, px,
    uniform_list,
};

use crate::{
    components::{ChangeHandler, Checkbox, focus_ring, shows_focus, use_focus},
    icon::{Icon, IconName},
    motion::child_id,
    theme::{ActiveTheme, Size, TEXT_BASE, TEXT_XS, radius},
    util::h_flex,
};

const ROW_HEIGHT: Pixels = px(32.);
const CHECK_COLUMN: Pixels = px(36.);

#[derive(Clone)]
pub struct TableColumn {
    key: SharedString,
    title: SharedString,
    width: Option<Pixels>,
    sortable: bool,
    align_end: bool,
}

impl TableColumn {
    pub fn new(key: impl Into<SharedString>, title: impl Into<SharedString>) -> Self {
        Self {
            key: key.into(),
            title: title.into(),
            width: None,
            sortable: false,
            align_end: false,
        }
    }

    /// A fixed width. Columns without one share the space left.
    pub fn width(mut self, width: Pixels) -> Self {
        self.width = Some(width);
        self
    }

    pub fn sortable(mut self) -> Self {
        self.sortable = true;
        self
    }

    /// Right-aligns the column, for numbers.
    pub fn align_end(mut self) -> Self {
        self.align_end = true;
        self
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SortDirection {
    Ascending,
    Descending,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SelectionMode {
    #[default]
    None,
    Single,
    /// With a checkbox column. Ctrl-click toggles a row, Shift-click selects a run.
    Multiple,
}

type CellRenderer = Rc<dyn Fn(&SharedString, &SharedString, &mut Window, &mut App) -> AnyElement>;

/// Rows of data under sortable column headers. The table only draws the rows in view, so it
/// handles long lists. It doesn't sort or keep data itself: pass the row keys in display
/// order and a `cell` function, and sort in `on_sort`.
#[derive(IntoElement)]
pub struct Table {
    id: ElementId,
    columns: Vec<TableColumn>,
    rows: Vec<SharedString>,
    cell: Option<CellRenderer>,
    sort: Option<(SharedString, SortDirection)>,
    selection_mode: SelectionMode,
    selected: Vec<SharedString>,
    striped: bool,
    max_height: Pixels,
    empty_text: SharedString,
    on_sort: Option<ChangeHandler<(SharedString, SortDirection)>>,
    on_selection_change: Option<ChangeHandler<Vec<SharedString>>>,
    on_row_action: Option<ChangeHandler<SharedString>>,
}

impl Table {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            columns: Vec::new(),
            rows: Vec::new(),
            cell: None,
            sort: None,
            selection_mode: SelectionMode::None,
            selected: Vec::new(),
            striped: false,
            max_height: px(360.),
            empty_text: "No rows".into(),
            on_sort: None,
            on_selection_change: None,
            on_row_action: None,
        }
    }

    pub fn column(mut self, column: TableColumn) -> Self {
        self.columns.push(column);
        self
    }

    pub fn columns(mut self, columns: impl IntoIterator<Item = TableColumn>) -> Self {
        self.columns.extend(columns);
        self
    }

    /// The row keys, in the order they show.
    pub fn rows(mut self, rows: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        self.rows = rows.into_iter().map(Into::into).collect();
        self
    }

    /// Builds the content of one cell from its row key and column key.
    pub fn cell<E: IntoElement>(
        mut self,
        render: impl Fn(&SharedString, &SharedString, &mut Window, &mut App) -> E + 'static,
    ) -> Self {
        self.cell = Some(Rc::new(move |row, column, window, cx| {
            render(row, column, window, cx).into_any_element()
        }));
        self
    }

    pub fn sort(mut self, sort: Option<(SharedString, SortDirection)>) -> Self {
        self.sort = sort;
        self
    }

    pub fn selection_mode(mut self, mode: SelectionMode) -> Self {
        self.selection_mode = mode;
        self
    }

    pub fn selected(mut self, keys: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        self.selected = keys.into_iter().map(Into::into).collect();
        self
    }

    pub fn striped(mut self, striped: bool) -> Self {
        self.striped = striped;
        self
    }

    /// How tall the body grows before it scrolls under the header.
    pub fn max_height(mut self, height: Pixels) -> Self {
        self.max_height = height;
        self
    }

    pub fn empty_text(mut self, text: impl Into<SharedString>) -> Self {
        self.empty_text = text.into();
        self
    }

    /// Called with the column and direction when a sortable header is pressed.
    pub fn on_sort(
        mut self,
        handler: impl Fn(&(SharedString, SortDirection), &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_sort = Some(Rc::new(handler));
        self
    }

    pub fn on_selection_change(
        mut self,
        handler: impl Fn(&Vec<SharedString>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_selection_change = Some(Rc::new(handler));
        self
    }

    /// Double-click or Enter on a row, like opening it.
    pub fn on_row_action(
        mut self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_row_action = Some(Rc::new(handler));
        self
    }
}

/// The keyboard cursor and where a Shift-click run starts, by row key so they stay on the same
/// row (or drop) when the rows change under them.
#[derive(Default)]
struct Cursor {
    row: Option<SharedString>,
    anchor: Option<SharedString>,
}

/// Everything a row needs, shared by the header, every row and the key handler.
struct Shared {
    columns: Vec<TableColumn>,
    rows: Vec<SharedString>,
    // In the caller's order, which the selection handler gets back.
    selected: Vec<SharedString>,
    // The same keys, for the per-row lookups while rendering.
    selected_set: HashSet<SharedString>,
    mode: SelectionMode,
    on_selection_change: Option<ChangeHandler<Vec<SharedString>>>,
    on_row_action: Option<ChangeHandler<SharedString>>,
}

impl Shared {
    fn position(&self, key: Option<&SharedString>) -> Option<usize> {
        key.and_then(|key| self.rows.iter().position(|row| row == key))
    }

    fn select(&self, keys: Vec<SharedString>, window: &mut Window, cx: &mut App) {
        if let Some(handler) = self.on_selection_change.as_ref() {
            handler(&keys, window, cx);
        }
    }

    fn toggle(&self, ix: usize, window: &mut Window, cx: &mut App) {
        self.select(toggled(&self.selected, &self.rows[ix]), window, cx);
    }

    /// A click on row `ix`, with the modifiers deciding between replace, toggle and run.
    fn click(
        &self,
        ix: usize,
        modifiers: gpui::Modifiers,
        cursor: &Entity<Cursor>,
        window: &mut Window,
        cx: &mut App,
    ) {
        let anchor = self.position(cursor.read(cx).anchor.as_ref());
        let click = Click {
            ix,
            anchor,
            shift: modifiers.shift,
            secondary: modifiers.secondary(cx),
        };
        if let Some(next) = clicked(self.mode, &self.rows, &self.selected, click) {
            self.select(next, window, cx);
        }
        let key = self.rows[ix].clone();
        cursor.update(cx, |cursor, cx| {
            if !modifiers.shift || anchor.is_none() {
                cursor.anchor = Some(key.clone());
            }
            cursor.row = Some(key);
            cx.notify();
        });
    }
}

/// `selected` with `key` added, or taken out if it was in.
fn toggled(selected: &[SharedString], key: &SharedString) -> Vec<SharedString> {
    if selected.contains(key) {
        selected.iter().filter(|k| *k != key).cloned().collect()
    } else {
        selected.iter().cloned().chain([key.clone()]).collect()
    }
}

/// A click on row `ix`, with the row a Shift-click run starts from.
#[derive(Clone, Copy)]
struct Click {
    ix: usize,
    anchor: Option<usize>,
    shift: bool,
    secondary: bool,
}

/// The selection after a click: Shift extends from the anchor, the secondary modifier toggles,
/// a plain click replaces. `None` when the table doesn't select.
fn clicked(
    mode: SelectionMode,
    rows: &[SharedString],
    selected: &[SharedString],
    click: Click,
) -> Option<Vec<SharedString>> {
    let ix = click.ix;
    match (mode, click.anchor) {
        (SelectionMode::None, _) => None,
        (SelectionMode::Single, _) => Some(vec![rows[ix].clone()]),
        (SelectionMode::Multiple, Some(from)) if click.shift => {
            let (low, high) = (from.min(ix), from.max(ix));
            Some(rows[low..=high].to_vec())
        }
        (SelectionMode::Multiple, _) if click.secondary => Some(toggled(selected, &rows[ix])),
        (SelectionMode::Multiple, _) => Some(vec![rows[ix].clone()]),
    }
}

fn sized<E: Styled>(column: &TableColumn, cell: E) -> E {
    let cell = match column.width {
        Some(width) => cell.w(width).flex_none(),
        None => cell.flex_1().min_w(px(0.)),
    };
    if column.align_end {
        cell.justify_end()
    } else {
        cell
    }
}

impl RenderOnce for Table {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let cursor: Entity<Cursor> =
            window.use_keyed_state(child_id(&self.id, "cursor"), cx, |_, _| Cursor::default());
        let scroll: UniformListScrollHandle = window
            .use_keyed_state(child_id(&self.id, "scroll"), cx, |_, _| {
                UniformListScrollHandle::new()
            })
            .read(cx)
            .clone();
        let focus = use_focus(&self.id, window, cx);
        let keyboard = shows_focus(&focus, window);

        let shared = Rc::new(Shared {
            columns: self.columns.clone(),
            rows: self.rows.clone(),
            selected_set: self.selected.iter().cloned().collect(),
            selected: self.selected,
            mode: self.selection_mode,
            on_selection_change: self.on_selection_change.clone(),
            on_row_action: self.on_row_action.clone(),
        });
        let cursor_row = shared.position(cursor.read(cx).row.as_ref());
        let theme = cx.theme();
        let (border, muted, foreground, content2, primary) = (
            theme.colors.border,
            theme.muted(),
            theme.colors.foreground,
            theme.colors.content2,
            theme.colors.primary,
        );
        let ring = focus_ring(cx);
        let multiple = self.selection_mode == SelectionMode::Multiple;
        let row_count = self.rows.len();

        let all_selected = row_count > 0
            && self
                .rows
                .iter()
                .all(|row| shared.selected_set.contains(row));
        let some_selected = !all_selected
            && self
                .rows
                .iter()
                .any(|row| shared.selected_set.contains(row));
        let select_all = {
            let shared = shared.clone();
            move |checked: &bool, window: &mut Window, cx: &mut App| {
                let keys = if *checked {
                    shared.rows.clone()
                } else {
                    Vec::new()
                };
                shared.select(keys, window, cx);
            }
        };

        let header = h_flex()
            .h(ROW_HEIGHT)
            .flex_none()
            .border_b_1()
            .border_color(border)
            .text_size(TEXT_XS)
            .font_weight(gpui::FontWeight::MEDIUM)
            .text_color(muted)
            .when(multiple, |this| {
                this.child(
                    h_flex().w(CHECK_COLUMN).flex_none().px(px(12.)).child(
                        Checkbox::new(child_id(&self.id, "all"), "Select all rows")
                            .size(Size::Sm)
                            .checked(all_selected)
                            .indeterminate(some_selected)
                            .on_change(select_all),
                    ),
                )
            })
            .children(self.columns.iter().enumerate().map(|(ix, column)| {
                let sorted = self
                    .sort
                    .as_ref()
                    .filter(|(key, _)| *key == column.key)
                    .map(|(_, direction)| *direction);
                let next = match sorted {
                    Some(SortDirection::Ascending) => SortDirection::Descending,
                    _ => SortDirection::Ascending,
                };
                let (on_sort, key) = (self.on_sort.clone(), column.key.clone());
                sized(
                    column,
                    h_flex()
                        .id(("column", ix))
                        .h_full()
                        .px(px(12.))
                        .gap(px(4.))
                        .child(column.title.to_uppercase())
                        .when(column.sortable, |this| {
                            this.cursor_pointer()
                                .hover(|style| style.text_color(foreground))
                                .child(
                                    Icon::new(IconName::ChevronDown)
                                        .size(px(12.))
                                        .rotation(if sorted == Some(SortDirection::Ascending) {
                                            0.5
                                        } else {
                                            0.
                                        })
                                        .color(if sorted.is_some() {
                                            foreground
                                        } else {
                                            gpui::transparent_black()
                                        }),
                                )
                                .when_some(on_sort, |this, on_sort| {
                                    this.on_click(move |_, window, cx| {
                                        on_sort(&(key.clone(), next), window, cx)
                                    })
                                })
                        }),
                )
                .into_any_element()
            }));

        let cell = self.cell.clone();
        let striped = self.striped;
        let row_shared = shared.clone();
        let row_cursor = cursor.clone();
        let body = uniform_list(
            child_id(&self.id, "rows"),
            row_count,
            move |range, window, cx| {
                let theme = cx.theme();
                let (selected_bg, hover_bg, stripe) = (
                    primary.opacity(0.1),
                    content2,
                    theme.colors.content2.opacity(0.5),
                );
                range
                    .map(|ix| {
                        let shared = row_shared.clone();
                        let key = shared.rows[ix].clone();
                        let is_selected = shared.selected_set.contains(&key);
                        let is_cursor = keyboard && cursor_row == Some(ix);
                        let (click_shared, click_cursor) = (shared.clone(), row_cursor.clone());
                        let check_shared = shared.clone();
                        let cells: Vec<AnyElement> = shared
                            .columns
                            .iter()
                            .map(|column| {
                                let content = cell
                                    .as_ref()
                                    .map(|cell| cell(&key, &column.key, window, cx));
                                sized(column, h_flex().h_full().px(px(12.)).overflow_hidden())
                                    .children(content)
                                    .into_any_element()
                            })
                            .collect();
                        h_flex()
                            .id(("row", ix))
                            .h(ROW_HEIGHT)
                            .w_full()
                            .when(ix + 1 < shared.rows.len(), |this| {
                                this.border_b_1().border_color(border)
                            })
                            .when(striped && ix % 2 == 1 && !is_selected, |this| {
                                this.bg(stripe)
                            })
                            .when(is_selected, |this| this.bg(selected_bg))
                            .when(!is_selected, |this| this.hover(|style| style.bg(hover_bg)))
                            .when(is_cursor, |this| {
                                this.rounded(radius::SM).shadow(vec![ring.clone()])
                            })
                            .when(
                                shared.mode != SelectionMode::None
                                    || shared.on_row_action.is_some(),
                                |this| this.cursor_pointer(),
                            )
                            .role(gpui::accesskit::Role::Row)
                            .on_click(move |event, window, cx| {
                                if event.click_count() == 2 {
                                    if let Some(handler) = click_shared.on_row_action.as_ref() {
                                        handler(&click_shared.rows[ix], window, cx);
                                    }
                                    return;
                                }
                                click_shared.click(
                                    ix,
                                    event.modifiers(),
                                    &click_cursor,
                                    window,
                                    cx,
                                );
                            })
                            .when(shared.mode == SelectionMode::Multiple, |this| {
                                this.child(
                                    h_flex()
                                        .id(("check-cell", ix))
                                        .w(CHECK_COLUMN)
                                        .flex_none()
                                        .px(px(12.))
                                        // The checkbox toggles; the row's own click would replace the selection.
                                        .on_click(|_, _, cx| cx.stop_propagation())
                                        .child(
                                            Checkbox::new(
                                                ("row-check", ix),
                                                format!("Select row {}", ix + 1),
                                            )
                                            .size(Size::Sm)
                                            .checked(is_selected)
                                            .on_change(move |_, window, cx| {
                                                check_shared.toggle(ix, window, cx)
                                            }),
                                        ),
                                )
                            })
                            .children(cells)
                    })
                    .collect()
            },
        )
        .track_scroll(&scroll)
        .with_sizing_behavior(ListSizingBehavior::Infer)
        .max_h(self.max_height);

        let key_shared = shared;
        let (key_cursor, key_scroll) = (cursor, scroll);
        div()
            .id(self.id.clone())
            .w_full()
            .flex()
            .flex_col()
            .rounded(radius::LG)
            .border_1()
            .border_color(border)
            .overflow_hidden()
            .text_size(TEXT_BASE)
            .text_color(foreground)
            .role(gpui::accesskit::Role::Table)
            .track_focus(&focus)
            .on_key_down(move |event, window, cx| {
                let count = key_shared.rows.len();
                if count == 0 {
                    return;
                }
                let current = key_shared.position(key_cursor.read(cx).row.as_ref());
                let moved = match event.keystroke.key.as_str() {
                    "down" => Some(current.map_or(0, |row| (row + 1).min(count - 1))),
                    "up" => Some(current.map_or(0, |row| row.saturating_sub(1))),
                    "home" => Some(0),
                    "end" => Some(count - 1),
                    "space" => {
                        if let Some(row) = current {
                            cx.stop_propagation();
                            match key_shared.mode {
                                SelectionMode::Multiple => key_shared.toggle(row, window, cx),
                                SelectionMode::Single => key_shared.select(
                                    vec![key_shared.rows[row].clone()],
                                    window,
                                    cx,
                                ),
                                SelectionMode::None => {}
                            }
                        }
                        return;
                    }
                    "enter" => {
                        if let (Some(row), Some(handler)) =
                            (current, key_shared.on_row_action.as_ref())
                        {
                            cx.stop_propagation();
                            handler(&key_shared.rows[row], window, cx);
                        }
                        return;
                    }
                    _ => None,
                };
                if let Some(row) = moved {
                    cx.stop_propagation();
                    key_scroll.scroll_to_item(row, ScrollStrategy::Nearest);
                    let key = key_shared.rows[row].clone();
                    key_cursor.update(cx, |cursor, cx| {
                        cursor.row = Some(key.clone());
                        cursor.anchor = Some(key);
                        cx.notify();
                    });
                    if key_shared.mode == SelectionMode::Single {
                        key_shared.select(vec![key_shared.rows[row].clone()], window, cx);
                    }
                }
            })
            .child(header)
            .map(|this| {
                if row_count == 0 {
                    this.child(
                        div()
                            .h(ROW_HEIGHT * 2.)
                            .flex()
                            .items_center()
                            .justify_center()
                            .text_color(muted)
                            .child(self.empty_text.clone()),
                    )
                } else {
                    this.child(body)
                }
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn keys(keys: &[&str]) -> Vec<SharedString> {
        keys.iter()
            .map(|k| SharedString::from(k.to_string()))
            .collect()
    }

    fn click(ix: usize, anchor: Option<usize>) -> Click {
        Click {
            ix,
            anchor,
            shift: false,
            secondary: false,
        }
    }

    #[test]
    fn toggled_adds_and_removes() {
        let selected = keys(&["a", "c"]);
        assert_eq!(toggled(&selected, &"b".into()), keys(&["a", "c", "b"]));
        assert_eq!(toggled(&selected, &"a".into()), keys(&["c"]));
    }

    #[test]
    fn none_mode_never_selects() {
        let rows = keys(&["a", "b"]);
        assert_eq!(
            clicked(SelectionMode::None, &rows, &[], click(1, None)),
            None
        );
    }

    #[test]
    fn single_mode_replaces_whatever_the_modifiers() {
        let rows = keys(&["a", "b", "c"]);
        let selected = keys(&["a"]);
        let shift = Click {
            shift: true,
            secondary: true,
            ..click(2, Some(0))
        };
        assert_eq!(
            clicked(SelectionMode::Single, &rows, &selected, shift),
            Some(keys(&["c"]))
        );
    }

    #[test]
    fn plain_click_replaces_in_multiple_mode() {
        let rows = keys(&["a", "b", "c"]);
        let selected = keys(&["a", "b"]);
        assert_eq!(
            clicked(SelectionMode::Multiple, &rows, &selected, click(2, Some(0))),
            Some(keys(&["c"]))
        );
    }

    #[test]
    fn shift_click_selects_the_run_from_the_anchor_either_way() {
        let rows = keys(&["a", "b", "c", "d"]);
        let down = Click {
            shift: true,
            ..click(3, Some(1))
        };
        let up = Click {
            shift: true,
            ..click(0, Some(2))
        };
        assert_eq!(
            clicked(SelectionMode::Multiple, &rows, &[], down),
            Some(keys(&["b", "c", "d"]))
        );
        assert_eq!(
            clicked(SelectionMode::Multiple, &rows, &[], up),
            Some(keys(&["a", "b", "c"]))
        );
    }

    #[test]
    fn shift_click_without_an_anchor_acts_like_a_plain_click() {
        let rows = keys(&["a", "b", "c"]);
        let shift = Click {
            shift: true,
            ..click(1, None)
        };
        assert_eq!(
            clicked(SelectionMode::Multiple, &rows, &keys(&["c"]), shift),
            Some(keys(&["b"]))
        );
    }

    #[test]
    fn secondary_click_toggles() {
        let rows = keys(&["a", "b", "c"]);
        let toggle = Click {
            secondary: true,
            ..click(1, Some(0))
        };
        assert_eq!(
            clicked(SelectionMode::Multiple, &rows, &keys(&["a"]), toggle),
            Some(keys(&["a", "b"]))
        );
        assert_eq!(
            clicked(SelectionMode::Multiple, &rows, &keys(&["a", "b"]), toggle),
            Some(keys(&["a"]))
        );
    }
}
