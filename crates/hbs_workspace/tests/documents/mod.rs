//! The behaviour of `Documents` (`hbs_workspace.md` 3 and 9): open, edit, undo, redo, save
//! and close, tested on real files in scratch folders whose paths hold Hangul and spaces
//! (`FILE_NAMES`, WU-4). File work runs when a test parks the executor
//! (`run_until_parked`), so a test sees exactly what happened before and after it.
//!
//! The helpers here use public API only and panic with the reason when a step does not go
//! the way the test needs.

mod cases;
mod close;
mod edit;
mod open;
mod save;

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use gpui::{Entity, TestAppContext};
use hbs_text::{ByteRange, Patch};
use hbs_workspace::{
    ChangeSpan, DocumentEvent, DocumentId, DocumentSnapshot, Documents, EditMerge, OpenRequest,
};

use crate::support::EventLog;

/// The patches of one call from `(start, end, text)`.
pub fn patches(list: &[(usize, usize, &str)]) -> Vec<Patch> {
    list.iter()
        .map(|&(start, end, text)| Patch {
            range: ByteRange { start, end },
            text: text.to_owned(),
        })
        .collect()
}

/// A span from two `(start, end)` pairs.
pub fn span(old: (usize, usize), new: (usize, usize)) -> ChangeSpan {
    ChangeSpan {
        old: ByteRange {
            start: old.0,
            end: old.1,
        },
        new: ByteRange {
            start: new.0,
            end: new.1,
        },
    }
}

/// Asks to open `path` and returns the request number; panics when the call refuses.
pub fn request_open(
    documents: &Entity<Documents>,
    path: &Path,
    cx: &mut TestAppContext,
) -> OpenRequest {
    match documents.update(cx, |documents, cx| documents.open(path, cx)) {
        Ok(request) => request,
        Err(error) => panic!("open of {} refused: {error:?}", path.display()),
    }
}

/// Opens `path`, parks the executor and returns the id of the one `Opened` event, which must
/// answer the request. No other event may come.
pub fn open(
    documents: &Entity<Documents>,
    events: &EventLog,
    path: &Path,
    cx: &mut TestAppContext,
) -> DocumentId {
    let request = request_open(documents, path, cx);
    cx.run_until_parked();
    match events.take().as_slice() {
        [
            DocumentEvent::Opened {
                request: answered,
                id,
            },
        ] if *answered == request => *id,
        [DocumentEvent::OpenFailed { error, .. }] => {
            panic!("open of {} failed: {error:?}", path.display())
        }
        other => panic!("open of {}: unexpected events {other:?}", path.display()),
    }
}

/// The current snapshot of an open document.
pub fn snapshot(
    documents: &Entity<Documents>,
    id: DocumentId,
    cx: &mut TestAppContext,
) -> Arc<DocumentSnapshot> {
    match documents.read_with(cx, |documents, _| documents.snapshot(id)) {
        Some(snapshot) => snapshot,
        None => panic!("{id:?} is not open"),
    }
}

/// Edits the document at its current revision; panics when the edit fails.
pub fn edit(
    documents: &Entity<Documents>,
    id: DocumentId,
    list: &[(usize, usize, &str)],
    merge: EditMerge,
    cx: &mut TestAppContext,
) -> Arc<DocumentSnapshot> {
    let base = snapshot(documents, id, cx).revision;
    let patches = patches(list);
    match documents.update(cx, |documents, cx| {
        documents.edit(id, base, &patches, merge, cx)
    }) {
        Ok(snapshot) => snapshot,
        Err(error) => panic!("edit {list:?} failed: {error:?}"),
    }
}

/// Undoes one step; panics when the undo fails.
pub fn undo(
    documents: &Entity<Documents>,
    id: DocumentId,
    cx: &mut TestAppContext,
) -> Arc<DocumentSnapshot> {
    match documents.update(cx, |documents, cx| documents.undo(id, cx)) {
        Ok(snapshot) => snapshot,
        Err(error) => panic!("undo failed: {error:?}"),
    }
}

/// Redoes one step; panics when the redo fails.
pub fn redo(
    documents: &Entity<Documents>,
    id: DocumentId,
    cx: &mut TestAppContext,
) -> Arc<DocumentSnapshot> {
    match documents.update(cx, |documents, cx| documents.redo(id, cx)) {
        Ok(snapshot) => snapshot,
        Err(error) => panic!("redo failed: {error:?}"),
    }
}

/// Starts a save, checks that the start emitted nothing, parks the executor and returns the
/// one event that ended the save, which must name the document and the revision the call
/// answered.
pub fn save(
    documents: &Entity<Documents>,
    events: &EventLog,
    id: DocumentId,
    cx: &mut TestAppContext,
) -> DocumentEvent {
    let revision = match documents.update(cx, |documents, cx| documents.save(id, cx)) {
        Ok(revision) => revision,
        Err(error) => panic!("save refused: {error:?}"),
    };
    assert_eq!(
        events.take(),
        Vec::<DocumentEvent>::new(),
        "a save start emits nothing"
    );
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
        } => {
            assert_eq!(
                (*saved, *written),
                (id, revision),
                "the event names the save"
            );
        }
        other => panic!("not the end of a save: {other:?}"),
    }
    event
}

/// The snapshots of a list of `Changed` events of document `id`, in order.
pub fn changed(events: Vec<DocumentEvent>, id: DocumentId) -> Vec<Arc<DocumentSnapshot>> {
    events
        .into_iter()
        .map(|event| match event {
            DocumentEvent::Changed {
                id: changed,
                snapshot,
            } if changed == id => snapshot,
            other => panic!("not a change of {id:?}: {other:?}"),
        })
        .collect()
}

/// The bytes of the file at `path`.
pub fn read(path: &Path) -> Vec<u8> {
    match fs::read(path) {
        Ok(bytes) => bytes,
        Err(error) => panic!("reading {} failed: {error}", path.display()),
    }
}

/// The folder that holds `path`.
pub fn folder(path: &Path) -> PathBuf {
    match path.parent() {
        Some(folder) => folder.to_path_buf(),
        None => panic!("{} has no folder", path.display()),
    }
}
