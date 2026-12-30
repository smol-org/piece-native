use std::{collections::HashSet, rc::Rc};

use gpui::{
    App, ElementId, Entity, IntoElement, RenderOnce, SharedString, Styled, Window, div, prelude::*,
    px,
};

use crate::{
    components::{ChangeHandler, focus_ring, shows_focus, use_focus},
    icon::{Icon, IconName},
    motion::child_id,
    theme::{ActiveTheme, TEXT_BASE, radius},
    util::h_flex,
};

#[derive(Clone)]
pub struct TreeItem {
    key: SharedString,
    label: SharedString,
    icon: Option<Icon>,
    children: Vec<TreeItem>,
}

impl TreeItem {
    pub fn new(key: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            icon: None,
            children: Vec::new(),
        }
    }

    pub fn icon(mut self, icon: impl Into<Icon>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    pub fn child(mut self, child: TreeItem) -> Self {
        self.children.push(child);
        self
    }

    pub fn children(mut self, children: impl IntoIterator<Item = TreeItem>) -> Self {
        self.children.extend(children);
        self
    }
}

/// One shown row: an item whose ancestors are all expanded. Holds only what the row draws, so
/// a big subtree isn't copied on every render.
struct Row {
    key: SharedString,
    label: SharedString,
    icon: Option<Icon>,
    has_children: bool,
    depth: usize,
    parent: Option<usize>,
}

fn visible_rows(items: &[TreeItem], expanded: &HashSet<SharedString>) -> Vec<Row> {
    fn walk(
        items: &[TreeItem],
        depth: usize,
        parent: Option<usize>,
        expanded: &HashSet<SharedString>,
        rows: &mut Vec<Row>,
    ) {
        for item in items {
            let ix = rows.len();
            rows.push(Row {
                key: item.key.clone(),
                label: item.label.clone(),
                icon: item.icon.clone(),
                has_children: !item.children.is_empty(),
                depth,
                parent,
            });
            if !item.children.is_empty() && expanded.contains(&item.key) {
                walk(&item.children, depth + 1, Some(ix), expanded, rows);
            }
        }
    }
    let mut rows = Vec::new();
    walk(items, 0, None, expanded, &mut rows);
    rows
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Step {
    Move(usize),
    Toggle(usize),
}

/// What an arrow key does with the cursor on row `at`: up and down move, right opens or steps
/// in, left closes or steps out to the parent. `None` for any other key.
fn arrow_step(
    key: &str,
    rows: &[Row],
    at: Option<usize>,
    expanded: &HashSet<SharedString>,
) -> Option<Step> {
    let last = rows.len().checked_sub(1)?;
    let row = at.and_then(|ix| rows.get(ix));
    let is_open = row.is_some_and(|row| expanded.contains(&row.key));
    let has_children = row.is_some_and(|row| row.has_children);
    match key {
        "down" => Some(Step::Move(at.map_or(0, |ix| (ix + 1).min(last)))),
        "up" => Some(Step::Move(at.map_or(0, |ix| ix.saturating_sub(1)))),
        "right" if has_children && !is_open => at.map(Step::Toggle),
        // Open with children means the first child is the next row.
        "right" if has_children => at.map(|ix| Step::Move(ix + 1)),
        "left" if has_children && is_open => at.map(Step::Toggle),
        "left" => row.and_then(|row| row.parent).map(Step::Move),
        _ => None,
    }
}

/// Nested items that fold open and closed, like a file tree. Keeps which items are expanded
/// itself; the selected item is the caller's. One tab stop: up and down move, right opens or
/// steps in, left closes or steps out, Enter picks.
#[derive(IntoElement)]
pub struct Tree {
    id: ElementId,
    items: Vec<TreeItem>,
    default_expanded: Vec<SharedString>,
    selected: Option<SharedString>,
    on_change: Option<ChangeHandler<SharedString>>,
}

impl Tree {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            items: Vec::new(),
            default_expanded: Vec::new(),
            selected: None,
            on_change: None,
        }
    }

    pub fn item(mut self, item: TreeItem) -> Self {
        self.items.push(item);
        self
    }

    pub fn items(mut self, items: impl IntoIterator<Item = TreeItem>) -> Self {
        self.items.extend(items);
        self
    }

    pub fn default_expanded(
        mut self,
        keys: impl IntoIterator<Item = impl Into<SharedString>>,
    ) -> Self {
        self.default_expanded = keys.into_iter().map(Into::into).collect();
        self
    }

    pub fn selected(mut self, key: Option<impl Into<SharedString>>) -> Self {
        self.selected = key.map(Into::into);
        self
    }

    pub fn on_change(
        mut self,
        handler: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

struct TreeState {
    expanded: HashSet<SharedString>,
    cursor: Option<SharedString>,
}

impl TreeState {
    fn toggle(&mut self, key: &SharedString) {
        if !self.expanded.remove(key) {
            self.expanded.insert(key.clone());
        }
    }
}

impl RenderOnce for Tree {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let defaults = self.default_expanded.clone();
        let state: Entity<TreeState> =
            window.use_keyed_state(child_id(&self.id, "state"), cx, move |_, _| TreeState {
                expanded: defaults.into_iter().collect(),
                cursor: None,
            });
        let focus = use_focus(&self.id, window, cx);
        let keyboard = shows_focus(&focus, window);
        let rows = Rc::new(visible_rows(&self.items, &state.read(cx).expanded));
        let cursor = state.read(cx).cursor.clone();

        let theme = cx.theme();
        let (foreground, muted, hover, active) = (
            theme.colors.foreground,
            theme.muted(),
            theme.hover(),
            theme.pressed(),
        );
        let ring = focus_ring(cx);

        let elements: Vec<_> = rows
            .iter()
            .enumerate()
            .map(|(ix, row)| {
                let key = row.key.clone();
                let is_parent = row.has_children;
                let is_open = is_parent && state.read(cx).expanded.contains(&key);
                let is_selected = self.selected.as_ref() == Some(&key);
                let is_cursor = keyboard && cursor.as_ref() == Some(&key);
                let (click_state, on_change) = (state.clone(), self.on_change.clone());
                h_flex()
                    .id(("tree-row", ix))
                    .h(px(26.))
                    .pl(px(4. + 16. * row.depth as f32))
                    .pr(px(8.))
                    .gap(px(4.))
                    .rounded(radius::SM)
                    .cursor_pointer()
                    .text_color(if is_selected {
                        foreground
                    } else {
                        foreground.opacity(0.85)
                    })
                    .when(is_selected, |this| {
                        this.bg(active).font_weight(gpui::FontWeight::MEDIUM)
                    })
                    .when(!is_selected, |this| this.hover(|style| style.bg(hover)))
                    .when(is_cursor, |this| this.shadow(vec![ring.clone()]))
                    .role(gpui::accesskit::Role::TreeItem)
                    .aria_label(row.label.clone())
                    .aria_selected(is_selected)
                    .when(is_parent, |this| this.aria_expanded(is_open))
                    .on_click(move |_, window, cx| {
                        click_state.update(cx, |state, cx| {
                            state.cursor = Some(key.clone());
                            if is_parent {
                                state.toggle(&key);
                            }
                            cx.notify();
                        });
                        if let Some(on_change) = on_change.as_ref() {
                            on_change(&key, window, cx);
                        }
                    })
                    .child(div().size(px(14.)).flex_none().when(is_parent, |this| {
                        this.child(
                            Icon::new(IconName::ChevronRight)
                                .size(px(14.))
                                .color(muted)
                                .rotation(if is_open { 0.25 } else { 0. }),
                        )
                    }))
                    .children(
                        row.icon
                            .clone()
                            .map(|icon| icon.size_if_unset(px(15.)).color_if_unset(muted)),
                    )
                    .child(div().flex_1().truncate().child(row.label.clone()))
            })
            .collect();

        let (key_state, key_rows, key_change) = (state, rows, self.on_change.clone());
        div()
            .id(self.id.clone())
            .flex()
            .flex_col()
            .gap(px(1.))
            .text_size(TEXT_BASE)
            .role(gpui::accesskit::Role::Tree)
            .track_focus(&focus)
            .on_key_down(move |event, window, cx| {
                if key_rows.is_empty() {
                    return;
                }
                let at = key_state
                    .read(cx)
                    .cursor
                    .as_ref()
                    .and_then(|key| key_rows.iter().position(|row| &row.key == key));
                let key = event.keystroke.key.as_str();
                if matches!(key, "enter" | "space") {
                    if let Some(row) = at.map(|ix| &key_rows[ix]) {
                        cx.stop_propagation();
                        let key = row.key.clone();
                        if row.has_children {
                            key_state.update(cx, |state, cx| {
                                state.toggle(&key);
                                cx.notify();
                            });
                        }
                        if let Some(on_change) = key_change.as_ref() {
                            on_change(&key, window, cx);
                        }
                    }
                    return;
                }
                let Some(step) = arrow_step(key, &key_rows, at, &key_state.read(cx).expanded)
                else {
                    return;
                };
                cx.stop_propagation();
                key_state.update(cx, |state, cx| {
                    match step {
                        Step::Toggle(ix) => state.toggle(&key_rows[ix].key),
                        Step::Move(ix) => state.cursor = Some(key_rows[ix].key.clone()),
                    }
                    cx.notify();
                });
            })
            .children(elements)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // src/
    //   lib.rs
    //   components/
    //     button.rs
    // README.md
    fn items() -> Vec<TreeItem> {
        vec![
            TreeItem::new("src", "src").children([
                TreeItem::new("lib", "lib.rs"),
                TreeItem::new("components", "components")
                    .child(TreeItem::new("button", "button.rs")),
            ]),
            TreeItem::new("readme", "README.md"),
        ]
    }

    fn expanded(keys: &[&str]) -> HashSet<SharedString> {
        keys.iter()
            .map(|k| SharedString::from(k.to_string()))
            .collect()
    }

    fn shown(rows: &[Row]) -> Vec<(&str, usize, Option<usize>)> {
        rows.iter()
            .map(|row| (row.key.as_ref(), row.depth, row.parent))
            .collect()
    }

    #[test]
    fn collapsed_tree_shows_top_level_only() {
        let rows = visible_rows(&items(), &expanded(&[]));
        assert_eq!(shown(&rows), [("src", 0, None), ("readme", 0, None)]);
    }

    #[test]
    fn expanded_items_show_children_with_depth_and_parent() {
        let rows = visible_rows(&items(), &expanded(&["src", "components"]));
        assert_eq!(
            shown(&rows),
            [
                ("src", 0, None),
                ("lib", 1, Some(0)),
                ("components", 1, Some(0)),
                ("button", 2, Some(2)),
                ("readme", 0, None),
            ]
        );
    }

    #[test]
    fn children_of_a_collapsed_parent_stay_hidden() {
        // "components" is expanded, but its parent isn't.
        let rows = visible_rows(&items(), &expanded(&["components"]));
        assert_eq!(rows.len(), 2);
    }

    #[test]
    fn up_and_down_move_and_stop_at_the_ends() {
        let open = expanded(&["src"]);
        let rows = visible_rows(&items(), &open);
        assert_eq!(arrow_step("down", &rows, None, &open), Some(Step::Move(0)));
        assert_eq!(
            arrow_step("down", &rows, Some(1), &open),
            Some(Step::Move(2))
        );
        assert_eq!(
            arrow_step("down", &rows, Some(3), &open),
            Some(Step::Move(3))
        );
        assert_eq!(arrow_step("up", &rows, Some(0), &open), Some(Step::Move(0)));
        assert_eq!(arrow_step("up", &rows, None, &open), Some(Step::Move(0)));
    }

    #[test]
    fn right_opens_then_steps_in() {
        let closed = expanded(&[]);
        let rows = visible_rows(&items(), &closed);
        assert_eq!(
            arrow_step("right", &rows, Some(0), &closed),
            Some(Step::Toggle(0))
        );

        let open = expanded(&["src"]);
        let rows = visible_rows(&items(), &open);
        assert_eq!(
            arrow_step("right", &rows, Some(0), &open),
            Some(Step::Move(1))
        );
        // A leaf has nothing to open.
        assert_eq!(arrow_step("right", &rows, Some(1), &open), None);
    }

    #[test]
    fn left_closes_then_steps_out() {
        let open = expanded(&["src", "components"]);
        let rows = visible_rows(&items(), &open);
        assert_eq!(
            arrow_step("left", &rows, Some(2), &open),
            Some(Step::Toggle(2))
        );
        assert_eq!(
            arrow_step("left", &rows, Some(3), &open),
            Some(Step::Move(2))
        );
        assert_eq!(
            arrow_step("left", &rows, Some(1), &open),
            Some(Step::Move(0))
        );
        assert_eq!(arrow_step("left", &rows, Some(4), &open), None);
    }

    #[test]
    fn empty_tree_and_other_keys_do_nothing() {
        let none = expanded(&[]);
        assert_eq!(arrow_step("down", &[], None, &none), None);
        let rows = visible_rows(&items(), &none);
        assert_eq!(arrow_step("a", &rows, Some(0), &none), None);
    }
}
