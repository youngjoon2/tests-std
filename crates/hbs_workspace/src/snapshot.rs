//! The immutable picture of one document, and the events of the service.

use std::path::Path;
use std::sync::Arc;

use hbs_text::{Revision, TextDocument};

use crate::{
    CreateFailure, CreateRequest, DocumentChange, DocumentId, OpenError, OpenRequest, SaveError,
};

/// One document at one revision. Immutable; `Documents::snapshot` hands out the same `Arc`
/// until the document changes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DocumentSnapshot {
    pub id: DocumentId,
    /// The path as given to the open that opened the document. Not made canonical.
    pub path: Arc<Path>,
    pub text: Arc<TextDocument>,
    pub revision: Revision,
    /// The bytes differ from the bytes this service last read from or wrote to the file
    /// (GD-13).
    pub dirty: bool,
    pub can_undo: bool,
    pub can_redo: bool,
    /// The change that produced this revision; `None` for the revision the open produced.
    pub last_change: Option<DocumentChange>,
    /// A write of that revision is running.
    pub saving: Option<Revision>,
    /// The cause of the last finished save when it failed; cleared when a save starts.
    pub save_error: Option<SaveError>,
}

/// What the service reports. Events of one document come in this order: `Opened` first,
/// `Closed` last, `Changed` in revision order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DocumentEvent {
    /// The request ended with a document: a new one, or the one already open for that file.
    Opened {
        request: OpenRequest,
        id: DocumentId,
    },
    /// The request ended without a document.
    OpenFailed {
        request: OpenRequest,
        path: Arc<Path>,
        error: OpenError,
    },
    /// The text changed; `snapshot` is the one this change produced and
    /// `snapshot.last_change` says what changed.
    Changed {
        id: DocumentId,
        snapshot: Arc<DocumentSnapshot>,
    },
    /// The bytes of `revision` were written to the file.
    Saved { id: DocumentId, revision: Revision },
    /// The save of `revision` wrote nothing to the target.
    SaveFailed {
        id: DocumentId,
        revision: Revision,
        error: SaveError,
    },
    /// The document was closed.
    Closed { id: DocumentId },
    /// The create request ended with a new document of empty text bound to the path; no file
    /// was written (contract 27).
    Created {
        request: CreateRequest,
        id: DocumentId,
    },
    /// The create request ended without a document.
    CreateFailed {
        request: CreateRequest,
        path: Arc<Path>,
        failure: CreateFailure,
    },
    /// A reload ended: the document holds the bytes read and is not dirty. When the bytes
    /// differed from the text, the `Changed` with cause `Reload` came before (contract 27).
    Reloaded { id: DocumentId },
    /// A reload read nothing usable; the document did not change (contract 27).
    ReloadFailed { id: DocumentId, error: OpenError },
}
