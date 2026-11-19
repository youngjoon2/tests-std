//! The editing buffer: one source text and one bounded history of snapshots.

use std::sync::Arc;

use crate::document::{ByteRange, TextDocument};

/// Edit state of one [`TextBuffer`].
///
/// It rises with every change of the buffer, also with undo and redo, so a state that was
/// left never comes back under its old revision. It is not a content hash and means nothing
/// in another buffer or process.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Revision(u64);

/// One replacement: the bytes of `range` in the current snapshot become `text`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Patch {
    pub range: ByteRange,
    pub text: String,
}

/// What an edit call did.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EditOutcome {
    /// Whether the buffer went to another snapshot.
    pub changed: bool,
    /// The revision of the buffer after the call.
    pub revision: Revision,
}

/// Why an edit call was refused. A refused call changes nothing in the buffer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EditError {
    /// The range is reversed, reaches past the end of the current snapshot or does not lie
    /// on character boundaries.
    InvalidRange(ByteRange),
    /// Two patches of one call overlap; `first` does not start after `second`.
    Overlap { first: ByteRange, second: ByteRange },
    /// The buffer has no line id or no revision left to give.
    Exhausted,
    /// Stage stub: the body is not written in this stage.
    NotInThisStage,
}

/// The most history steps a buffer keeps.
pub const HISTORY_LIMIT: usize = 200;

/// The most snapshot bytes a buffer keeps in its history, whichever limit is reached first.
/// It counts the stored undo and redo snapshots, not the current one. When it is checked and
/// which steps go first is guarantee 4.4 of the description document.
pub const HISTORY_BYTES: usize = 64 * 1024 * 1024;

/// One source text with one bounded history. Every edit, whoever makes it, goes through
/// [`TextBuffer::apply`] or [`TextBuffer::apply_merged`], so raw edits and form edits share
/// the history.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TextBuffer {
    document: Arc<TextDocument>,
    revision: Revision,
    undo: Vec<Arc<TextDocument>>,
    redo: Vec<Arc<TextDocument>>,
}

impl TextBuffer {
    /// Starts a buffer at this document with an empty history. The ids of the document are
    /// kept as they are.
    pub fn new(document: TextDocument) -> TextBuffer {
        TextBuffer {
            document: Arc::new(document),
            revision: Revision(0),
            undo: Vec::new(),
            redo: Vec::new(),
        }
    }

    /// The current snapshot. It is shared, not copied.
    pub fn snapshot(&self) -> Arc<TextDocument> {
        Arc::clone(&self.document)
    }

    pub fn revision(&self) -> Revision {
        self.revision
    }

    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    /// Applies all patches as one history step. The ranges refer to the current snapshot.
    pub fn apply(&mut self, _patches: &[Patch]) -> Result<EditOutcome, EditError> {
        Err(EditError::NotInThisStage)
    }

    /// Applies all patches like [`TextBuffer::apply`], but the change joins the newest
    /// history step, the one the next [`TextBuffer::undo`] goes back over, so one undo takes
    /// back the joined change as a whole. With no step to join (`can_undo()` is false) it is
    /// [`TextBuffer::apply`].
    pub fn apply_merged(&mut self, _patches: &[Patch]) -> Result<EditOutcome, EditError> {
        Err(EditError::NotInThisStage)
    }

    /// Goes back one history step and restores that snapshot together with its line ids.
    pub fn undo(&mut self) -> Result<EditOutcome, EditError> {
        Err(EditError::NotInThisStage)
    }

    /// Goes forward one history step and restores that snapshot together with its line ids.
    pub fn redo(&mut self) -> Result<EditOutcome, EditError> {
        Err(EditError::NotInThisStage)
    }
}
