//! Hand-made fixtures of contract 45 (plan S1-CG 4.1), behind the feature `fixtures`. No
//! product path calls them.
//!
//! - Byte documents: the bytes of document files, written as literals in this code. No file
//!   with special bytes is in the repository; tests write these bytes into scratch folders
//!   (TS-3, TS-8).
//! - Edit cases: one edit of a byte document each, with the bytes and spans after the edit and
//!   after undo written by hand.
//! - A snapshot of an LF-only text that no service holds, for tests of views without a file.
//! - Relative file names with Hangul and spaces (WU-4).

mod cases;
mod documents;
mod snapshot;

pub use cases::{EditCase, edit_cases};
pub use documents::{
    DOC_CRLF_BOM, DOC_LF, DOC_MIXED_NO_FINAL_NEWLINE, DOC_ODDITIES, FILE_NAMES, NOT_UTF8,
    NOT_UTF8_ERROR, OVER_LIMIT_ERROR, doc_at_limit, doc_over_limit,
};
pub use snapshot::snapshot_lf;
