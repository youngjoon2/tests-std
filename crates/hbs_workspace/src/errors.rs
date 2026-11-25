//! Why a call of the service failed. The enums have no `Display`: the words a user reads
//! belong to the layer that shows them.

use std::io::ErrorKind;
use std::path::Path;
use std::sync::Arc;

use hbs_text::{EditError, Revision};

use crate::{DiskVersion, DocumentId};

/// What the system said about a file operation that failed (WU-10: the cause is shown).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IoFailure {
    /// The kind `std::io::Error::kind` gives.
    pub kind: ErrorKind,
    /// The system's error code (`std::io::Error::raw_os_error`), when the error came from the
    /// system.
    pub os_code: Option<i32>,
    /// The text of the `std::io::Error`. Its wording is not part of the contract: nobody reads
    /// meaning from it.
    pub message: String,
}

/// Why a document was not opened.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum OpenError {
    /// The path is not absolute. Answered by the call itself; no request is made.
    NotAbsolute,
    /// The file could not be read.
    Io(IoFailure),
    /// The bytes are not UTF-8, the only content error (ER-6). The fields are
    /// `valid_up_to()` and `error_len()` of `std::str::Utf8Error`.
    InvalidUtf8 {
        valid_up_to: usize,
        error_len: Option<usize>,
    },
    /// The file holds `bytes` bytes, more than `limit` (`DOCUMENT_MAX_BYTES`, ER-6).
    TooLarge { bytes: u64, limit: u64 },
    /// Line `line` (from 1, the numbering of `hbs_text::Line::number`) holds `bytes` bytes of
    /// content, more than `limit` (`LINE_MAX_BYTES`, ER-6, GD-21). The first such line is
    /// named. Contract 27 row a2 (`hbs_workspace.md` 27.18).
    LineTooLong { line: usize, bytes: u64, limit: u64 },
    /// The text buffer refused the bytes a reload read (contract 13): only a reload answers
    /// it, through `DocumentEvent::ReloadFailed`, when the buffer has no revision or line id
    /// left to give (`EditError::Exhausted`); nothing changes. Contract 27 row a2
    /// (`hbs_workspace.md` 27.19).
    Buffer(EditError),
}

/// Why an edit, a line move, an undo or a redo changed nothing.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum EditFailure {
    ReadOnlyCsv,
    /// The document is a DUT profile or a bench file and the bench is armed or its state is
    /// not known to be safe: the safety fields are read-only (`Documents::set_safety_locked`;
    /// design 10, FR-UXA-2).
    SafetyLocked,
    /// No open document has this id.
    UnknownDocument,
    /// The patches or the line move were made for `base`, but the document is at `current`.
    StaleBase {
        base: Revision,
        current: Revision,
    },
    /// The text core refused the patches (`hbs_text.md` 4.2) or the line move (4.8).
    Text(EditError),
    /// There is no history step to undo.
    NothingToUndo,
    /// There is no history step to redo.
    NothingToRedo,
}

/// The common atomic saver reports this step.
pub use hbs_files::SaveStep;

/// Why a save did not start or did not write the file.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum SaveError {
    ReadOnlyCsv,
    /// The document is a DUT profile or a bench file and the safety fields are read-only
    /// (`Documents::set_safety_locked`; FR-UXA-2). Nothing was written.
    SafetyLocked,
    /// The document is `bytes` long, more than `limit` (`DOCUMENT_MAX_BYTES`): open would refuse
    /// the file, so it is not written (`ux.md` 4.7, FR-UXA-33).
    TooLarge {
        bytes: u64,
        limit: u64,
    },
    /// Line `line` (from 1) holds `bytes` bytes of content, more than `limit`
    /// (`LINE_MAX_BYTES`; ADR 0029): open would refuse the file, so it is not written
    /// (FR-UXA-33).
    LineTooLong {
        line: usize,
        bytes: u64,
        limit: u64,
    },
    /// No open document has this id.
    UnknownDocument,
    /// A save of this document is running.
    InProgress,
    /// The file's bytes are not the ones this service last read or wrote (for an overwrite:
    /// not the version the user was shown). Nothing was written. `disk` is the version the
    /// save found at the target (contract 27, S2-CG plan OD-13).
    ChangedOnDisk {
        disk: DiskVersion,
    },
    /// A file operation failed at `step`. `leftover` is the temporary file the save made and
    /// could not remove, with the cause of that second failure; `None` when the temporary file
    /// was removed or never made (contract 27, S2-CG plan OD-14).
    Io {
        step: SaveStep,
        failure: IoFailure,
        leftover: Option<Leftover>,
    },
}

/// A temporary file that a failed save left behind, and why removing it failed (ER-7; ER-4:
/// the second cause is shown, not swallowed).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Leftover {
    /// The temporary file beside the target (`.hbs-save-<process>-<n>.tmp`).
    pub path: Arc<Path>,
    /// What the system said when the file was to be removed.
    pub failure: IoFailure,
}

/// Why `Documents::create` refused at once, before any file work.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum CreateError {
    /// The path is not absolute.
    NotAbsolute,
}

/// Why a create request ended without a document. What needs the disk is checked on the
/// background executor and answered by `DocumentEvent::CreateFailed`.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum CreateFailure {
    /// A file or a folder is already at the path.
    Exists,
    /// The parent folder of the path does not exist.
    ParentMissing,
    /// A document of the same file is open (the canonical-path rule of contract 45); this is
    /// its id.
    AlreadyOpen(DocumentId),
    /// A file operation failed.
    Io(IoFailure),
}

/// Why `Documents::reload` refused at once.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ReloadError {
    /// No open document has this id.
    UnknownDocument,
    /// A save of this document is running.
    Saving,
}

/// Why a document was not closed.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum CloseError {
    /// No open document has this id.
    UnknownDocument,
    /// A save of this document is running; close it when the save has ended.
    Saving,
}
