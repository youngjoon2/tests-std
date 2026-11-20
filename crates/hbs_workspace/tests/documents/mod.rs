//! The calls of `Documents` that the skeleton answers with the stage stub (`hbs_workspace.md`
//! 2): open, edit, undo, redo, save and close. Each answers `NotInThisStage`, emits nothing
//! and leaves the service without a document.
//!
//! The implementation package S1-G3 replaces these tests with the behaviour tests of
//! `hbs_workspace.md` 9; this folder is the one of the test target it changes.

use gpui::{Entity, TestAppContext};
use hbs_text::{ByteRange, Patch};
use hbs_workspace::fixtures::{DOC_LF, FILE_NAMES, snapshot_lf};
use hbs_workspace::{
    CloseError, DocumentEvent, DocumentId, Documents, EditFailure, EditMerge, OpenError, SaveError,
};

use crate::support::{EventLog, Scratch, documents};

/// After a refused call: nothing emitted, even once the executor has run, and no document.
fn assert_untouched(documents: &Entity<Documents>, events: &EventLog, cx: &mut TestAppContext) {
    cx.run_until_parked();
    assert_eq!(events.take(), Vec::<DocumentEvent>::new());
    assert_eq!(
        documents.read_with(cx, |documents, _| documents.ids()),
        Vec::<DocumentId>::new()
    );
}

#[gpui::test]
fn open_is_not_in_this_stage(cx: &mut TestAppContext) {
    let scratch = Scratch::new("ws-open");
    let path = scratch.write(&FILE_NAMES, DOC_LF);
    let (documents, events) = documents(cx);
    let answer = documents.update(cx, |documents, cx| documents.open(&path, cx));
    assert_eq!(answer, Err(OpenError::NotInThisStage));
    assert_untouched(&documents, &events, cx);
    scratch.finish();
}

#[gpui::test]
fn edit_is_not_in_this_stage(cx: &mut TestAppContext) {
    let (documents, events) = documents(cx);
    let snapshot = snapshot_lf("uses supply main\n");
    let patches = [Patch {
        range: ByteRange { start: 0, end: 0 },
        text: "# ".to_owned(),
    }];
    let answer = documents.update(cx, |documents, cx| {
        documents.edit(
            snapshot.id,
            snapshot.revision,
            &patches,
            EditMerge::NewStep,
            cx,
        )
    });
    assert_eq!(answer, Err(EditFailure::NotInThisStage));
    assert_untouched(&documents, &events, cx);
}

#[gpui::test]
fn undo_is_not_in_this_stage(cx: &mut TestAppContext) {
    let (documents, events) = documents(cx);
    let id = snapshot_lf("uses supply main\n").id;
    let answer = documents.update(cx, |documents, cx| documents.undo(id, cx));
    assert_eq!(answer, Err(EditFailure::NotInThisStage));
    assert_untouched(&documents, &events, cx);
}

#[gpui::test]
fn redo_is_not_in_this_stage(cx: &mut TestAppContext) {
    let (documents, events) = documents(cx);
    let id = snapshot_lf("uses supply main\n").id;
    let answer = documents.update(cx, |documents, cx| documents.redo(id, cx));
    assert_eq!(answer, Err(EditFailure::NotInThisStage));
    assert_untouched(&documents, &events, cx);
}

#[gpui::test]
fn save_is_not_in_this_stage(cx: &mut TestAppContext) {
    let (documents, events) = documents(cx);
    let id = snapshot_lf("uses supply main\n").id;
    let answer = documents.update(cx, |documents, cx| documents.save(id, cx));
    assert_eq!(answer, Err(SaveError::NotInThisStage));
    assert_untouched(&documents, &events, cx);
}

#[gpui::test]
fn close_is_not_in_this_stage(cx: &mut TestAppContext) {
    let (documents, events) = documents(cx);
    let id = snapshot_lf("uses supply main\n").id;
    let answer = documents.update(cx, |documents, cx| documents.close(id, cx));
    assert_eq!(answer, Err(CloseError::NotInThisStage));
    assert_untouched(&documents, &events, cx);
}
