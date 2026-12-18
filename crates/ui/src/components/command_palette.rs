use std::rc::Rc;

use std::ops::Range;

use gpui::{
    AnyElement, App, Context, ElementId, Entity, FocusHandle, Focusable, FontWeight,
    HighlightStyle, IntoElement, MouseButton, RenderOnce, ScrollHandle, SharedString, Styled,
    StyledText, Subscription, Window, anchored, deferred, div, point, prelude::*, px,
};

use crate::{
    components::{
        Dismiss, Kbd, MODAL_CONTEXT, floating_surface,
        input::{self, Input, InputEvent, InputState, InputVariant},
    },
    icon::{Icon, IconName},
    motion::{self, child_id, duration, ease},
    theme::{ActiveTheme, Size, TEXT_BASE, TEXT_XS, radius},
    util::{h_flex, v_flex},
};

type RunHandler = Rc<dyn Fn(&mut Window, &mut App)>;

#[derive(Clone)]
pub struct Command {
    label: SharedString,
    group: Option<SharedString>,
    icon: Option<Icon>,
    shortcut: Option<SharedString>,
    keywords: Option<SharedString>,
    run: RunHandler,
}

impl Command {
    pub fn new(
        label: impl Into<SharedString>,
        run: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            label: label.into(),
            group: None,
            icon: None,
            shortcut: None,
            keywords: None,
            run: Rc::new(run),
        }
    }

    /// Commands with the same group show together under it, in the order they're added.
    pub fn group(mut self, group: impl Into<SharedString>) -> Self {
        self.group = Some(group.into());
        self
    }

    pub fn icon(mut self, icon: impl Into<Icon>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// Shown as keycaps, in gpui's spelling like `secondary-s`. Only a hint, it doesn't bind
    /// the key.
    pub fn shortcut(mut self, shortcut: impl Into<SharedString>) -> Self {
        self.shortcut = Some(shortcut.into());
        self
    }

    /// Extra words the search matches, like "preferences" for Settings.
    pub fn keywords(mut self, keywords: impl Into<SharedString>) -> Self {
        self.keywords = Some(keywords.into());
        self
    }

    /// How well the query matches, and which parts of the label to highlight. A match on the
    /// keywords alone ranks under every label match and highlights nothing.
    fn score(&self, query: &str) -> Option<(f32, Vec<Range<usize>>)> {
        if let Some(found) = subsequence(&self.label, query) {
            return Some(found);
        }
        let (score, _) = subsequence(self.keywords.as_ref()?, query)?;
        Some((score - 1000., Vec::new()))
    }
}

/// The query's letters in order, not necessarily together: "nwf" finds "New file". Letters
/// that run on or start a word score higher. Returns the byte ranges that matched.
fn subsequence(text: &str, query: &str) -> Option<(f32, Vec<Range<usize>>)> {
    let mut chars = text.char_indices();
    let mut previous: Option<char> = None;
    let mut ranges: Vec<Range<usize>> = Vec::new();
    let mut score = 0.;
    for wanted in query
        .chars()
        .filter(|c| !c.is_whitespace())
        .flat_map(char::to_lowercase)
    {
        loop {
            let (ix, c) = chars.next()?;
            let before = previous.replace(c);
            if !c.to_lowercase().eq(std::iter::once(wanted)) {
                continue;
            }
            let end = ix + c.len_utf8();
            match ranges.last_mut() {
                Some(last) if last.end == ix => {
                    score += 3.;
                    last.end = end;
                }
                _ => {
                    score += if before.is_none_or(|b| !b.is_alphanumeric()) {
                        2.
                    } else {
                        1.
                    };
                    ranges.push(ix..end);
                }
            }
            break;
        }
    }
    // Shorter labels win a tie, so "Tabs" comes before "Table settings" for "tab".
    Some((score - text.len() as f32 * 0.01, ranges))
}

/// A searchable list of commands over the window, opened with a shortcut the app binds.
/// Controlled like `Modal`: render it with `open`, close it in `on_close`. Running a command
/// closes it first.
#[derive(IntoElement)]
pub struct CommandPalette {
    id: ElementId,
    open: bool,
    placeholder: SharedString,
    empty_text: SharedString,
    commands: Vec<Command>,
    recent: Vec<SharedString>,
    on_close: Option<RunHandler>,
}

impl CommandPalette {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            open: false,
            placeholder: "Type a command".into(),
            empty_text: "No matching commands".into(),
            commands: Vec::new(),
            recent: Vec::new(),
            on_close: None,
        }
    }

    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    pub fn empty_text(mut self, text: impl Into<SharedString>) -> Self {
        self.empty_text = text.into();
        self
    }

    pub fn command(mut self, command: Command) -> Self {
        self.commands.push(command);
        self
    }

    pub fn commands(mut self, commands: impl IntoIterator<Item = Command>) -> Self {
        self.commands.extend(commands);
        self
    }

    /// Labels of commands to show first, under Recent, while the search is empty. Most recent
    /// first; labels that match no command are skipped.
    pub fn recent(mut self, labels: impl IntoIterator<Item = impl Into<SharedString>>) -> Self {
        self.recent = labels.into_iter().map(Into::into).collect();
        self
    }

    pub fn on_close(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_close = Some(Rc::new(handler));
        self
    }
}

/// A command as listed right now: the heading it sits under, if it starts a new one, and the
/// parts of its label the search matched.
struct Entry {
    command: Command,
    section: Option<SharedString>,
    highlights: Vec<Range<usize>>,
    // Rows under Recent or in search results come from mixed groups, so they name theirs.
    show_group: bool,
}

/// With an empty search: recent commands, then the rest in their groups. Otherwise every
/// match, best first, with no headings.
fn entries(commands: Vec<Command>, recent: &[SharedString], query: &str) -> Vec<Entry> {
    if query.is_empty() {
        let recent: Vec<Command> = recent
            .iter()
            .filter_map(|label| commands.iter().find(|c| &c.label == label).cloned())
            .collect();
        let rest: Vec<Command> = commands
            .into_iter()
            .filter(|c| !recent.iter().any(|r| r.label == c.label))
            .collect();
        let recent = recent.into_iter().map(|command| Entry {
            command,
            section: Some("Recent".into()),
            highlights: Vec::new(),
            show_group: true,
        });
        return recent
            .chain(rest.into_iter().map(|command| Entry {
                section: command.group.clone(),
                command,
                highlights: Vec::new(),
                show_group: false,
            }))
            .collect();
    }
    let mut scored: Vec<(f32, Entry)> = commands
        .into_iter()
        .filter_map(|command| {
            let (score, highlights) = command.score(query)?;
            Some((
                score,
                Entry {
                    command,
                    section: None,
                    highlights,
                    show_group: true,
                },
            ))
        })
        .collect();
    scored.sort_by(|a, b| b.0.total_cmp(&a.0));
    scored.into_iter().map(|(_, entry)| entry).collect()
}

struct PaletteState {
    input: Entity<InputState>,
    highlighted: usize,
    was_open: bool,
    previous_focus: Option<FocusHandle>,
    // Refreshed every render so the subscription below sees the latest list and handler.
    filtered: Vec<Command>,
    on_close: Option<RunHandler>,
    _subscription: Subscription,
}

impl PaletteState {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let input = cx.new(|cx| InputState::new(window, cx));
        let subscription =
            cx.subscribe_in(&input, window, |this, _, event, window, cx| match event {
                InputEvent::Change(_) => {
                    this.highlighted = 0;
                    cx.notify();
                }
                InputEvent::Submit => this.run(this.highlighted, window, cx),
                InputEvent::Focus | InputEvent::Blur => {}
            });
        Self {
            input,
            highlighted: 0,
            was_open: false,
            previous_focus: None,
            filtered: Vec::new(),
            on_close: None,
            _subscription: subscription,
        }
    }

    fn run(&mut self, ix: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(command) = self.filtered.get(ix).cloned() else {
            return;
        };
        if let Some(on_close) = self.on_close.clone() {
            on_close(window, cx);
        }
        (command.run)(window, cx);
    }
}

impl RenderOnce for CommandPalette {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = window.use_keyed_state(child_id(&self.id, "state"), cx, PaletteState::new);
        let input = state.read(cx).input.clone();

        // Start from an empty search with the field focused, and give focus back on close.
        let (opened, closed, previous) = state.update(cx, |state, _| {
            let opened = self.open && !state.was_open;
            let closed = !self.open && state.was_open;
            state.was_open = self.open;
            (opened, closed, state.previous_focus.clone())
        });
        if opened {
            let current = window.focused(cx);
            state.update(cx, |state, _| {
                state.previous_focus = current;
                state.highlighted = 0;
            });
            input.update(cx, |input, cx| {
                input.set_value("", cx);
                input.set_placeholder(self.placeholder.clone(), cx);
            });
            let handle = input.read(cx).focus_handle(cx);
            window.focus(&handle, cx);
        } else if closed && let Some(previous) = previous {
            window.focus(&previous, cx);
        }

        let t = motion::tween_in_out(
            child_id(&self.id, "presence"),
            self.open,
            window,
            cx,
            (duration::POPOVER_FADE, ease::out_quint),
            (duration::POPOVER_CLOSE, ease::in_quint),
        );
        if !self.open && t <= 0.001 {
            return div().into_any_element();
        }

        let query = input.read(cx).value().trim().to_string();
        let entries = entries(self.commands, &self.recent, &query);
        let highlighted = state.update(cx, |state, _| {
            state.filtered = entries.iter().map(|entry| entry.command.clone()).collect();
            state.on_close = self.on_close.clone();
            if state.highlighted >= entries.len() {
                state.highlighted = 0;
            }
            state.highlighted
        });
        let scroll: ScrollHandle = window
            .use_keyed_state(child_id(&self.id, "scroll"), cx, |_, _| ScrollHandle::new())
            .read(cx)
            .clone();

        let theme = cx.theme();
        let viewport = window.viewport_size();
        let (scrim, muted, foreground) = (theme.scrim(), theme.muted(), theme.colors.foreground);
        let (raised, tile, primary, border) = (
            theme.colors.content3,
            theme.colors.content2,
            theme.colors.primary,
            theme.colors.border,
        );
        let match_style = HighlightStyle {
            color: Some(primary),
            font_weight: Some(FontWeight::SEMIBOLD),
            ..Default::default()
        };
        // Icon-less rows keep the tile's space so every label starts at the same x.
        let has_icons = entries.iter().any(|entry| entry.command.icon.is_some());

        let mut rows: Vec<AnyElement> = Vec::with_capacity(entries.len() + 4);
        let mut positions = Vec::with_capacity(entries.len());
        let mut section: Option<&SharedString> = None;
        for (ix, entry) in entries.iter().enumerate() {
            if entry.section.is_some() && entry.section.as_ref() != section {
                section = entry.section.as_ref();
                rows.push(
                    div()
                        .px(px(10.))
                        .pt(px(if rows.is_empty() { 4. } else { 10. }))
                        .pb(px(4.))
                        .text_size(TEXT_XS)
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(muted)
                        .children(section.cloned())
                        .into_any_element(),
                );
            }
            positions.push(rows.len());
            let command = &entry.command;
            let selected = ix == highlighted;
            let (hover_state, run_state) = (state.clone(), state.clone());
            let label = StyledText::new(command.label.clone()).with_highlights(
                entry
                    .highlights
                    .iter()
                    .map(|range| (range.clone(), match_style)),
            );
            rows.push(
                h_flex()
                    .id(("command", ix))
                    .relative()
                    .flex_none()
                    .h(px(34.))
                    .px(px(10.))
                    .gap(px(10.))
                    .rounded(radius::MD)
                    .cursor_pointer()
                    .when(selected, |this| {
                        this.bg(raised).child(
                            div()
                                .absolute()
                                .left_0()
                                .top(px(8.))
                                .bottom(px(8.))
                                .w(px(2.))
                                .rounded(px(1.))
                                .bg(primary),
                        )
                    })
                    .role(gpui::accesskit::Role::ListBoxOption)
                    .aria_label(command.label.clone())
                    .on_hover(move |hovered, _, cx| {
                        if *hovered {
                            hover_state.update(cx, |state, cx| {
                                state.highlighted = ix;
                                cx.notify();
                            });
                        }
                    })
                    .on_click(move |_, window, cx| {
                        run_state.update(cx, |state, cx| state.run(ix, window, cx))
                    })
                    .when(has_icons, |this| {
                        this.child(
                            div()
                                .size(px(24.))
                                .flex_none()
                                .flex()
                                .items_center()
                                .justify_center()
                                .when(command.icon.is_some(), |tile_box| {
                                    tile_box
                                        .rounded(radius::SM)
                                        .bg(tile)
                                        .border_1()
                                        .border_color(border)
                                })
                                .children(command.icon.clone().map(|icon| {
                                    icon.size_if_unset(px(14.)).color_if_unset(if selected {
                                        foreground
                                    } else {
                                        muted
                                    })
                                })),
                        )
                    })
                    .child(div().flex_1().min_w(px(0.)).truncate().child(label))
                    .when(entry.show_group, |this| {
                        this.children(command.group.clone().map(|group| {
                            div()
                                .flex_none()
                                .text_size(TEXT_XS)
                                .text_color(muted)
                                .child(group)
                        }))
                    })
                    .children(command.shortcut.as_deref().map(Kbd::new))
                    .into_any_element(),
            );
        }
        if entries.is_empty() {
            rows.push(
                div()
                    .py(px(28.))
                    .flex()
                    .justify_center()
                    .text_color(muted)
                    .child(self.empty_text.clone())
                    .into_any_element(),
            );
        }

        let count = entries.len();
        let step = |forward: bool| {
            let (state, scroll, positions) = (state.clone(), scroll.clone(), positions.clone());
            move |cx: &mut App| {
                if count == 0 {
                    return;
                }
                let next = state.update(cx, |state, cx| {
                    state.highlighted = if forward {
                        (state.highlighted + 1) % count
                    } else {
                        (state.highlighted + count - 1) % count
                    };
                    cx.notify();
                    state.highlighted
                });
                if let Some(position) = positions.get(next) {
                    scroll.scroll_to_item(*position);
                }
            }
        };
        let (down, up) = (step(true), step(false));
        let (escape_close, scrim_close) = (self.on_close.clone(), self.on_close.clone());
        let hint = |keys: &str, label: &'static str| {
            h_flex().gap(px(5.)).child(Kbd::new(keys)).child(label)
        };

        let panel = floating_surface(cx)
            .id(child_id(&self.id, "panel"))
            .key_context(MODAL_CONTEXT)
            .w(px(600.))
            .max_w(viewport.width - px(48.))
            .max_h(viewport.height * 0.7)
            .flex()
            .flex_col()
            .overflow_hidden()
            .rounded(radius::LG)
            .shadow_xl()
            .text_size(TEXT_BASE)
            .role(gpui::accesskit::Role::Dialog)
            .opacity(t)
            .layer_scale(0.97 + 0.03 * t)
            .on_mouse_down(MouseButton::Left, {
                let input = input.clone();
                move |_, window, cx| {
                    cx.stop_propagation();
                    // The field blurs on a click elsewhere in the panel; keep typing going to it.
                    let handle = input.read(cx).focus_handle(cx);
                    if !handle.is_focused(window) {
                        window.focus(&handle, cx);
                    }
                }
            })
            .on_action(move |_: &input::Down, _, cx| down(cx))
            .on_action(move |_: &input::Up, _, cx| up(cx))
            .on_action(move |_: &Dismiss, window, cx| {
                if let Some(on_close) = escape_close.as_ref() {
                    on_close(window, cx);
                }
            })
            .child(
                h_flex().flex_none().h(px(48.)).px(px(2.)).child(
                    div().flex_1().child(
                        Input::new(&input)
                            .variant(InputVariant::Plain)
                            .size(Size::Lg)
                            .start_icon(IconName::Search)
                            .end_slot(Kbd::new("escape")),
                    ),
                ),
            )
            .child(div().flex_none().h(px(1.)).bg(border))
            .child(
                v_flex()
                    .id(child_id(&self.id, "list"))
                    .track_scroll(&scroll)
                    .flex_1()
                    .min_h(px(0.))
                    .max_h(px(380.))
                    .overflow_y_scroll()
                    .p(px(6.))
                    .role(gpui::accesskit::Role::ListBox)
                    .children(rows),
            )
            .child(
                h_flex()
                    .flex_none()
                    .h(px(34.))
                    .gap(px(14.))
                    .px(px(12.))
                    .border_t_1()
                    .border_color(border)
                    .text_size(TEXT_XS)
                    .text_color(muted)
                    .child(if count == 1 {
                        "1 result".to_string()
                    } else {
                        format!("{count} results")
                    })
                    .child(div().flex_1())
                    .child(hint("up-down", "Move"))
                    .child(hint("enter", "Open"))
                    .child(hint("escape", "Close")),
            );

        deferred(
            anchored().position(point(px(0.), px(0.))).child(
                div()
                    .id(child_id(&self.id, "scrim"))
                    .w(viewport.width)
                    .h(viewport.height)
                    .flex()
                    .flex_col()
                    .items_center()
                    .pt(viewport.height * 0.15)
                    .bg(scrim.opacity(scrim.a * t))
                    .occlude()
                    .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                        if let Some(on_close) = scrim_close.as_ref() {
                            on_close(window, cx);
                        }
                    })
                    .child(panel),
            ),
        )
        .with_priority(2)
        .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn labels(entries: &[Entry]) -> Vec<&str> {
        entries.iter().map(|e| e.command.label.as_ref()).collect()
    }

    fn sections(entries: &[Entry]) -> Vec<Option<&str>> {
        entries.iter().map(|e| e.section.as_deref()).collect()
    }

    fn commands() -> Vec<Command> {
        vec![
            Command::new("New file", |_, _| {}).group("File"),
            Command::new("Open file", |_, _| {}).group("File"),
            Command::new("Settings", |_, _| {})
                .group("App")
                .keywords("preferences"),
            Command::new("Tabs", |_, _| {}).group("View"),
            Command::new("Table settings", |_, _| {}).group("View"),
        ]
    }

    #[test]
    fn subsequence_needs_letters_in_order() {
        assert!(subsequence("New file", "nwf").is_some());
        assert!(subsequence("New file", "fwn").is_none());
        assert!(subsequence("New file", "newfilex").is_none());
    }

    #[test]
    fn subsequence_ignores_case_and_spaces() {
        let (_, ranges) = subsequence("New File", "n f").unwrap();
        assert_eq!(ranges, vec![0..1, 4..5]);
    }

    #[test]
    fn subsequence_merges_adjacent_letters() {
        let (_, ranges) = subsequence("New file", "new").unwrap();
        assert_eq!(ranges, vec![0..3]);
    }

    #[test]
    fn subsequence_ranges_are_byte_offsets() {
        let (_, ranges) = subsequence("Café menu", "ém").unwrap();
        // "é" is two bytes, so "m" starts at 6, not 5.
        assert_eq!(ranges, vec![3..5, 6..7]);
    }

    #[test]
    fn subsequence_prefers_word_starts_and_runs() {
        let start = subsequence("Open file", "f").unwrap().0;
        let middle = subsequence("Offset", "f").unwrap().0;
        assert!(start > middle);
        let run = subsequence("abcxyz", "abc").unwrap().0;
        let spread = subsequence("axbxcx", "abc").unwrap().0;
        assert!(run > spread);
    }

    #[test]
    fn empty_query_lists_recent_then_groups() {
        let listed = entries(commands(), &["Settings".into(), "Missing".into()], "");
        assert_eq!(
            labels(&listed),
            [
                "Settings",
                "New file",
                "Open file",
                "Tabs",
                "Table settings"
            ]
        );
        assert_eq!(
            sections(&listed),
            [
                Some("Recent"),
                Some("File"),
                Some("File"),
                Some("View"),
                Some("View")
            ]
        );
        assert!(listed[0].show_group);
        assert!(!listed[1].show_group);
    }

    #[test]
    fn search_ranks_best_first_without_headings() {
        let listed = entries(commands(), &[], "tab");
        assert_eq!(labels(&listed), ["Tabs", "Table settings"]);
        assert_eq!(sections(&listed), [None, None]);
    }

    #[test]
    fn keyword_matches_rank_under_label_matches() {
        let listed = entries(commands(), &[], "pre");
        assert_eq!(labels(&listed), ["Settings"]);
        assert!(listed[0].highlights.is_empty());

        let mut commands = commands();
        commands.push(Command::new("Preview", |_, _| {}));
        let listed = entries(commands, &[], "pre");
        assert_eq!(labels(&listed), ["Preview", "Settings"]);
    }
}
