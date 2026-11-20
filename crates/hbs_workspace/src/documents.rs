//! The entity that holds the open documents.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use gpui::{AppContext, Context, EventEmitter};
use hbs_text::{EditError, EditOutcome, Patch, Revision, TextBuffer, TextDocument};

use crate::disk::{self, SaveJob};
use crate::span::{edit_span, smallest_span};
use crate::{
    ChangeCause, ChangeSpan, CloseError, CreateError, CreateRequest, DocumentChange, DocumentEvent,
    DocumentId, DocumentSnapshot, EditFailure, EditMerge, OpenError, OpenRequest, ReloadError,
    SaveError, SaveMode,
};

/// The largest file `Documents::open` opens, in bytes (GD-15, ER-6). One edit costs time in
/// proportion to the size of the document; this bound keeps that cost small.
pub const DOCUMENT_MAX_BYTES: u64 = 2 * 1024 * 1024;

/// The raw value of the first document id a service hands out. The fixture snapshot that no
/// service holds has the raw value 1; starting above it keeps that id from ever naming an open
/// document.
const FIRST_DOCUMENT: u64 = 2;

/// The open documents of one workspace, as a gpui entity (RS-1).
pub struct Documents {
    /// The open documents, in the order of their first `Opened` event.
    entries: Vec<Entry>,
    /// The raw value of the next document id; ids are never reused.
    next_document: u64,
    /// The raw value of the next open request number; numbers are never reused.
    next_request: u64,
    /// The number in the name of the next temporary file a save makes.
    next_save: u64,
}

/// One open document.
struct Entry {
    /// What `snapshot` hands out; replaced, never changed, when the document changes.
    snapshot: Arc<DocumentSnapshot>,
    buffer: TextBuffer,
    /// The canonical path of the file: what one-document-per-file compares, and where a save
    /// writes.
    file: PathBuf,
    /// The text whose bytes the service last read from or wrote to the file. `dirty` compares
    /// with it, and a save compares the file with it.
    known: Arc<TextDocument>,
    /// The newest history step is an edit of this document and no undo, redo or save start
    /// came after it, so `EditMerge::WithPrevious` joins it (GD-11).
    joinable: bool,
}

/// The direction of a history step.
#[derive(Clone, Copy)]
enum Step {
    Undo,
    Redo,
}

impl EventEmitter<DocumentEvent> for Documents {}

impl Documents {
    /// A service with no open document.
    pub fn new(_cx: &mut Context<Self>) -> Self {
        Documents {
            entries: Vec::new(),
            next_document: FIRST_DOCUMENT,
            next_request: 1,
            next_save: 1,
        }
    }

    /// The ids of the open documents, in opening order.
    pub fn ids(&self) -> Vec<DocumentId> {
        self.entries.iter().map(|entry| entry.snapshot.id).collect()
    }

    /// The current snapshot of an open document; `None` when no open document has this id.
    pub fn snapshot(&self, id: DocumentId) -> Option<Arc<DocumentSnapshot>> {
        self.index(id)
            .map(|index| Arc::clone(&self.entries[index].snapshot))
    }

    /// Starts reading the file at `path` on the background executor. Exactly one
    /// `DocumentEvent::Opened` or `DocumentEvent::OpenFailed` with the returned number
    /// follows on the foreground.
    ///
    /// The path is first made canonical on the background executor. When a document of that
    /// file is open, the request answers with it and the file is not read again. Otherwise the
    /// file is read and parsed on the background executor. Two requests for one file that are
    /// both reading when neither is open yet both read it; the one that ends second answers
    /// with the document the first one opened.
    pub fn open(&mut self, path: &Path, cx: &mut Context<Self>) -> Result<OpenRequest, OpenError> {
        if !path.is_absolute() {
            return Err(OpenError::NotAbsolute);
        }
        let request = OpenRequest::from_raw(self.next_request);
        self.next_request += 1;
        let given: Arc<Path> = Arc::from(path);
        let resolving = cx.background_spawn({
            let path = given.to_path_buf();
            async move { disk::resolve(&path) }
        });
        // Each `update` answers `None` when the service was released before the work ended:
        // nobody is left to tell, so the request stops there.
        cx.spawn(async move |this, cx| -> Option<()> {
            let file = match resolving.await {
                Ok(file) => file,
                Err(error) => {
                    return this
                        .update(cx, |documents, cx| {
                            documents.fail_open(request, given, error, cx);
                        })
                        .ok();
                }
            };
            let answered = this
                .update(cx, |documents, cx| {
                    documents.answer_if_open(request, &file, cx)
                })
                .ok()?;
            if answered {
                return Some(());
            }
            let reading = cx.background_spawn({
                let file = file.clone();
                async move { disk::read_document(&file) }
            });
            let read = reading.await;
            this.update(cx, |documents, cx| {
                documents.finish_open(request, given, file, read, cx);
            })
            .ok()
        })
        .detach();
        Ok(request)
    }

    /// Applies the patches, all made for revision `base` of the document, as one change.
    pub fn edit(
        &mut self,
        id: DocumentId,
        base: Revision,
        patches: &[Patch],
        merge: EditMerge,
        cx: &mut Context<Self>,
    ) -> Result<Arc<DocumentSnapshot>, EditFailure> {
        let index = self.index(id).ok_or(EditFailure::UnknownDocument)?;
        let entry = &mut self.entries[index];
        let current = entry.snapshot.revision;
        if base != current {
            return Err(EditFailure::StaleBase { base, current });
        }
        // An empty list changes no byte (`hbs_text.md` 4.2, 5).
        let Some((first, rest)) = patches.split_first() else {
            return Ok(Arc::clone(&entry.snapshot));
        };
        let before = entry.buffer.snapshot();
        let outcome = if merge == EditMerge::WithPrevious && entry.joinable {
            entry.buffer.apply_merged(patches)
        } else {
            entry.buffer.apply(patches)
        };
        if !changed(outcome)? {
            return Ok(Arc::clone(&entry.snapshot));
        }
        let after = entry.buffer.snapshot();
        let span = edit_span(first, rest, before.as_bytes().len(), after.as_bytes().len());
        entry.joinable = true;
        let snapshot = entry.record_change(current, ChangeCause::Edit, span);
        cx.emit(DocumentEvent::Changed {
            id,
            snapshot: Arc::clone(&snapshot),
        });
        Ok(snapshot)
    }

    /// Goes back one history step.
    pub fn undo(
        &mut self,
        id: DocumentId,
        cx: &mut Context<Self>,
    ) -> Result<Arc<DocumentSnapshot>, EditFailure> {
        self.step(id, Step::Undo, cx)
    }

    /// Goes forward one history step.
    pub fn redo(
        &mut self,
        id: DocumentId,
        cx: &mut Context<Self>,
    ) -> Result<Arc<DocumentSnapshot>, EditFailure> {
        self.step(id, Step::Redo, cx)
    }

    /// Starts writing the current bytes to the file on the background executor and returns
    /// the revision being written. Exactly one `DocumentEvent::Saved` or
    /// `DocumentEvent::SaveFailed` follows on the foreground.
    pub fn save(&mut self, id: DocumentId, cx: &mut Context<Self>) -> Result<Revision, SaveError> {
        let index = self.index(id).ok_or(SaveError::UnknownDocument)?;
        if self.entries[index].snapshot.saving.is_some() {
            return Err(SaveError::InProgress);
        }
        // The name is new for this service and holds the process id, so it differs from the
        // temporary file of a save of another service or of an earlier run. It is created
        // exclusively: a file of that name that is there anyway fails the save; it is never
        // overwritten.
        let temporary_name = format!(".hbs-save-{}-{}.tmp", std::process::id(), self.next_save);
        self.next_save += 1;
        let entry = &mut self.entries[index];
        let revision = entry.snapshot.revision;
        let text = Arc::clone(&entry.snapshot.text);
        let known = Arc::clone(&entry.known);
        let target = entry.file.clone();
        let temporary = target.with_file_name(temporary_name);
        entry.joinable = false;
        entry.snapshot = Arc::new(DocumentSnapshot {
            saving: Some(revision),
            save_error: None,
            ..(*entry.snapshot).clone()
        });
        let writing = cx.background_spawn({
            let text = Arc::clone(&text);
            async move {
                disk::save_document(&SaveJob {
                    bytes: text.as_bytes(),
                    known: known.as_bytes(),
                    target: &target,
                    temporary: &temporary,
                })
            }
        });
        // `update` answers `None` when the service was released before the write ended:
        // nobody is left to tell.
        cx.spawn(async move |this, cx| -> Option<()> {
            let result = writing.await;
            this.update(cx, |documents, cx| {
                documents.finish_save(id, revision, text, result, cx);
            })
            .ok()
        })
        .detach();
        Ok(revision)
    }

    /// Asks for a new document of empty text bound to `path` (contract 27; S2-CG plan 4.3 item
    /// 1, OD-12). Refused at once only when the path is not absolute; what needs the disk is
    /// checked on the background executor and answered by exactly one
    /// `DocumentEvent::Created` or `DocumentEvent::CreateFailed` with the returned number.
    /// Nothing is written.
    ///
    /// Skeleton: answers `CreateError::NotInThisStage` and changes nothing (package S2-G3).
    pub fn create(
        &mut self,
        _path: &Path,
        _cx: &mut Context<Self>,
    ) -> Result<CreateRequest, CreateError> {
        Err(CreateError::NotInThisStage)
    }

    /// Starts a save as `save` does, with `mode` saying which file on disk it may replace
    /// (contract 27; S2-CG plan 4.3 item 2, OD-13).
    ///
    /// Skeleton: answers `SaveError::NotInThisStage` and changes nothing (package S2-G3).
    pub fn save_with(
        &mut self,
        _id: DocumentId,
        _mode: SaveMode,
        _cx: &mut Context<Self>,
    ) -> Result<Revision, SaveError> {
        Err(SaveError::NotInThisStage)
    }

    /// Reads the file again on the background executor and makes the buffer those bytes as
    /// one history step with cause `ChangeCause::Reload` (contract 27; S2-CG plan 4.3 item 3,
    /// OD-13). Exactly one `DocumentEvent::Reloaded` or `DocumentEvent::ReloadFailed` ends the
    /// request; a failure changes nothing.
    ///
    /// Skeleton: answers `ReloadError::NotInThisStage` and changes nothing (package S2-G3).
    pub fn reload(&mut self, _id: DocumentId, _cx: &mut Context<Self>) -> Result<(), ReloadError> {
        Err(ReloadError::NotInThisStage)
    }

    /// The saves whose `Saved` or `SaveFailed` event has not been emitted yet, over all
    /// documents (contract 27; the quit order of the assembly waits for zero).
    pub fn writes_running(&self) -> usize {
        self.entries
            .iter()
            .filter(|entry| entry.snapshot.saving.is_some())
            .count()
    }

    /// Removes the document without asking and without saving.
    pub fn close(&mut self, id: DocumentId, cx: &mut Context<Self>) -> Result<(), CloseError> {
        let index = self.index(id).ok_or(CloseError::UnknownDocument)?;
        if self.entries[index].snapshot.saving.is_some() {
            return Err(CloseError::Saving);
        }
        self.entries.remove(index);
        cx.emit(DocumentEvent::Closed { id });
        Ok(())
    }

    fn index(&self, id: DocumentId) -> Option<usize> {
        self.entries
            .iter()
            .position(|entry| entry.snapshot.id == id)
    }

    fn step(
        &mut self,
        id: DocumentId,
        step: Step,
        cx: &mut Context<Self>,
    ) -> Result<Arc<DocumentSnapshot>, EditFailure> {
        let index = self.index(id).ok_or(EditFailure::UnknownDocument)?;
        let entry = &mut self.entries[index];
        let current = entry.snapshot.revision;
        let before = entry.buffer.snapshot();
        let (outcome, nothing, cause) = match step {
            Step::Undo => (
                entry.buffer.undo(),
                EditFailure::NothingToUndo,
                ChangeCause::Undo,
            ),
            Step::Redo => (
                entry.buffer.redo(),
                EditFailure::NothingToRedo,
                ChangeCause::Redo,
            ),
        };
        if !changed(outcome)? {
            return Err(nothing);
        }
        let after = entry.buffer.snapshot();
        let span = smallest_span(before.as_str(), after.as_str());
        entry.joinable = false;
        let snapshot = entry.record_change(current, cause, span);
        cx.emit(DocumentEvent::Changed {
            id,
            snapshot: Arc::clone(&snapshot),
        });
        Ok(snapshot)
    }

    fn fail_open(
        &mut self,
        request: OpenRequest,
        path: Arc<Path>,
        error: OpenError,
        cx: &mut Context<Self>,
    ) {
        cx.emit(DocumentEvent::OpenFailed {
            request,
            path,
            error,
        });
    }

    /// Answers the request with the open document of the canonical path `file`, if there is
    /// one, and says whether it did.
    fn answer_if_open(
        &mut self,
        request: OpenRequest,
        file: &Path,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(id) = self
            .entries
            .iter()
            .find(|entry| entry.file == file)
            .map(|entry| entry.snapshot.id)
        else {
            return false;
        };
        cx.emit(DocumentEvent::Opened { request, id });
        true
    }

    fn finish_open(
        &mut self,
        request: OpenRequest,
        path: Arc<Path>,
        file: PathBuf,
        read: Result<TextDocument, OpenError>,
        cx: &mut Context<Self>,
    ) {
        // Another request for the same file may have opened it while this one was reading.
        if self.answer_if_open(request, &file, cx) {
            return;
        }
        let document = match read {
            Ok(document) => document,
            Err(error) => {
                self.fail_open(request, path, error, cx);
                return;
            }
        };
        let id = DocumentId::from_raw(self.next_document);
        self.next_document += 1;
        let buffer = TextBuffer::new(document);
        let text = buffer.snapshot();
        let snapshot = Arc::new(DocumentSnapshot {
            id,
            path,
            text: Arc::clone(&text),
            revision: buffer.revision(),
            dirty: false,
            can_undo: buffer.can_undo(),
            can_redo: buffer.can_redo(),
            last_change: None,
            saving: None,
            save_error: None,
        });
        self.entries.push(Entry {
            snapshot,
            buffer,
            file,
            known: text,
            joinable: false,
        });
        cx.emit(DocumentEvent::Opened { request, id });
    }

    fn finish_save(
        &mut self,
        id: DocumentId,
        revision: Revision,
        written: Arc<TextDocument>,
        result: Result<(), SaveError>,
        cx: &mut Context<Self>,
    ) {
        // `close` refuses while a save runs, so the document is still open here.
        let Some(index) = self.index(id) else {
            return;
        };
        let entry = &mut self.entries[index];
        let save_error = match &result {
            Ok(()) => {
                entry.known = written;
                None
            }
            Err(error) => Some(error.clone()),
        };
        entry.snapshot = Arc::new(DocumentSnapshot {
            dirty: differs(&entry.snapshot.text, &entry.known),
            saving: None,
            save_error,
            ..(*entry.snapshot).clone()
        });
        cx.emit(match result {
            Ok(()) => DocumentEvent::Saved { id, revision },
            Err(error) => DocumentEvent::SaveFailed {
                id,
                revision,
                error,
            },
        });
    }
}

impl Entry {
    /// Makes the snapshot of the buffer's new state, the one a change from revision `before`
    /// produced, and keeps it as the current one.
    fn record_change(
        &mut self,
        before: Revision,
        cause: ChangeCause,
        span: ChangeSpan,
    ) -> Arc<DocumentSnapshot> {
        let text = self.buffer.snapshot();
        let revision = self.buffer.revision();
        let snapshot = Arc::new(DocumentSnapshot {
            id: self.snapshot.id,
            path: Arc::clone(&self.snapshot.path),
            dirty: differs(&text, &self.known),
            text,
            revision,
            can_undo: self.buffer.can_undo(),
            can_redo: self.buffer.can_redo(),
            last_change: Some(DocumentChange {
                before,
                after: revision,
                cause,
                span,
            }),
            saving: self.snapshot.saving,
            save_error: self.snapshot.save_error.clone(),
        });
        self.snapshot = Arc::clone(&snapshot);
        snapshot
    }
}

/// Whether a call of the buffer changed its text; a refused call is the failure `Text`.
fn changed(outcome: Result<EditOutcome, EditError>) -> Result<bool, EditFailure> {
    outcome
        .map(|outcome| outcome.changed)
        .map_err(EditFailure::Text)
}

/// The bytes of `text` differ from the `known` bytes (GD-13). The cheap checks come first: the
/// same snapshot, then the lengths; the bytes are compared only when the lengths are equal.
fn differs(text: &Arc<TextDocument>, known: &Arc<TextDocument>) -> bool {
    if Arc::ptr_eq(text, known) {
        return false;
    }
    let (text, known) = (text.as_bytes(), known.as_bytes());
    text.len() != known.len() || text != known
}
