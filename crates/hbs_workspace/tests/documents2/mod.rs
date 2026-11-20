//! The additions of contract 27 to the documents service (`hbs_workspace.md` 27.3), tested on
//! real files in scratch folders whose paths hold Hangul and spaces (`FILE_NAMES`, WU-4):
//! `create` (`create`), `reload` (`reload`), and `save_with` with the version a refused save
//! carries (`overwrite`). The case list is 27.10, "문서".
//!
//! The helpers here use public API only; they add to the ones of `documents` (contract 45),
//! which they reuse. Two of them hold a file or a folder open without sharing it, so that the
//! system refuses every other open of it: a lock another program holds (WU-10).

mod create;
mod overwrite;
mod reload;

use std::fs::{File, OpenOptions};
use std::os::windows::fs::OpenOptionsExt;
use std::path::Path;

use gpui::{Entity, TestAppContext};
use hbs_workspace::{
    CreateFailure, CreateRequest, DocumentEvent, DocumentId, Documents, ReloadError, SaveMode,
};

use crate::support::EventLog;

/// Asks for a new document at `path`; panics when the call refuses.
pub fn request_create(
    documents: &Entity<Documents>,
    path: &Path,
    cx: &mut TestAppContext,
) -> CreateRequest {
    match documents.update(cx, |documents, cx| documents.create(path, cx)) {
        Ok(request) => request,
        Err(error) => panic!("create of {} refused: {error:?}", path.display()),
    }
}

/// Creates a document at `path`, parks the executor and returns the id of the one `Created`
/// event, which must answer the request. No other event may come.
pub fn create(
    documents: &Entity<Documents>,
    events: &EventLog,
    path: &Path,
    cx: &mut TestAppContext,
) -> DocumentId {
    let request = request_create(documents, path, cx);
    cx.run_until_parked();
    match events.take().as_slice() {
        [
            DocumentEvent::Created {
                request: answered,
                id,
            },
        ] if *answered == request => *id,
        other => panic!("create of {}: unexpected events {other:?}", path.display()),
    }
}

/// Asks for a new document at `path`, parks the executor and returns the failure of the one
/// `CreateFailed` event, which must answer the request with the path as given.
pub fn create_failure(
    documents: &Entity<Documents>,
    events: &EventLog,
    path: &Path,
    cx: &mut TestAppContext,
) -> CreateFailure {
    let request = request_create(documents, path, cx);
    cx.run_until_parked();
    match events.take().as_slice() {
        [
            DocumentEvent::CreateFailed {
                request: answered,
                path: failed,
                failure,
            },
        ] if *answered == request && failed.as_ref() == path => failure.clone(),
        other => panic!("create of {}: unexpected events {other:?}", path.display()),
    }
}

/// Starts a reload, checks that the call answered `Ok` and emitted nothing, parks the
/// executor and returns the events that followed.
pub fn reload(
    documents: &Entity<Documents>,
    events: &EventLog,
    id: DocumentId,
    cx: &mut TestAppContext,
) -> Vec<DocumentEvent> {
    let started: Result<(), ReloadError> =
        documents.update(cx, |documents, cx| documents.reload(id, cx));
    assert_eq!(started, Ok(()));
    assert_eq!(
        events.take(),
        Vec::<DocumentEvent>::new(),
        "nothing before the executor runs"
    );
    cx.run_until_parked();
    events.take()
}

/// Starts a save with `mode` as `documents::save` does for `save`, and returns the one event
/// that ended it, which must name the document and the revision the call answered.
pub fn save_with(
    documents: &Entity<Documents>,
    events: &EventLog,
    id: DocumentId,
    mode: SaveMode,
    cx: &mut TestAppContext,
) -> DocumentEvent {
    let revision = match documents.update(cx, |documents, cx| documents.save_with(id, mode, cx)) {
        Ok(revision) => revision,
        Err(error) => panic!("save_with refused: {error:?}"),
    };
    assert_eq!(events.take(), Vec::<DocumentEvent>::new());
    cx.run_until_parked();
    let mut ended = events.take();
    assert_eq!(ended.len(), 1, "one event ends a save: {ended:?}");
    let event = ended.remove(0);
    match &event {
        DocumentEvent::Saved {
            id: saved,
            revision: written,
        }
        | DocumentEvent::SaveFailed {
            id: saved,
            revision: written,
            ..
        } => assert_eq!((*saved, *written), (id, revision)),
        other => panic!("not the end of a save: {other:?}"),
    }
    event
}

/// `FILE_FLAG_BACKUP_SEMANTICS` of Win32: the flag that lets `CreateFileW` open a folder.
const OPEN_FOLDER: u32 = 0x0200_0000;

/// A file or a folder held open by the test without sharing anything: every other open of it
/// fails with a sharing violation until the value is dropped.
pub struct Locked {
    _handle: File,
}

/// Holds the file at `path` open, shared with nobody.
pub fn lock_file(path: &Path) -> Locked {
    lock(path, 0)
}

/// Holds the folder at `path` open, shared with nobody, so that it cannot be listed.
pub fn lock_folder(path: &Path) -> Locked {
    lock(path, OPEN_FOLDER)
}

fn lock(path: &Path, flags: u32) -> Locked {
    match OpenOptions::new()
        .read(true)
        .share_mode(0)
        .custom_flags(flags)
        .open(path)
    {
        Ok(handle) => Locked { _handle: handle },
        Err(error) => panic!("locking {} failed: {error}", path.display()),
    }
}
