use std::{ops::Range, rc::Rc, time::Instant};

use gpui::{
    App, Bounds, ClipboardItem, Context, EventEmitter, FocusHandle, Focusable, Pixels, Point,
    SharedString, Subscription, Task, Window,
};

use super::element::TextLayout;
use super::{BLINK, InputEvent};

type PasteHandler = Rc<dyn Fn(&ClipboardItem, &mut Window, &mut App) -> bool>;

pub struct InputState {
    pub(super) focus_handle: FocusHandle,
    pub(super) content: SharedString,
    pub(super) placeholder: SharedString,
    pub(super) selected_range: Range<usize>,
    pub(super) selection_reversed: bool,
    pub(super) marked_range: Option<Range<usize>>,
    pub(super) multiline: bool,
    pub(super) submit_on_enter: bool,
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
    pub(super) on_paste: Option<PasteHandler>,
    pub(super) caret_shown: bool,
    // The text and caret the blinking last started over for.
    caret_at: (SharedString, usize),
    blink: Option<Task<()>>,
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
            cx.on_focus(&focus_handle, window, |this, _, cx| {
                this.start_blinking(cx);
                cx.emit(InputEvent::Focus);
            }),
            cx.on_blur(&focus_handle, window, |this, _, cx| {
                this.is_selecting = false;
                this.blink = None;
                this.caret_shown = true;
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
            submit_on_enter: false,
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
            on_paste: None,
            caret_shown: true,
            caret_at: Default::default(),
            blink: None,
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

    /// For a message field: Enter in a multiline field submits, and Shift+Enter adds the line.
    pub fn submit_on_enter(mut self) -> Self {
        self.submit_on_enter = true;
        self
    }

    /// Sees what's pasted first, for a field that also takes images or files. Returns whether it
    /// took it, otherwise the text goes in the field. It can't read or change this state.
    pub fn on_paste(
        mut self,
        handler: impl Fn(&ClipboardItem, &mut Window, &mut App) -> bool + 'static,
    ) -> Self {
        self.on_paste = Some(Rc::new(handler));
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

    fn start_blinking(&mut self, cx: &mut Context<Self>) {
        self.caret_shown = true;
        if cx.reduce_motion() {
            self.blink = None;
            return;
        }
        self.blink = Some(cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(BLINK).await;
                let blinked = this.update(cx, |this, cx| {
                    this.caret_shown = !this.caret_shown;
                    cx.notify();
                });
                if blinked.is_err() {
                    break;
                }
            }
        }));
    }

    /// Shows the caret and starts over when it moved, so it never hides while typing.
    pub(super) fn keep_caret(&mut self, cx: &mut Context<Self>) {
        let offset = self.cursor_offset();
        if self.caret_at.1 != offset || self.caret_at.0 != self.content {
            self.caret_at = (self.content.clone(), offset);
            if self.blink.is_some() {
                self.start_blinking(cx);
            }
        }
    }

    pub fn focus(&self, window: &mut Window, cx: &mut App) {
        window.focus(&self.focus_handle, cx);
    }

    pub fn is_focused(&self, window: &Window) -> bool {
        self.focus_handle.is_focused(window)
    }
}
