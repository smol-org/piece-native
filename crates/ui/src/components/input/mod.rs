use std::time::Duration;

use gpui::{App, KeyBinding, SharedString, actions};

use crate::names::{INPUT_CONTEXT, TEXT_CONTEXT};

mod editing;
mod element;
mod platform;
mod render;
mod state;

pub use render::{Input, InputVariant};
pub use state::InputState;

actions!(
    piece_input,
    [
        Backspace,
        Delete,
        DeleteWordLeft,
        Left,
        Right,
        Up,
        Down,
        WordLeft,
        WordRight,
        SelectLeft,
        SelectRight,
        SelectUp,
        SelectDown,
        SelectWordLeft,
        SelectWordRight,
        SelectAll,
        Home,
        End,
        SelectHome,
        SelectEnd,
        Paste,
        Cut,
        Copy,
        Enter,
        NewLine,
        Undo,
        Redo,
    ]
);

const BULLET: char = '\u{2022}';
const HISTORY_LIMIT: usize = 200;
// Typing within this long of the last keystroke undoes together, like a word at a time.
const TYPING_GROUP: Duration = Duration::from_millis(800);
// How long the caret stays shown, and then hidden.
const BLINK: Duration = Duration::from_millis(530);

// gpui only resolves `secondary-` when a keystroke is parsed with an OS, and KeyBinding::new
// parses without one, so pick the modifier here.
macro_rules! secondary {
    ($key:literal) => {
        if cfg!(target_os = "macos") {
            concat!("cmd-", $key)
        } else {
            concat!("ctrl-", $key)
        }
    };
}

pub(crate) fn bind_keys(cx: &mut App) {
    let context = Some(INPUT_CONTEXT);
    cx.bind_keys([
        KeyBinding::new("backspace", Backspace, context),
        KeyBinding::new("delete", Delete, context),
        KeyBinding::new("ctrl-backspace", DeleteWordLeft, context),
        KeyBinding::new("alt-backspace", DeleteWordLeft, context),
        KeyBinding::new("left", Left, context),
        KeyBinding::new("right", Right, context),
        KeyBinding::new("up", Up, context),
        KeyBinding::new("down", Down, context),
        KeyBinding::new("ctrl-left", WordLeft, context),
        KeyBinding::new("ctrl-right", WordRight, context),
        KeyBinding::new("alt-left", WordLeft, context),
        KeyBinding::new("alt-right", WordRight, context),
        KeyBinding::new("shift-left", SelectLeft, context),
        KeyBinding::new("shift-right", SelectRight, context),
        KeyBinding::new("shift-up", SelectUp, context),
        KeyBinding::new("shift-down", SelectDown, context),
        KeyBinding::new("ctrl-shift-left", SelectWordLeft, context),
        KeyBinding::new("ctrl-shift-right", SelectWordRight, context),
        KeyBinding::new(secondary!("a"), SelectAll, context),
        KeyBinding::new("home", Home, context),
        KeyBinding::new("end", End, context),
        KeyBinding::new("shift-home", SelectHome, context),
        KeyBinding::new("shift-end", SelectEnd, context),
        KeyBinding::new(secondary!("v"), Paste, context),
        KeyBinding::new(secondary!("c"), Copy, context),
        KeyBinding::new(secondary!("c"), Copy, Some(TEXT_CONTEXT)),
        KeyBinding::new(secondary!("x"), Cut, context),
        KeyBinding::new("enter", Enter, context),
        KeyBinding::new("shift-enter", NewLine, context),
        KeyBinding::new(secondary!("z"), Undo, context),
        KeyBinding::new(secondary!("shift-z"), Redo, context),
        KeyBinding::new("ctrl-y", Redo, context),
        // Not handled by the field itself, so it bubbles up to a combobox or modal.
        KeyBinding::new("escape", crate::components::Dismiss, context),
    ]);
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum InputEvent {
    Change(SharedString),
    Submit,
    Focus,
    Blur,
}

#[cfg(test)]
mod tests;
