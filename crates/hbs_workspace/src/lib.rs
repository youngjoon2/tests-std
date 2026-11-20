//! The document part of the workspace service (contract 45).
//!
//! The description document is `docs/interfaces/hbs_workspace.md`. The entity [`Documents`]
//! opens document files, keeps each one in an `hbs_text::TextBuffer`, edits, undoes, redoes,
//! saves and closes them, hands out immutable snapshots and reports every change as an event.
//! File IO runs on the gpui background executor with `std::fs`; state changes happen on the
//! foreground only.

mod change;
mod disk;
mod documents;
mod errors;
mod ids;
mod snapshot;
mod span;

#[cfg(feature = "fixtures")]
pub mod fixtures;

pub use change::{ChangeCause, ChangeSpan, DocumentChange, EditMerge};
pub use documents::{DOCUMENT_MAX_BYTES, Documents};
pub use errors::{CloseError, EditFailure, IoFailure, OpenError, SaveError, SaveStep};
pub use ids::{DocumentId, OpenRequest};
pub use snapshot::{DocumentEvent, DocumentSnapshot};
