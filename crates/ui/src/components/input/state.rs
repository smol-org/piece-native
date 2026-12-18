use std::{ops::Range, time::Instant};

use gpui::{
    App, Bounds, Context, EventEmitter, FocusHandle, Focusable, Pixels, Point, SharedString,
    Subscription, Window,
};

use super::InputEvent;
use super::element::TextLayout;

pub struct InputState {
    pub(super) focus_handle: FocusHandle,
    pub(super) content: SharedString,
    pub(super) placeholder: SharedString,
    pub(super) selected_range: Range<usize>,
    pub(super) selection_reversed: bool,
    pub(super) marked_range: Option<Range<usize>>,
    pub(super) multiline: bool,
    pub(super) masked: bool,
    pub(super) min_rows: usize,
    pub(super) max_rows: usize,
    pub(super) layout: Option<TextLayout>,
    pub(super) bounds: Option<Bounds<Pixels>>,
    pub(super) scroll: Point<Pixels>,
    pub(super) is_selecting: bool,
    pub(super) max_length: Option<usize>,
    pub(super) undo_stack: Vec<Snapshot>,
    pub(super) redo_stack: Vec<Snapshot>,
    pub(super) last_typed: Option<Instant>,
    pub(super) _subscriptions: Vec<Subscription>,
}

#[derive(Clone)]
pub(super) struct Snapshot {
    pub(super) content: SharedString,
    pub(super) selected_range: Range<usize>,
}

impl EventEmitter<InputEvent> for InputState {}

impl Focusable for InputState {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl InputState {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus_handle = cx.focus_handle().tab_stop(true);
        let subscriptions = vec![
            cx.on_focus(&focus_handle, window, |_, _, cx| cx.emit(InputEvent::Focus)),
            cx.on_blur(&focus_handle, window, |this, _, cx| {
                this.is_selecting = false;
                cx.emit(InputEvent::Blur);
                cx.notify();
            }),
        ];
        Self {
            focus_handle,
            content: SharedString::default(),
            placeholder: SharedString::default(),
            selected_range: 0..0,
            selection_reversed: false,
            marked_range: None,
            multiline: false,
            masked: false,
            min_rows: 3,
            max_rows: 8,
            layout: None,
            bounds: None,
            scroll: Point::default(),
            is_selecting: false,
            max_length: None,
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            last_typed: None,
            _subscriptions: subscriptions,
        }
    }

    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    pub fn default_value(mut self, value: impl Into<SharedString>) -> Self {
        self.content = value.into();
        self.selected_range = self.content.len()..self.content.len();
        self
    }

    /// A textarea: Enter inserts a newline, text wraps, and the field grows from `min_rows`
    /// to `max_rows` before it scrolls.
    pub fn multiline(mut self, min_rows: usize, max_rows: usize) -> Self {
        self.multiline = true;
        self.min_rows = min_rows.max(1);
        self.max_rows = max_rows.max(self.min_rows);
        self
    }

    pub fn masked(mut self, masked: bool) -> Self {
        self.masked = masked;
        self
    }

    /// The most characters the field takes. Typing and pasting past it are cut off.
    pub fn max_length(mut self, max_length: usize) -> Self {
        self.max_length = Some(max_length);
        self
    }

    pub fn limit(&self) -> Option<usize> {
        self.max_length
    }

    /// The length in characters, which is what `max_length` counts.
    pub fn char_count(&self) -> usize {
        self.content.chars().count()
    }

    pub fn value(&self) -> &SharedString {
        &self.content
    }

    pub fn is_masked(&self) -> bool {
        self.masked
    }

    pub fn set_masked(&mut self, masked: bool, cx: &mut Context<Self>) {
        self.masked = masked;
        cx.notify();
    }

    /// Replaces the text from code, like showing another object's name. That isn't an edit the
    /// user made, so it clears undo and redo: undoing past it would write the old object's
    /// text onto the new one.
    pub fn set_value(&mut self, value: impl Into<SharedString>, cx: &mut Context<Self>) {
        self.undo_stack.clear();
        self.redo_stack.clear();
        self.last_typed = None;
        self.replace_content(value.into(), cx);
    }

    /// Empties the field as a user edit, so undo brings the text back.
    pub(super) fn clear(&mut self, cx: &mut Context<Self>) {
        if self.content.is_empty() {
            return;
        }
        self.record(false);
        self.replace_content(SharedString::default(), cx);
    }

    pub(super) fn replace_content(&mut self, value: SharedString, cx: &mut Context<Self>) {
        self.content = value;
        self.selected_range = self.content.len()..self.content.len();
        self.marked_range = None;
        cx.emit(InputEvent::Change(self.content.clone()));
        cx.notify();
    }

    pub fn set_placeholder(
        &mut self,
        placeholder: impl Into<SharedString>,
        cx: &mut Context<Self>,
    ) {
        let placeholder = placeholder.into();
        if self.placeholder != placeholder {
            self.placeholder = placeholder;
            cx.notify();
        }
    }

    pub fn focus(&self, window: &mut Window, cx: &mut App) {
        window.focus(&self.focus_handle, cx);
    }

    pub fn is_focused(&self, window: &Window) -> bool {
        self.focus_handle.is_focused(window)
    }
}
