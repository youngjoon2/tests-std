//! Lossless text core: owned source bytes, physical lines, patches, line ids, bounded history
//! and the line comparison (contract 13).
//!
//! The description document is `docs/interfaces/hbs_text.md`. A document is parsed from its
//! bytes and kept byte for byte; a buffer edits it with patches and moves runs of lines,
//! gives every physical line an id that survives edits, line moves, undo and redo, and keeps a
//! bounded history. The line comparison links the lines of one snapshot to the lines of
//! another by their content (section 10 of the description document).

mod buffer;
mod compare;
mod document;
mod review;
pub use review::{ChangedLines, changed_lines};

#[cfg(feature = "fixtures")]
pub mod fixtures;

pub use buffer::{
    EditError, EditOutcome, HISTORY_BYTES, HISTORY_LIMIT, Patch, ReviewedEditError, Revision,
    TextBuffer,
};
pub use compare::{COMPARE_CELLS, CompareError, LineLink, compare_lines};
pub use document::{ByteRange, Line, LineEnding, LineId, Position, TextDocument, TextError};
