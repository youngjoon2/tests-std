//! What one change of a document's text was.

use hbs_text::{ByteRange, Revision};

/// Whether an edit starts a history step or joins the newest one (GD-11).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EditMerge {
    /// The edit is a history step of its own.
    NewStep,
    /// The edit joins the newest history step when that step was an edit of this document and
    /// no undo, redo or save start came after it; otherwise it is a step of its own.
    WithPrevious,
}

/// What produced a change.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChangeCause {
    Edit,
    Undo,
    Redo,
    /// The buffer became the bytes read again from the file, as one history step (contract
    /// 27, `Documents::reload`).
    Reload,
}

/// One replacement that turns the old text into the new one: the bytes before `old.start`
/// and after `old.end` are unchanged, and `old` of the old text became `new` of the new text.
/// `old.start == new.start`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ChangeSpan {
    /// The range in the text before the change.
    pub old: ByteRange,
    /// The range in the text after the change.
    pub new: ByteRange,
}

/// The change that produced a revision.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DocumentChange {
    /// The revision before the change.
    pub before: Revision,
    /// The revision the change produced.
    pub after: Revision,
    pub cause: ChangeCause,
    pub span: ChangeSpan,
}
