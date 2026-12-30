// The library's name as it shows up at runtime, in key contexts and element ids. gpui's
// `actions!` takes its namespace as an identifier, not a string, so the two action namespaces
// (`piece_native`, `piece_input`) are spelled out where they're declared.

pub(crate) const MENU_CONTEXT: &str = "PieceMenu";
pub(crate) const MODAL_CONTEXT: &str = "PieceModal";
pub(crate) const INPUT_CONTEXT: &str = "PieceInput";
/// Text that isn't a field, while some of it is selected.
pub(crate) const TEXT_CONTEXT: &str = "PieceText";
/// A focused control with a value the arrow keys move, like a slider or segmented control.
pub const STEPPER_CONTEXT: &str = "PieceStepper";

// Root's ids sit next to the app's own at the top of the tree, so they carry the prefix.
pub(crate) const ROOT_APPEARANCE_ID: &str = "piece-root-appearance";
pub(crate) const ROOT_CONTENT_ID: &str = "piece-root-content";
pub(crate) const ROOT_FRAME_ID: &str = "piece-root-frame";
