//! Closing (`hbs_workspace.md` 3.8): without asking and without saving, refused while a save
//! runs, possible again once it ended.

use std::sync::Arc;

use gpui::TestAppContext;
use hbs_workspace::fixtures::{DOC_LF, FILE_NAMES};
use hbs_workspace::{CloseError, DocumentEvent, DocumentId, EditMerge};

use super::{edit, open, read, snapshot};
use crate::support::{Scratch, documents};

#[gpui::test]
fn close_removes_the_document_and_drops_unsaved_edits(cx: &mut TestAppContext) {
    let scratch = Scratch::new("ws-close");
    let path = scratch.write(&FILE_NAMES, DOC_LF);
    let (documents, events) = documents(cx);
    let id = open(&documents, &events, &path, cx);
    assert!(edit(&documents, id, &[(0, 0, "# ")], EditMerge::NewStep, cx).dirty);
    events.take();

    let answer = documents.update(cx, |documents, cx| documents.close(id, cx));
    assert_eq!(answer, Ok(()));
    assert_eq!(events.take(), [DocumentEvent::Closed { id }]);
    assert_eq!(
        documents.read_with(cx, |documents, _| documents.ids()),
        Vec::<DocumentId>::new()
    );
    assert_eq!(
        documents.read_with(cx, |documents, _| documents.snapshot(id)),
        None
    );
    cx.run_until_parked();
    assert_eq!(read(&path), DOC_LF, "close does not save");
    assert_eq!(events.take(), Vec::<DocumentEvent>::new());
    scratch.finish();
}

#[gpui::test]
fn close_while_a_save_runs_is_refused_until_the_save_ended(cx: &mut TestAppContext) {
    let scratch = Scratch::new("ws-close-saving");
    let path = scratch.write(&FILE_NAMES, DOC_LF);
    let (documents, events) = documents(cx);
    let id = open(&documents, &events, &path, cx);
    let edited = edit(&documents, id, &[(0, 0, "# ")], EditMerge::NewStep, cx);
    events.take();

    let started = documents.update(cx, |documents, cx| documents.save(id, cx));
    assert_eq!(started, Ok(edited.revision));
    let saving = snapshot(&documents, id, cx);
    let refused = documents.update(cx, |documents, cx| documents.close(id, cx));
    assert_eq!(refused, Err(CloseError::Saving));
    assert!(Arc::ptr_eq(&saving, &snapshot(&documents, id, cx)));
    assert_eq!(
        documents.read_with(cx, |documents, _| documents.ids()),
        [id]
    );
    assert_eq!(events.take(), Vec::<DocumentEvent>::new());

    cx.run_until_parked();
    assert_eq!(
        events.take(),
        [DocumentEvent::Saved {
            id,
            revision: edited.revision
        }]
    );
    assert_eq!(read(&path), edited.text.as_bytes());
    let closed = documents.update(cx, |documents, cx| documents.close(id, cx));
    assert_eq!(closed, Ok(()));
    assert_eq!(events.take(), [DocumentEvent::Closed { id }]);
    scratch.finish();
}
