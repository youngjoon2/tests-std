//! The entity that holds the open documents.

use std::path::Path;
use std::sync::Arc;

use gpui::{Context, EventEmitter};
use hbs_text::{Patch, Revision};

use crate::{
    CloseError, DocumentEvent, DocumentId, DocumentSnapshot, EditFailure, EditMerge, OpenError,
    OpenRequest, SaveError,
};

/// The largest file `Documents::open` opens, in bytes (GD-15, ER-6). One edit costs time in
/// proportion to the size of the document; this bound keeps that cost small.
pub const DOCUMENT_MAX_BYTES: u64 = 2 * 1024 * 1024;

/// The open documents of one workspace, as a gpui entity (RS-1).
pub struct Documents {
    /// The current snapshot of every open document, in opening order.
    entries: Vec<Arc<DocumentSnapshot>>,
}

impl EventEmitter<DocumentEvent> for Documents {}

impl Documents {
    /// A service with no open document.
    pub fn new(_cx: &mut Context<Self>) -> Self {
        Documents {
            entries: Vec::new(),
        }
    }

    /// The ids of the open documents, in opening order.
    pub fn ids(&self) -> Vec<DocumentId> {
        self.entries.iter().map(|snapshot| snapshot.id).collect()
    }

    /// The current snapshot of an open document; `None` when no open document has this id.
    pub fn snapshot(&self, id: DocumentId) -> Option<Arc<DocumentSnapshot>> {
        self.entries
            .iter()
            .find(|snapshot| snapshot.id == id)
            .map(Arc::clone)
    }

    /// Starts reading the file at `path` on the background executor. Exactly one
    /// `DocumentEvent::Opened` or `DocumentEvent::OpenFailed` with the returned number
    /// follows on the foreground.
    pub fn open(
        &mut self,
        _path: &Path,
        _cx: &mut Context<Self>,
    ) -> Result<OpenRequest, OpenError> {
        Err(OpenError::NotInThisStage)
    }

    /// Applies the patches, all made for revision `base` of the document, as one change.
    pub fn edit(
        &mut self,
        _id: DocumentId,
        _base: Revision,
        _patches: &[Patch],
        _merge: EditMerge,
        _cx: &mut Context<Self>,
    ) -> Result<Arc<DocumentSnapshot>, EditFailure> {
        Err(EditFailure::NotInThisStage)
    }

    /// Goes back one history step.
    pub fn undo(
        &mut self,
        _id: DocumentId,
        _cx: &mut Context<Self>,
    ) -> Result<Arc<DocumentSnapshot>, EditFailure> {
        Err(EditFailure::NotInThisStage)
    }

    /// Goes forward one history step.
    pub fn redo(
        &mut self,
        _id: DocumentId,
        _cx: &mut Context<Self>,
    ) -> Result<Arc<DocumentSnapshot>, EditFailure> {
        Err(EditFailure::NotInThisStage)
    }

    /// Starts writing the current bytes to the file on the background executor and returns
    /// the revision being written. Exactly one `DocumentEvent::Saved` or
    /// `DocumentEvent::SaveFailed` follows on the foreground.
    pub fn save(
        &mut self,
        _id: DocumentId,
        _cx: &mut Context<Self>,
    ) -> Result<Revision, SaveError> {
        Err(SaveError::NotInThisStage)
    }

    /// Removes the document without asking and without saving.
    pub fn close(&mut self, _id: DocumentId, _cx: &mut Context<Self>) -> Result<(), CloseError> {
        Err(CloseError::NotInThisStage)
    }
}
