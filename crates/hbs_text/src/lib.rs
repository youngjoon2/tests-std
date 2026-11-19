//! Lossless text core: owned source bytes, physical lines, patches, line ids and bounded
//! history (contract 13).
//!
//! The description document is `docs/interfaces/hbs_text.md`. This is the contract skeleton:
//! the types, the accessors and the functions the contract lists as working are real. The
//! bodies that parse and edit answer with the stage error of their error type until the
//! stage-1 implementation package fills them.

mod buffer;
mod document;

#[cfg(feature = "fixtures")]
pub mod fixtures;

pub use buffer::{
    EditError, EditOutcome, HISTORY_BYTES, HISTORY_LIMIT, Patch, Revision, TextBuffer,
};
pub use document::{ByteRange, Line, LineEnding, LineId, Position, TextDocument, TextError};
