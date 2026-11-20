//! Lossless text core: owned source bytes, physical lines, patches, line ids and bounded
//! history (contract 13).
//!
//! The description document is `docs/interfaces/hbs_text.md`. A document is parsed from its
//! bytes and kept byte for byte; a buffer edits it with patches and moves runs of lines,
//! gives every physical line an id that survives edits, line moves, undo and redo, and keeps a
//! bounded history. The line move is a skeleton in this stage (`EditError::NotInThisStage`).

mod buffer;
mod document;

#[cfg(feature = "fixtures")]
pub mod fixtures;

pub use buffer::{
    EditError, EditOutcome, HISTORY_BYTES, HISTORY_LIMIT, Patch, Revision, TextBuffer,
};
pub use document::{ByteRange, Line, LineEnding, LineId, Position, TextDocument, TextError};
