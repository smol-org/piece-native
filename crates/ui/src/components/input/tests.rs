use std::{cell::RefCell, ops::Range, rc::Rc, time::Instant};

use gpui::{
    ClipboardItem, Context, Entity, EntityInputHandler, Render, TestAppContext, VisualContext,
    VisualTestContext, Window, div, prelude::*, px,
};

use super::*;

struct Field<'a> {
    state: Entity<InputState>,
    cx: &'a mut VisualTestContext,
}

impl Field<'_> {
    fn edit<R>(
        &mut self,
        f: impl FnOnce(&mut InputState, &mut Window, &mut Context<InputState>) -> R,
    ) -> R {
        self.state.update_in(self.cx, f)
    }

    fn text(&mut self) -> String {
        self.state.read_with(self.cx, |s, _| s.content.to_string())
    }

    fn selection(&mut self) -> Range<usize> {
        self.state
            .read_with(self.cx, |s, _| s.selected_range.clone())
    }

    fn select(&mut self, range: Range<usize>) {
        self.edit(|s, _, _| {
            s.selected_range = range;
            s.selection_reversed = false;
        });
    }

    fn type_text(&mut self, text: &str) {
        self.edit(|s, window, cx| s.replace_text_in_range(None, text, window, cx));
    }

    // Typing right after other typing undoes with it, so tests that want separate steps wait.
    fn pause(&mut self) {
        self.edit(|s, _, _| s.last_typed = Some(Instant::now() - TYPING_GROUP * 2));
    }
}

fn field<'a>(
    cx: &'a mut TestAppContext,
    build: impl FnOnce(InputState) -> InputState + 'static,
) -> Field<'a> {
    let cx = cx.add_empty_window();
    let state = cx.new_window_entity(|window, cx| build(InputState::new(window, cx)));
    Field { state, cx }
}

fn text_field<'a>(cx: &'a mut TestAppContext, text: &str) -> Field<'a> {
    let text = text.to_string();
    field(cx, move |s| s.default_value(text))
}

#[gpui::test]
fn typing_inserts_at_the_cursor_and_replaces_the_selection(cx: &mut TestAppContext) {
    let mut f = text_field(cx, "hello");
    f.select(0..0);
    f.type_text("o");
    assert_eq!(f.text(), "ohello");
    assert_eq!(f.selection(), 1..1);
    f.select(1..6);
    f.type_text("k");
    assert_eq!(f.text(), "ok");
    assert_eq!(f.selection(), 2..2);
}

#[gpui::test]
fn single_line_turns_newlines_into_spaces(cx: &mut TestAppContext) {
    let mut f = text_field(cx, "");
    f.type_text("a\nb");
    assert_eq!(f.text(), "a b");

    let mut f = field(cx, |s| s.multiline(3, 8));
    f.type_text("a\nb");
    assert_eq!(f.text(), "a\nb");
}

#[gpui::test]
fn enter_submits_a_single_line_and_breaks_a_multiline(cx: &mut TestAppContext) {
    let mut f = text_field(cx, "hi");
    let events = Rc::new(RefCell::new(Vec::new()));
    let seen = events.clone();
    let state = f.state.clone();
    f.cx.update(|_, cx| {
        cx.subscribe(&state, move |_, event: &InputEvent, _| {
            seen.borrow_mut().push(event.clone());
        })
        .detach();
    });
    f.edit(|s, window, cx| s.enter(&Enter, window, cx));
    assert_eq!(f.text(), "hi");
    assert_eq!(*events.borrow(), [InputEvent::Submit]);

    let mut f = field(cx, |s| s.multiline(3, 8).default_value("hi"));
    f.edit(|s, window, cx| s.enter(&Enter, window, cx));
    assert_eq!(f.text(), "hi\n");
}

#[gpui::test]
fn backspace_and_delete_remove_whole_graphemes(cx: &mut TestAppContext) {
    // "e" plus a combining accent, and a family emoji joined by zero-width joiners.
    let family = "\u{1F468}\u{200D}\u{1F469}\u{200D}\u{1F467}";
    let text = format!("ae\u{301}{family}b");
    let mut f = text_field(cx, &text);

    f.select(text.len() - 1..text.len() - 1);
    f.edit(|s, window, cx| s.backspace(&Backspace, window, cx));
    assert_eq!(f.text(), "ae\u{301}b");

    f.select(1..1);
    f.edit(|s, window, cx| s.delete(&Delete, window, cx));
    assert_eq!(f.text(), "ab");
}

#[gpui::test]
fn backspace_at_the_start_and_delete_at_the_end_do_nothing(cx: &mut TestAppContext) {
    let mut f = text_field(cx, "ab");
    f.edit(|s, window, cx| s.delete(&Delete, window, cx));
    f.select(0..0);
    f.edit(|s, window, cx| s.backspace(&Backspace, window, cx));
    assert_eq!(f.text(), "ab");
    let undo_len = f.state.read_with(f.cx, |s, _| s.undo_stack.len());
    assert_eq!(undo_len, 0);
}

#[gpui::test]
fn arrows_move_by_grapheme_and_collapse_a_selection(cx: &mut TestAppContext) {
    let mut f = text_field(cx, "e\u{301}x");
    f.select(0..0);
    f.edit(|s, window, cx| s.right(&Right, window, cx));
    assert_eq!(f.selection(), 3..3);
    f.edit(|s, window, cx| s.left(&Left, window, cx));
    assert_eq!(f.selection(), 0..0);

    f.select(1..3);
    f.edit(|s, window, cx| s.left(&Left, window, cx));
    assert_eq!(f.selection(), 1..1);
    f.select(0..3);
    f.edit(|s, window, cx| s.right(&Right, window, cx));
    assert_eq!(f.selection(), 3..3);
}

#[gpui::test]
fn word_moves_skip_spaces_and_punctuation(cx: &mut TestAppContext) {
    let mut f = text_field(cx, "one, two  three");
    f.edit(|s, window, cx| s.word_left(&WordLeft, window, cx));
    assert_eq!(f.selection(), 10..10);
    f.edit(|s, window, cx| s.word_left(&WordLeft, window, cx));
    assert_eq!(f.selection(), 5..5);
    f.edit(|s, window, cx| s.word_left(&WordLeft, window, cx));
    assert_eq!(f.selection(), 3..3);
    f.select(0..0);
    f.edit(|s, window, cx| s.word_right(&WordRight, window, cx));
    assert_eq!(f.selection(), 3..3);
    f.edit(|s, window, cx| s.word_right(&WordRight, window, cx));
    assert_eq!(f.selection(), 4..4);
}

#[gpui::test]
fn delete_word_left_removes_the_word_before_the_cursor(cx: &mut TestAppContext) {
    let mut f = text_field(cx, "hello big world");
    f.edit(|s, window, cx| s.delete_word_left(&DeleteWordLeft, window, cx));
    assert_eq!(f.text(), "hello big ");
    f.edit(|s, window, cx| s.delete_word_left(&DeleteWordLeft, window, cx));
    assert_eq!(f.text(), "hello ");
}

#[gpui::test]
fn shift_selection_flips_direction_past_its_start(cx: &mut TestAppContext) {
    let mut f = text_field(cx, "abcd");
    f.select(2..2);
    f.edit(|s, window, cx| s.select_right(&SelectRight, window, cx));
    assert_eq!(f.selection(), 2..3);
    f.edit(|s, window, cx| s.select_left(&SelectLeft, window, cx));
    f.edit(|s, window, cx| s.select_left(&SelectLeft, window, cx));
    assert_eq!(f.selection(), 1..2);
    assert!(f.state.read_with(f.cx, |s, _| s.selection_reversed));
    f.edit(|s, window, cx| s.select_left(&SelectLeft, window, cx));
    assert_eq!(f.selection(), 0..2);
}

#[gpui::test]
fn select_all_then_typing_replaces_everything(cx: &mut TestAppContext) {
    let mut f = text_field(cx, "old text");
    f.edit(|s, window, cx| s.select_all(&SelectAll, window, cx));
    assert_eq!(f.selection(), 0..8);
    f.type_text("new");
    assert_eq!(f.text(), "new");
}

#[gpui::test]
fn home_and_end_use_the_line_in_a_multiline_field(cx: &mut TestAppContext) {
    let mut f = text_field(cx, "ab\ncd");
    f.select(4..4);
    f.edit(|s, window, cx| s.home(&Home, window, cx));
    assert_eq!(f.selection(), 0..0);

    let mut f = field(cx, |s| s.multiline(3, 8).default_value("ab\ncd\nef"));
    f.select(4..4);
    f.edit(|s, window, cx| s.home(&Home, window, cx));
    assert_eq!(f.selection(), 3..3);
    f.edit(|s, window, cx| s.end(&End, window, cx));
    assert_eq!(f.selection(), 5..5);
    f.edit(|s, window, cx| s.select_home(&SelectHome, window, cx));
    assert_eq!(f.selection(), 3..5);
}

#[gpui::test]
fn quick_typing_undoes_together(cx: &mut TestAppContext) {
    let mut f = text_field(cx, "");
    f.type_text("a");
    f.type_text("b");
    f.type_text("c");
    f.pause();
    f.type_text("d");
    f.edit(|s, window, cx| s.undo(&Undo, window, cx));
    assert_eq!(f.text(), "abc");
    f.edit(|s, window, cx| s.undo(&Undo, window, cx));
    assert_eq!(f.text(), "");
    f.edit(|s, window, cx| s.redo(&Redo, window, cx));
    assert_eq!(f.text(), "abc");
    assert_eq!(f.selection(), 3..3);
}

#[gpui::test]
fn deletes_and_pastes_are_their_own_undo_steps(cx: &mut TestAppContext) {
    let mut f = text_field(cx, "");
    f.type_text("ab");
    f.type_text("c");
    f.edit(|s, window, cx| s.backspace(&Backspace, window, cx));
    assert_eq!(f.text(), "ab");
    f.edit(|s, window, cx| s.undo(&Undo, window, cx));
    assert_eq!(f.text(), "abc");
}

#[gpui::test]
fn a_new_edit_clears_redo(cx: &mut TestAppContext) {
    let mut f = text_field(cx, "");
    f.type_text("a");
    f.edit(|s, window, cx| s.undo(&Undo, window, cx));
    f.type_text("b");
    f.edit(|s, window, cx| s.redo(&Redo, window, cx));
    assert_eq!(f.text(), "b");
}

#[gpui::test]
fn set_value_from_code_clears_history(cx: &mut TestAppContext) {
    let mut f = text_field(cx, "");
    f.type_text("typed");
    f.edit(|s, _, cx| s.set_value("loaded", cx));
    f.edit(|s, window, cx| s.undo(&Undo, window, cx));
    assert_eq!(f.text(), "loaded");
    assert_eq!(f.selection(), 6..6);
}

#[gpui::test]
fn history_keeps_only_the_newest_steps(cx: &mut TestAppContext) {
    let mut f = text_field(cx, "");
    for _ in 0..HISTORY_LIMIT + 10 {
        f.type_text("ab");
    }
    let undo_len = f.state.read_with(f.cx, |s, _| s.undo_stack.len());
    assert_eq!(undo_len, HISTORY_LIMIT);
}

#[gpui::test]
fn max_length_cuts_typing_and_pasting(cx: &mut TestAppContext) {
    let mut f = field(cx, |s| s.max_length(5).default_value("abc"));
    f.type_text("defgh");
    assert_eq!(f.text(), "abcde");
    f.type_text("x");
    assert_eq!(f.text(), "abcde");

    // Replacing a selection frees its room, counted in characters, not bytes.
    f.select(0..3);
    f.type_text("\u{e9}\u{e9}\u{e9}\u{e9}");
    assert_eq!(f.text(), "\u{e9}\u{e9}\u{e9}de");
}

#[gpui::test]
fn copy_cut_and_paste_use_the_clipboard(cx: &mut TestAppContext) {
    let mut f = text_field(cx, "one two");
    f.select(0..3);
    f.edit(|s, window, cx| s.cut(&Cut, window, cx));
    assert_eq!(f.text(), " two");
    let copied = f.cx.read_from_clipboard().and_then(|item| item.text());
    assert_eq!(copied.as_deref(), Some("one"));

    f.select(4..4);
    f.edit(|s, window, cx| s.paste(&Paste, window, cx));
    assert_eq!(f.text(), " twoone");

    f.cx.write_to_clipboard(ClipboardItem::new_string("a\nb".into()));
    f.edit(|s, window, cx| s.paste(&Paste, window, cx));
    assert_eq!(f.text(), " twoonea b");
}

#[gpui::test]
fn masked_fields_never_copy_and_move_by_whole_field(cx: &mut TestAppContext) {
    let mut f = field(cx, |s| s.masked(true).default_value("hunter two"));
    f.cx.write_to_clipboard(ClipboardItem::new_string("before".into()));
    f.select(0..6);
    f.edit(|s, window, cx| s.copy(&Copy, window, cx));
    f.edit(|s, window, cx| s.cut(&Cut, window, cx));
    assert_eq!(f.text(), "hunter two");
    let clipboard = f.cx.read_from_clipboard().and_then(|item| item.text());
    assert_eq!(clipboard.as_deref(), Some("before"));

    f.edit(|s, window, cx| s.word_left(&WordLeft, window, cx));
    assert_eq!(f.selection(), 0..0);
    f.edit(|s, window, cx| s.word_right(&WordRight, window, cx));
    assert_eq!(f.selection(), 10..10);
}

#[gpui::test]
fn masked_display_maps_offsets_through_bullets(cx: &mut TestAppContext) {
    let f = field(cx, |s| s.masked(true).default_value("a\u{e9}b"));
    f.state.read_with(f.cx, |s, _| {
        assert_eq!(s.display_text().as_ref(), "\u{2022}\u{2022}\u{2022}");
        // "é" is two bytes, a bullet three.
        assert_eq!(s.display_offset(3), 6);
        assert_eq!(s.content_offset(6), 3);
        assert_eq!(s.content_offset(9), 4);
    });
}

#[gpui::test]
fn platform_ranges_are_utf16(cx: &mut TestAppContext) {
    // The emoji is four UTF-8 bytes and two UTF-16 units.
    let mut f = text_field(cx, "a\u{1F600}b");
    f.select(5..6);
    let selected = f.edit(|s, window, cx| s.selected_text_range(false, window, cx));
    assert_eq!(selected.map(|s| s.range), Some(3..4));
    let len = f.edit(|s, window, cx| s.text_length_utf16(window, cx));
    assert_eq!(len, Some(4));
    let text = f.edit(|s, window, cx| {
        let mut actual = None;
        s.text_for_range(1..3, &mut actual, window, cx)
    });
    assert_eq!(text.as_deref(), Some("\u{1F600}"));
    f.edit(|s, window, cx| s.replace_text_in_range(Some(1..3), "x", window, cx));
    assert_eq!(f.text(), "axb");
}

#[gpui::test]
fn ime_composition_replaces_its_marked_text_and_undoes_once(cx: &mut TestAppContext) {
    let mut f = text_field(cx, "a");
    f.edit(|s, window, cx| s.replace_and_mark_text_in_range(None, "k", None, window, cx));
    f.edit(|s, window, cx| s.replace_and_mark_text_in_range(None, "\u{304B}", None, window, cx));
    let marked = f.edit(|s, window, cx| s.marked_text_range(window, cx));
    assert_eq!(f.text(), "a\u{304B}");
    assert_eq!(marked, Some(1..2));

    f.edit(|s, window, cx| s.replace_text_in_range(None, "\u{6F22}", window, cx));
    assert_eq!(f.text(), "a\u{6F22}");
    let marked = f.edit(|s, window, cx| s.marked_text_range(window, cx));
    assert_eq!(marked, None);

    f.edit(|s, window, cx| s.undo(&Undo, window, cx));
    assert_eq!(f.text(), "a");
}

#[gpui::test]
fn ime_selection_inside_the_composition_is_clamped(cx: &mut TestAppContext) {
    let mut f = text_field(cx, "");
    f.edit(|s, window, cx| s.replace_and_mark_text_in_range(None, "abc", Some(1..9), window, cx));
    assert_eq!(f.selection(), 1..3);
}

struct Form(Entity<InputState>);

impl Render for Form {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().w(px(200.)).child(Input::new(&self.0))
    }
}

fn form(
    cx: &mut TestAppContext,
    build: impl FnOnce(InputState) -> InputState + 'static,
) -> Field<'_> {
    cx.update(crate::init);
    let (form, cx) =
        cx.add_window_view(|window, cx| Form(cx.new(|cx| build(InputState::new(window, cx)))));
    let state = form.read_with(cx, |form, _| form.0.clone());
    Field { state, cx }
}

#[gpui::test]
fn a_multiline_field_grows_in_the_same_frame(cx: &mut TestAppContext) {
    let mut f = form(cx, |s| s.multiline(1, 4));
    let mut rows = |text: &str| {
        f.type_text(text);
        f.cx.run_until_parked();
        f.state.read_with(f.cx, |s, _| {
            let layout = s.layout.as_ref().unwrap();
            let height = s.bounds.unwrap().size.height;
            (height / layout.line_height, s.scroll.y / layout.line_height)
        })
    };
    assert_eq!(rows("one"), (1., 0.));
    assert_eq!(rows("\n"), (2., 0.));
    assert_eq!(rows("words that are too long for one row here"), (3., 0.));
    // Past the most rows it scrolls.
    assert_eq!(rows("\n\n"), (4., 1.));
}

#[gpui::test]
fn the_caret_blinks_with_focus_and_stays_while_typing(cx: &mut TestAppContext) {
    let mut f = form(cx, |s| s);
    f.cx.update(|window, _| window.activate_window());
    f.edit(|s, window, cx| s.focus(window, cx));
    f.cx.run_until_parked();
    let shown = |f: &mut Field| f.state.read_with(f.cx, |s, _| s.caret_shown);
    let wait = |f: &mut Field, time| {
        f.cx.executor().advance_clock(time);
        f.cx.run_until_parked();
    };
    assert!(shown(&mut f));
    wait(&mut f, BLINK);
    assert!(!shown(&mut f));
    f.type_text("a");
    f.cx.run_until_parked();
    assert!(shown(&mut f));
    wait(&mut f, BLINK / 2);
    assert!(shown(&mut f));

    wait(&mut f, BLINK);
    assert!(!shown(&mut f));
    f.cx.update(|window, cx| window.blur(cx));
    f.cx.run_until_parked();
    wait(&mut f, BLINK * 3);
    assert!(shown(&mut f));
}

#[gpui::test]
fn on_paste_can_take_what_is_pasted(cx: &mut TestAppContext) {
    let mut f = field(cx, |s| {
        s.on_paste(|item, _, _| item.text().is_some_and(|t| t.starts_with("file:")))
    });
    f.cx.write_to_clipboard(ClipboardItem::new_string("file:///a".into()));
    f.edit(|s, window, cx| s.paste(&Paste, window, cx));
    assert_eq!(f.text(), "");
    f.cx.write_to_clipboard(ClipboardItem::new_string("text".into()));
    f.edit(|s, window, cx| s.paste(&Paste, window, cx));
    assert_eq!(f.text(), "text");
}
