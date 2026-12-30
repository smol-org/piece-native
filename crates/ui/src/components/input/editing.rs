use std::{ops::Range, time::Instant};

use gpui::{
    ClipboardItem, Context, EntityInputHandler, MouseDownEvent, MouseMoveEvent, MouseUpEvent,
    Pixels, Point, SharedString, Window, point,
};
use unicode_segmentation::UnicodeSegmentation;

use super::state::{InputState, Snapshot};
use super::{
    BULLET, Backspace, Copy, Cut, Delete, DeleteWordLeft, Down, End, Enter, HISTORY_LIMIT, Home,
    InputEvent, Left, NewLine, Paste, Redo, Right, SelectAll, SelectDown, SelectEnd, SelectHome,
    SelectLeft, SelectRight, SelectUp, SelectWordLeft, SelectWordRight, TYPING_GROUP, Undo, Up,
    WordLeft, WordRight,
};

impl InputState {
    pub(super) fn display_text(&self) -> SharedString {
        if self.masked {
            self.content
                .chars()
                .map(|_| BULLET)
                .collect::<String>()
                .into()
        } else {
            self.content.clone()
        }
    }

    pub(super) fn display_offset(&self, offset: usize) -> usize {
        if self.masked {
            self.content[..offset].chars().count() * BULLET.len_utf8()
        } else {
            offset
        }
    }

    pub(super) fn content_offset(&self, offset: usize) -> usize {
        if self.masked {
            let chars = offset / BULLET.len_utf8();
            self.content
                .char_indices()
                .nth(chars)
                .map_or(self.content.len(), |(ix, _)| ix)
        } else {
            offset.min(self.content.len())
        }
    }

    pub(super) fn cursor_offset(&self) -> usize {
        if self.selection_reversed {
            self.selected_range.start
        } else {
            self.selected_range.end
        }
    }

    pub(super) fn move_to(&mut self, offset: usize, window: &Window, cx: &mut Context<Self>) {
        self.selected_range = offset..offset;
        self.selection_reversed = false;
        window.notify_text_selection_changed(&self.focus_handle);
        cx.notify();
    }

    pub(super) fn select_to(&mut self, offset: usize, window: &Window, cx: &mut Context<Self>) {
        if self.selection_reversed {
            self.selected_range.start = offset;
        } else {
            self.selected_range.end = offset;
        }
        if self.selected_range.end < self.selected_range.start {
            self.selection_reversed = !self.selection_reversed;
            self.selected_range = self.selected_range.end..self.selected_range.start;
        }
        window.notify_text_selection_changed(&self.focus_handle);
        cx.notify();
    }

    pub(super) fn previous_boundary(&self, offset: usize) -> usize {
        self.content
            .grapheme_indices(true)
            .rev()
            .find_map(|(ix, _)| (ix < offset).then_some(ix))
            .unwrap_or(0)
    }

    pub(super) fn next_boundary(&self, offset: usize) -> usize {
        self.content
            .grapheme_indices(true)
            .find_map(|(ix, _)| (ix > offset).then_some(ix))
            .unwrap_or(self.content.len())
    }

    pub(super) fn previous_word(&self, offset: usize) -> usize {
        if self.masked {
            return 0;
        }
        self.content
            .split_word_bound_indices()
            .rev()
            .find(|(ix, word)| *ix < offset && !word.trim().is_empty())
            .map_or(0, |(ix, _)| ix)
    }

    pub(super) fn next_word(&self, offset: usize) -> usize {
        if self.masked {
            return self.content.len();
        }
        self.content
            .split_word_bound_indices()
            .find(|(ix, word)| ix + word.len() > offset && !word.trim().is_empty())
            .map_or(self.content.len(), |(ix, word)| ix + word.len())
    }

    pub(super) fn vertical(&self, offset: usize, rows: f32) -> Option<usize> {
        let layout = self.layout.as_ref()?;
        let p = layout.position_for_display(self.display_offset(offset));
        let target = point(
            p.x,
            p.y + layout.line_height * rows + layout.line_height / 2.,
        );
        Some(self.content_offset(layout.display_index_for(target)))
    }

    pub(super) fn line_start(&self, offset: usize) -> usize {
        if !self.multiline {
            return 0;
        }
        self.content[..offset].rfind('\n').map_or(0, |ix| ix + 1)
    }

    pub(super) fn line_end(&self, offset: usize) -> usize {
        if !self.multiline {
            return self.content.len();
        }
        self.content[offset..]
            .find('\n')
            .map_or(self.content.len(), |ix| offset + ix)
    }

    pub(super) fn left(&mut self, _: &Left, window: &mut Window, cx: &mut Context<Self>) {
        if self.selected_range.is_empty() {
            self.move_to(self.previous_boundary(self.cursor_offset()), window, cx);
        } else {
            self.move_to(self.selected_range.start, window, cx);
        }
    }

    pub(super) fn right(&mut self, _: &Right, window: &mut Window, cx: &mut Context<Self>) {
        if self.selected_range.is_empty() {
            self.move_to(self.next_boundary(self.cursor_offset()), window, cx);
        } else {
            self.move_to(self.selected_range.end, window, cx);
        }
    }

    pub(super) fn up(&mut self, _: &Up, window: &mut Window, cx: &mut Context<Self>) {
        if !self.multiline {
            cx.propagate();
            return;
        }
        let offset = self.vertical(self.cursor_offset(), -1.).unwrap_or(0);
        self.move_to(offset, window, cx);
    }

    pub(super) fn down(&mut self, _: &Down, window: &mut Window, cx: &mut Context<Self>) {
        if !self.multiline {
            cx.propagate();
            return;
        }
        let offset = self
            .vertical(self.cursor_offset(), 1.)
            .unwrap_or(self.content.len());
        self.move_to(offset, window, cx);
    }

    pub(super) fn word_left(&mut self, _: &WordLeft, window: &mut Window, cx: &mut Context<Self>) {
        self.move_to(self.previous_word(self.cursor_offset()), window, cx);
    }

    pub(super) fn word_right(
        &mut self,
        _: &WordRight,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.move_to(self.next_word(self.cursor_offset()), window, cx);
    }

    pub(super) fn select_left(
        &mut self,
        _: &SelectLeft,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.select_to(self.previous_boundary(self.cursor_offset()), window, cx);
    }

    pub(super) fn select_right(
        &mut self,
        _: &SelectRight,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.select_to(self.next_boundary(self.cursor_offset()), window, cx);
    }

    pub(super) fn select_up(&mut self, _: &SelectUp, window: &mut Window, cx: &mut Context<Self>) {
        if !self.multiline {
            cx.propagate();
            return;
        }
        let offset = self.vertical(self.cursor_offset(), -1.).unwrap_or(0);
        self.select_to(offset, window, cx);
    }

    pub(super) fn select_down(
        &mut self,
        _: &SelectDown,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.multiline {
            cx.propagate();
            return;
        }
        let offset = self
            .vertical(self.cursor_offset(), 1.)
            .unwrap_or(self.content.len());
        self.select_to(offset, window, cx);
    }

    pub(super) fn select_word_left(
        &mut self,
        _: &SelectWordLeft,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.select_to(self.previous_word(self.cursor_offset()), window, cx);
    }

    pub(super) fn select_word_right(
        &mut self,
        _: &SelectWordRight,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.select_to(self.next_word(self.cursor_offset()), window, cx);
    }

    pub(super) fn select_all(
        &mut self,
        _: &SelectAll,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.move_to(0, window, cx);
        self.select_to(self.content.len(), window, cx);
    }

    pub(super) fn home(&mut self, _: &Home, window: &mut Window, cx: &mut Context<Self>) {
        self.move_to(self.line_start(self.cursor_offset()), window, cx);
    }

    pub(super) fn end(&mut self, _: &End, window: &mut Window, cx: &mut Context<Self>) {
        self.move_to(self.line_end(self.cursor_offset()), window, cx);
    }

    pub(super) fn select_home(
        &mut self,
        _: &SelectHome,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.select_to(self.line_start(self.cursor_offset()), window, cx);
    }

    pub(super) fn select_end(
        &mut self,
        _: &SelectEnd,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.select_to(self.line_end(self.cursor_offset()), window, cx);
    }

    pub(super) fn backspace(&mut self, _: &Backspace, window: &mut Window, cx: &mut Context<Self>) {
        if self.selected_range.is_empty() {
            let previous = self.previous_boundary(self.cursor_offset());
            if previous == self.cursor_offset() {
                return;
            }
            self.select_to(previous, window, cx);
        }
        self.replace_text_in_range(None, "", window, cx);
    }

    pub(super) fn delete(&mut self, _: &Delete, window: &mut Window, cx: &mut Context<Self>) {
        if self.selected_range.is_empty() {
            let next = self.next_boundary(self.cursor_offset());
            if next == self.cursor_offset() {
                return;
            }
            self.select_to(next, window, cx);
        }
        self.replace_text_in_range(None, "", window, cx);
    }

    pub(super) fn delete_word_left(
        &mut self,
        _: &DeleteWordLeft,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.selected_range.is_empty() {
            self.select_to(self.previous_word(self.cursor_offset()), window, cx);
        }
        self.replace_text_in_range(None, "", window, cx);
    }

    pub(super) fn enter(&mut self, _: &Enter, window: &mut Window, cx: &mut Context<Self>) {
        if self.multiline && !self.submit_on_enter {
            self.replace_text_in_range(None, "\n", window, cx);
        } else {
            cx.emit(InputEvent::Submit);
        }
    }

    /// Shift+Enter, for a multiline field where Enter submits.
    pub(super) fn new_line(&mut self, _: &NewLine, window: &mut Window, cx: &mut Context<Self>) {
        if self.multiline {
            self.replace_text_in_range(None, "\n", window, cx);
        }
    }

    pub(super) fn paste(&mut self, _: &Paste, window: &mut Window, cx: &mut Context<Self>) {
        let Some(item) = cx.read_from_clipboard() else {
            return;
        };
        if let Some(on_paste) = self.on_paste.clone()
            && on_paste(&item, window, cx)
        {
            return;
        }
        if let Some(text) = item.text() {
            let text = if self.multiline {
                text
            } else {
                text.replace('\n', " ")
            };
            self.replace_text_in_range(None, &text, window, cx);
        }
    }

    pub(super) fn copy(&mut self, _: &Copy, _: &mut Window, cx: &mut Context<Self>) {
        // Never put a hidden password on the clipboard.
        if !self.selected_range.is_empty() && !self.masked {
            cx.write_to_clipboard(ClipboardItem::new_string(
                self.content[self.selected_range.clone()].to_string(),
            ));
        }
    }

    pub(super) fn cut(&mut self, _: &Cut, window: &mut Window, cx: &mut Context<Self>) {
        if !self.selected_range.is_empty() && !self.masked {
            cx.write_to_clipboard(ClipboardItem::new_string(
                self.content[self.selected_range.clone()].to_string(),
            ));
            self.replace_text_in_range(None, "", window, cx);
        }
    }

    /// Saves the text before an edit so undo can bring it back. Typing in quick succession
    /// shares one snapshot.
    pub(super) fn record(&mut self, typing: bool) {
        let now = Instant::now();
        let grouped = typing
            && self
                .last_typed
                .is_some_and(|at| now.duration_since(at) < TYPING_GROUP);
        self.last_typed = typing.then_some(now);
        self.redo_stack.clear();
        if grouped {
            return;
        }
        self.undo_stack.push(Snapshot {
            content: self.content.clone(),
            selected_range: self.selected_range.clone(),
        });
        if self.undo_stack.len() > HISTORY_LIMIT {
            self.undo_stack.remove(0);
        }
    }

    pub(super) fn restore(
        &mut self,
        snapshot: Snapshot,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.content = snapshot.content;
        self.selected_range = snapshot.selected_range;
        self.selection_reversed = false;
        self.marked_range = None;
        self.last_typed = None;
        window.notify_text_input_changed(&self.focus_handle);
        cx.emit(InputEvent::Change(self.content.clone()));
        cx.notify();
    }

    pub(super) fn undo(&mut self, _: &Undo, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(snapshot) = self.undo_stack.pop() {
            self.redo_stack.push(Snapshot {
                content: self.content.clone(),
                selected_range: self.selected_range.clone(),
            });
            self.restore(snapshot, window, cx);
        }
    }

    pub(super) fn redo(&mut self, _: &Redo, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(snapshot) = self.redo_stack.pop() {
            self.undo_stack.push(Snapshot {
                content: self.content.clone(),
                selected_range: self.selected_range.clone(),
            });
            self.restore(snapshot, window, cx);
        }
    }

    /// Cuts `text` so the content stays within `max_length` once `replaced` is swapped for it.
    pub(super) fn fit(&self, text: String, replaced: &Range<usize>) -> String {
        let Some(max) = self.max_length else {
            return text;
        };
        let kept = self.content.chars().count() - self.content[replaced.clone()].chars().count();
        let room = max.saturating_sub(kept);
        text.chars().take(room).collect()
    }

    pub(super) fn index_for_mouse(&self, position: Point<Pixels>) -> usize {
        let (Some(bounds), Some(layout)) = (self.bounds, self.layout.as_ref()) else {
            return self.content.len();
        };
        let local = position - bounds.origin + self.scroll;
        self.content_offset(layout.display_index_for(local))
    }

    pub(super) fn on_mouse_down(
        &mut self,
        event: &MouseDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        window.focus(&self.focus_handle, cx);
        let offset = self.index_for_mouse(event.position);
        match event.click_count {
            2 if !self.masked => {
                let start = self.previous_word(self.next_boundary(offset));
                let end = self.next_word(start);
                self.move_to(start, window, cx);
                self.select_to(end, window, cx);
            }
            3.. => {
                self.move_to(self.line_start(offset), window, cx);
                self.select_to(self.line_end(offset), window, cx);
            }
            _ => {
                self.is_selecting = true;
                if event.modifiers.shift {
                    self.select_to(offset, window, cx);
                } else {
                    self.move_to(offset, window, cx);
                }
            }
        }
    }

    pub(super) fn on_mouse_up(&mut self, _: &MouseUpEvent, _: &mut Window, _: &mut Context<Self>) {
        self.is_selecting = false;
    }

    pub(super) fn on_mouse_move(
        &mut self,
        event: &MouseMoveEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.is_selecting {
            self.select_to(self.index_for_mouse(event.position), window, cx);
        }
    }
}
