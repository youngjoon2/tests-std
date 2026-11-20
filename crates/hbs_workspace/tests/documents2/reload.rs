//! Reading a document again (`hbs_workspace.md` 27.3 item 4): the bytes of the file as one
//! history step with cause `Reload` that undo takes back, `Changed` then `Reloaded`, not
//! dirty; bytes equal to the text make no step and only `Reloaded`; refused while saving and
//! for an unknown document; a failed read (no file, over the size limit, not UTF-8) changes
//! nothing; the bytes stay exact (BOM, CRLF, mixed line ends, no final line break).

use std::fs;
use std::sync::Arc;

use gpui::TestAppContext;
use hbs_workspace::fixtures::{
    DOC_CRLF_BOM, DOC_LF, DOC_MIXED_NO_FINAL_NEWLINE, DOC_ODDITIES, FILE_NAMES, NOT_UTF8,
    NOT_UTF8_ERROR,
};
use hbs_workspace::{
    ChangeCause, DOCUMENT_MAX_BYTES, DocumentEvent, DocumentSnapshot, EditMerge, IoFailure,
    OpenError, ReloadError,
};

use super::reload;
use crate::documents::{edit, open, read, redo, save, snapshot, undo};
use crate::support::{Scratch, documents};

/// The snapshot of the one `Changed` of document `id` and the `Reloaded` after it.
fn changed_then_reloaded(
    events: Vec<DocumentEvent>,
    id: hbs_workspace::DocumentId,
) -> Arc<DocumentSnapshot> {
    match events.as_slice() {
        [
            DocumentEvent::Changed {
                id: changed,
                snapshot,
            },
            DocumentEvent::Reloaded { id: reloaded },
        ] if *changed == id && *reloaded == id => Arc::clone(snapshot),
        other => panic!("not one change and a reload: {other:?}"),
    }
}

/// The change span turns the old text into the new one: the bytes outside it are equal, and
/// `old` of the old text became `new` of the new text.
fn assert_span_turns(before: &[u8], after: &DocumentSnapshot) {
    let Some(change) = after.last_change else {
        panic!("no change: {after:?}");
    };
    let (old, new) = (change.span.old, change.span.new);
    let text = after.text.as_bytes();
    assert_eq!(old.start, new.start);
    assert_eq!(before[..old.start], text[..new.start]);
    assert_eq!(before[old.end..], text[new.end..]);
}

/// The file changed on disk; the reload makes the buffer exactly its bytes as one history
/// step: `Changed` with cause `Reload` from the revision before, then `Reloaded`, not dirty.
/// Undo brings the text from before back (dirty, since the file holds the reloaded bytes),
/// redo the reloaded one again.
#[gpui::test]
fn a_reload_is_one_history_step_that_undo_takes_back(cx: &mut TestAppContext) {
    let scratch = Scratch::new("ws2-reload");
    let path = scratch.write(&FILE_NAMES, DOC_LF);
    let (documents, events) = documents(cx);
    let id = open(&documents, &events, &path, cx);
    let edited = edit(&documents, id, &[(0, 0, "# ")], EditMerge::NewStep, cx);
    events.take();
    fs::write(&path, DOC_MIXED_NO_FINAL_NEWLINE).unwrap();

    let reloaded = changed_then_reloaded(reload(&documents, &events, id, cx), id);
    assert_eq!(reloaded.text.as_bytes(), DOC_MIXED_NO_FINAL_NEWLINE);
    assert!(!reloaded.dirty);
    assert!(reloaded.can_undo);
    let change = reloaded.last_change.unwrap();
    assert_eq!(change.cause, ChangeCause::Reload);
    assert_eq!(change.before, edited.revision);
    assert_eq!(change.after, reloaded.revision);
    assert_span_turns(edited.text.as_bytes(), &reloaded);
    assert!(Arc::ptr_eq(&reloaded, &snapshot(&documents, id, cx)));

    // An edit right after the reload is a step of its own, not joined with the reload.
    let typed = edit(&documents, id, &[(0, 0, "x")], EditMerge::WithPrevious, cx);
    assert!(typed.dirty);
    let undone = undo(&documents, id, cx);
    assert_eq!(undone.text.as_bytes(), DOC_MIXED_NO_FINAL_NEWLINE);
    assert!(!undone.dirty);

    let back = undo(&documents, id, cx);
    assert_eq!(back.text.as_bytes(), edited.text.as_bytes());
    assert!(back.dirty, "the file holds the reloaded bytes");
    let again = redo(&documents, id, cx);
    assert_eq!(again.text.as_bytes(), DOC_MIXED_NO_FINAL_NEWLINE);
    assert!(!again.dirty);
    events.take();
    assert_eq!(
        read(&path),
        DOC_MIXED_NO_FINAL_NEWLINE,
        "a reload writes nothing"
    );
    scratch.finish();
}

/// Bytes equal to the text make no history step and no `Changed`: only `Reloaded`, with the
/// document no longer dirty when it was. With nothing to change the snapshot stays the same
/// `Arc`. A reload is not a save: no `Saved` comes.
#[gpui::test]
fn a_reload_of_the_same_bytes_makes_no_history_step(cx: &mut TestAppContext) {
    let scratch = Scratch::new("ws2-reload-same");
    let path = scratch.write(&FILE_NAMES, DOC_LF);
    let (documents, events) = documents(cx);
    let id = open(&documents, &events, &path, cx);
    let unchanged = snapshot(&documents, id, cx);
    assert_eq!(
        reload(&documents, &events, id, cx),
        [DocumentEvent::Reloaded { id }]
    );
    assert!(Arc::ptr_eq(&unchanged, &snapshot(&documents, id, cx)));

    let edited = edit(&documents, id, &[(0, 0, "# ")], EditMerge::NewStep, cx);
    events.take();
    assert!(edited.dirty);
    // Another program wrote what the document holds.
    fs::write(&path, edited.text.as_bytes()).unwrap();
    assert_eq!(
        reload(&documents, &events, id, cx),
        [DocumentEvent::Reloaded { id }]
    );
    let after = snapshot(&documents, id, cx);
    assert!(!after.dirty);
    assert_eq!(after.revision, edited.revision);
    assert_eq!(after.last_change, edited.last_change);
    assert!(after.can_undo);
    // The reloaded bytes are what the next save compares with.
    edit(&documents, id, &[(0, 0, "# ")], EditMerge::NewStep, cx);
    events.take();
    assert!(matches!(
        save(&documents, &events, id, cx),
        DocumentEvent::Saved { .. }
    ));
    scratch.finish();
}

/// A reload while a save of the document runs is `Saving`; an unknown document is
/// `UnknownDocument`. Neither starts anything.
#[gpui::test]
fn a_reload_while_saving_or_of_an_unknown_document_is_refused(cx: &mut TestAppContext) {
    let scratch = Scratch::new("ws2-reload-refused");
    let path = scratch.write(&FILE_NAMES, DOC_LF);
    let other = scratch.write(&[FILE_NAMES[0], "다른 문서.hbt"], DOC_CRLF_BOM);
    let (documents, events) = documents(cx);
    let id = open(&documents, &events, &path, cx);
    let closed = open(&documents, &events, &other, cx);
    documents
        .update(cx, |documents, cx| documents.close(closed, cx))
        .unwrap();
    edit(&documents, id, &[(0, 0, "# ")], EditMerge::NewStep, cx);
    events.take();

    let started = documents.update(cx, |documents, cx| documents.save(id, cx));
    assert!(started.is_ok());
    let refused = documents.update(cx, |documents, cx| documents.reload(id, cx));
    assert_eq!(refused, Err(ReloadError::Saving));
    let unknown = documents.update(cx, |documents, cx| documents.reload(closed, cx));
    assert_eq!(unknown, Err(ReloadError::UnknownDocument));
    cx.run_until_parked();
    assert!(matches!(
        events.take().as_slice(),
        [DocumentEvent::Saved { .. }]
    ));
    scratch.finish();
}

/// A read that fails as an open fails (no file, a file over `DOCUMENT_MAX_BYTES`, bytes that
/// are not UTF-8) is `ReloadFailed` with that error, and the document stays as it was: the
/// same snapshot, still dirty.
#[gpui::test]
fn a_failed_reload_changes_nothing(cx: &mut TestAppContext) {
    let scratch = Scratch::new("ws2-reload-failed");
    let path = scratch.write(&FILE_NAMES, DOC_LF);
    let (documents, events) = documents(cx);
    let id = open(&documents, &events, &path, cx);
    edit(&documents, id, &[(0, 0, "# ")], EditMerge::NewStep, cx);
    events.take();
    let before = snapshot(&documents, id, cx);

    fs::remove_file(&path).unwrap();
    match reload(&documents, &events, id, cx).as_slice() {
        [
            DocumentEvent::ReloadFailed {
                id: failed,
                error: OpenError::Io(IoFailure { kind, .. }),
            },
        ] if *failed == id => assert_eq!(*kind, std::io::ErrorKind::NotFound),
        other => panic!("not a failed reload: {other:?}"),
    }

    // `DOCUMENT_MAX_BYTES + 1` bytes, described by their length.
    let over = vec![b'a'; DOCUMENT_MAX_BYTES as usize + 1];
    fs::write(&path, &over).unwrap();
    assert_eq!(
        reload(&documents, &events, id, cx),
        [DocumentEvent::ReloadFailed {
            id,
            error: OpenError::TooLarge {
                bytes: DOCUMENT_MAX_BYTES + 1,
                limit: DOCUMENT_MAX_BYTES
            }
        }]
    );

    fs::write(&path, NOT_UTF8).unwrap();
    assert_eq!(
        reload(&documents, &events, id, cx),
        [DocumentEvent::ReloadFailed {
            id,
            error: NOT_UTF8_ERROR
        }]
    );
    let after = snapshot(&documents, id, cx);
    assert!(Arc::ptr_eq(&before, &after));
    assert!(after.dirty);
    scratch.finish();
}

/// The reloaded bytes are the file's exactly, whatever they hold (a byte order mark, CRLF,
/// mixed line ends, no final line break, the odd lines of TS-3), and saving without an edit
/// writes the same bytes back.
#[gpui::test]
fn a_reload_keeps_the_bytes_exactly(cx: &mut TestAppContext) {
    let scratch = Scratch::new("ws2-reload-bytes");
    let path = scratch.write(&FILE_NAMES, DOC_LF);
    let (documents, events) = documents(cx);
    let id = open(&documents, &events, &path, cx);

    for bytes in [
        DOC_CRLF_BOM,
        DOC_MIXED_NO_FINAL_NEWLINE,
        DOC_ODDITIES,
        DOC_LF,
    ] {
        fs::write(&path, bytes).unwrap();
        let reloaded = changed_then_reloaded(reload(&documents, &events, id, cx), id);
        assert_eq!(reloaded.text.as_bytes(), bytes);
        assert!(!reloaded.dirty);
        assert!(matches!(
            save(&documents, &events, id, cx),
            DocumentEvent::Saved { .. }
        ));
        assert_eq!(read(&path), bytes);
    }
    scratch.finish();
}

/// A save that starts while a reload reads may write after the read: the read may then be the
/// file before that write. The reload does not place such a read; it reads again once the save
/// has ended, so it ends with the bytes the save wrote, and the document holds the edit.
#[gpui::test]
fn a_reload_does_not_place_a_read_older_than_a_write(cx: &mut TestAppContext) {
    let scratch = Scratch::new("ws2-reload-write");
    let path = scratch.write(&FILE_NAMES, DOC_LF);
    let (documents, events) = documents(cx);
    let id = open(&documents, &events, &path, cx);
    let edited = edit(&documents, id, &[(0, 0, "# ")], EditMerge::NewStep, cx);
    events.take();

    let reloading = documents.update(cx, |documents, cx| documents.reload(id, cx));
    assert_eq!(reloading, Ok(()));
    let saving = documents.update(cx, |documents, cx| documents.save(id, cx));
    assert_eq!(saving, Ok(edited.revision));
    cx.run_until_parked();

    assert_eq!(
        events.take(),
        [
            DocumentEvent::Saved {
                id,
                revision: edited.revision
            },
            DocumentEvent::Reloaded { id }
        ]
    );
    assert_eq!(read(&path), edited.text.as_bytes());
    let after = snapshot(&documents, id, cx);
    assert_eq!(after.text.as_bytes(), edited.text.as_bytes());
    assert_eq!(after.revision, edited.revision);
    assert!(!after.dirty);
    scratch.finish();
}

/// A document closed while its reload reads gets no answer after `Closed`.
#[gpui::test]
fn a_document_closed_while_it_reloads_gets_no_later_answer(cx: &mut TestAppContext) {
    let scratch = Scratch::new("ws2-reload-closed");
    let path = scratch.write(&FILE_NAMES, DOC_LF);
    let (documents, events) = documents(cx);
    let id = open(&documents, &events, &path, cx);
    fs::write(&path, DOC_CRLF_BOM).unwrap();

    let reloading = documents.update(cx, |documents, cx| documents.reload(id, cx));
    assert_eq!(reloading, Ok(()));
    documents
        .update(cx, |documents, cx| documents.close(id, cx))
        .unwrap();
    cx.run_until_parked();
    assert_eq!(events.take(), [DocumentEvent::Closed { id }]);
    scratch.finish();
}
