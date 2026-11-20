//! Editing, undo and redo (`hbs_workspace.md` 3.3 to 3.6, 3.10, 3.11): refused calls change
//! nothing, `WithPrevious` joins only the newest edit step, `dirty` compares bytes, and
//! snapshots and events say what happened.

use std::sync::Arc;

use gpui::{Entity, TestAppContext};
use hbs_text::{ByteRange, EditError};
use hbs_workspace::fixtures::{DOC_LF, FILE_NAMES, snapshot_lf};
use hbs_workspace::{
    ChangeCause, CloseError, DocumentEvent, DocumentId, DocumentSnapshot, Documents, EditFailure,
    EditMerge, SaveError,
};

use super::{changed, edit, open, patches, redo, save, snapshot, span, undo};
use crate::support::{EventLog, Scratch, documents};

/// A scratch folder with `DOC_LF` in it, and a service that opened it.
fn opened(
    prefix: &str,
    cx: &mut TestAppContext,
) -> (Scratch, Entity<Documents>, EventLog, DocumentId) {
    let scratch = Scratch::new(prefix);
    let path = scratch.write(&FILE_NAMES, DOC_LF);
    let (documents, events) = documents(cx);
    let id = open(&documents, &events, &path, cx);
    (scratch, documents, events, id)
}

/// After a refused or empty call: the snapshot is the same `Arc` and no event came.
fn assert_unchanged(
    documents: &Entity<Documents>,
    events: &EventLog,
    id: DocumentId,
    before: &Arc<DocumentSnapshot>,
    cx: &mut TestAppContext,
) {
    assert!(Arc::ptr_eq(&snapshot(documents, id, cx), before));
    assert_eq!(events.take(), Vec::<DocumentEvent>::new());
}

/// The text of a snapshot.
fn text(snapshot: &DocumentSnapshot) -> &str {
    snapshot.text.as_str()
}

/// `uses supply main` becomes `uses supply psu`: one edit of `DOC_LF` for the tests that need
/// one.
const MAIN_TO_PSU: &[(usize, usize, &str)] = &[(12, 16, "psu")];

#[gpui::test]
fn an_edit_for_an_older_revision_is_stale_and_changes_nothing(cx: &mut TestAppContext) {
    let (scratch, documents, events, id) = opened("ws-stale", cx);
    let first = snapshot(&documents, id, cx);
    let edited = edit(&documents, id, MAIN_TO_PSU, EditMerge::NewStep, cx);
    events.take();

    let stale = patches(&[(0, 0, "# ")]);
    let answer = documents.update(cx, |documents, cx| {
        documents.edit(id, first.revision, &stale, EditMerge::NewStep, cx)
    });
    assert_eq!(
        answer,
        Err(EditFailure::StaleBase {
            base: first.revision,
            current: edited.revision,
        })
    );
    assert_unchanged(&documents, &events, id, &edited, cx);
    scratch.finish();
}

/// Every call names its document; an id that no open document has is refused, also the id of
/// a closed document and the id of the fixture snapshot that no service holds.
#[gpui::test]
fn every_call_refuses_an_unknown_document(cx: &mut TestAppContext) {
    let (scratch, documents, events, open_id) = opened("ws-unknown", cx);
    let second = scratch.write(&[FILE_NAMES[0], "둘째 문서.hbt"], DOC_LF);
    let closed = open(&documents, &events, &second, cx);
    let answer = documents.update(cx, |documents, cx| documents.close(closed, cx));
    assert_eq!(answer, Ok(()));
    events.take();
    let kept = snapshot(&documents, open_id, cx);
    let base = kept.revision;

    for id in [closed, snapshot_lf("uses supply main\n").id] {
        assert_ne!(id, open_id);
        let list = patches(MAIN_TO_PSU);
        let edited = documents.update(cx, |documents, cx| {
            documents.edit(id, base, &list, EditMerge::NewStep, cx)
        });
        assert_eq!(edited, Err(EditFailure::UnknownDocument));
        let undone = documents.update(cx, |documents, cx| documents.undo(id, cx));
        assert_eq!(undone, Err(EditFailure::UnknownDocument));
        let redone = documents.update(cx, |documents, cx| documents.redo(id, cx));
        assert_eq!(redone, Err(EditFailure::UnknownDocument));
        let saved = documents.update(cx, |documents, cx| documents.save(id, cx));
        assert_eq!(saved, Err(SaveError::UnknownDocument));
        let closed = documents.update(cx, |documents, cx| documents.close(id, cx));
        assert_eq!(closed, Err(CloseError::UnknownDocument));
        assert_eq!(
            documents.read_with(cx, |documents, _| documents.snapshot(id)),
            None
        );
    }
    cx.run_until_parked();
    assert_unchanged(&documents, &events, open_id, &kept, cx);
    scratch.finish();
}

/// Patches the text core refuses are `Text` with its error, and the call changes nothing:
/// not the snapshot, not the history, and not the merge condition.
#[gpui::test]
fn patches_the_text_core_refuses_change_nothing(cx: &mut TestAppContext) {
    let (scratch, documents, events, id) = opened("ws-refused", cx);
    let edited = edit(&documents, id, MAIN_TO_PSU, EditMerge::NewStep, cx);
    events.take();
    let length = edited.text.as_bytes().len();
    // 31 is inside the three bytes of `켜`, which the edit moved to 29..32.
    let refused = [
        (
            vec![(length, length + 1, "x")],
            EditError::InvalidRange(ByteRange {
                start: length,
                end: length + 1,
            }),
        ),
        (
            vec![(31, 31, "x")],
            EditError::InvalidRange(ByteRange { start: 31, end: 31 }),
        ),
        (
            vec![(0, 4, "x"), (2, 6, "y")],
            EditError::Overlap {
                first: ByteRange { start: 0, end: 4 },
                second: ByteRange { start: 2, end: 6 },
            },
        ),
    ];
    for (list, error) in refused {
        let list = patches(&list);
        let answer = documents.update(cx, |documents, cx| {
            documents.edit(id, edited.revision, &list, EditMerge::WithPrevious, cx)
        });
        assert_eq!(answer, Err(EditFailure::Text(error)));
        assert_unchanged(&documents, &events, id, &edited, cx);
    }

    // The merge condition survived the refusals: this joins the first edit's step.
    let joined = edit(&documents, id, &[(0, 0, "# ")], EditMerge::WithPrevious, cx);
    assert!(text(&joined).starts_with("# uses supply psu\n"));
    let undone = undo(&documents, id, cx);
    assert_eq!(undone.text.as_bytes(), DOC_LF);
    assert!(!undone.can_undo);
    scratch.finish();
}

/// A call that changes no byte (an empty list, a text replaced by itself) returns the current
/// snapshot, emits nothing and leaves revision and history alone.
#[gpui::test]
fn an_edit_that_changes_no_byte_returns_the_snapshot_and_emits_nothing(cx: &mut TestAppContext) {
    let (scratch, documents, events, id) = opened("ws-same", cx);
    let before = snapshot(&documents, id, cx);
    for list in [Vec::new(), vec![(12, 16, "main")], vec![(0, 0, "")]] {
        let list = patches(&list);
        for merge in [EditMerge::NewStep, EditMerge::WithPrevious] {
            let answer = documents.update(cx, |documents, cx| {
                documents.edit(id, before.revision, &list, merge, cx)
            });
            match answer {
                Ok(returned) => assert!(Arc::ptr_eq(&returned, &before)),
                Err(error) => panic!("{error:?}"),
            }
            assert_unchanged(&documents, &events, id, &before, cx);
        }
    }
    let answer = documents.update(cx, |documents, cx| documents.undo(id, cx));
    assert_eq!(answer, Err(EditFailure::NothingToUndo));
    scratch.finish();
}

#[gpui::test]
fn undo_and_redo_without_a_step_are_refused_and_change_nothing(cx: &mut TestAppContext) {
    let (scratch, documents, events, id) = opened("ws-nothing", cx);
    let before = snapshot(&documents, id, cx);
    let undone = documents.update(cx, |documents, cx| documents.undo(id, cx));
    assert_eq!(undone, Err(EditFailure::NothingToUndo));
    assert_unchanged(&documents, &events, id, &before, cx);
    let redone = documents.update(cx, |documents, cx| documents.redo(id, cx));
    assert_eq!(redone, Err(EditFailure::NothingToRedo));
    assert_unchanged(&documents, &events, id, &before, cx);

    edit(&documents, id, MAIN_TO_PSU, EditMerge::NewStep, cx);
    let edited = snapshot(&documents, id, cx);
    events.take();
    let redone = documents.update(cx, |documents, cx| documents.redo(id, cx));
    assert_eq!(redone, Err(EditFailure::NothingToRedo));
    assert_unchanged(&documents, &events, id, &edited, cx);
    scratch.finish();
}

/// GD-11: `WithPrevious` joins the newest step when it is an edit; `NewStep` never joins.
#[gpui::test]
fn with_previous_joins_the_newest_edit_step(cx: &mut TestAppContext) {
    let (scratch, documents, events, id) = opened("ws-join", cx);
    // The first edit has no step to join: it is a step of its own.
    let first = edit(&documents, id, &[(0, 0, "a")], EditMerge::WithPrevious, cx);
    assert!(first.can_undo);
    edit(&documents, id, &[(1, 1, "b")], EditMerge::WithPrevious, cx);
    let joined = edit(&documents, id, &[(2, 2, "c")], EditMerge::WithPrevious, cx);
    assert!(text(&joined).starts_with("abcuses"));
    let separate = edit(&documents, id, &[(3, 3, "d")], EditMerge::NewStep, cx);
    assert!(text(&separate).starts_with("abcduses"));
    events.take();

    assert!(text(&undo(&documents, id, cx)).starts_with("abcuses"));
    let undone = undo(&documents, id, cx);
    assert_eq!(
        undone.text.as_bytes(),
        DOC_LF,
        "one undo takes the joined run"
    );
    assert!(!undone.can_undo);
    scratch.finish();
}

/// After an undo, a redo or the start of a save, `WithPrevious` starts a new step.
#[gpui::test]
fn undo_redo_and_a_save_start_end_the_run_that_with_previous_joins(cx: &mut TestAppContext) {
    let (scratch, documents, events, id) = opened("ws-break", cx);

    // After undo: the next edit does not join the step before the undone one.
    edit(&documents, id, &[(0, 0, "a")], EditMerge::NewStep, cx);
    edit(&documents, id, &[(1, 1, "b")], EditMerge::NewStep, cx);
    undo(&documents, id, cx);
    edit(&documents, id, &[(1, 1, "c")], EditMerge::WithPrevious, cx);
    assert!(text(&undo(&documents, id, cx)).starts_with("auses"));

    // After redo: the next edit does not join the redone step.
    let redone = redo(&documents, id, cx);
    assert!(text(&redone).starts_with("acuses"));
    edit(&documents, id, &[(2, 2, "d")], EditMerge::WithPrevious, cx);
    assert!(text(&undo(&documents, id, cx)).starts_with("acuses"));

    // After a save start: the next edit does not join the step before the save.
    edit(&documents, id, &[(2, 2, "e")], EditMerge::NewStep, cx);
    events.take();
    assert!(matches!(
        save(&documents, &events, id, cx),
        DocumentEvent::Saved { .. }
    ));
    edit(&documents, id, &[(3, 3, "f")], EditMerge::WithPrevious, cx);
    let undone = undo(&documents, id, cx);
    assert!(text(&undone).starts_with("aceuses"));
    assert!(!undone.dirty, "back at the saved bytes");
    scratch.finish();
}

/// GD-13: `dirty` compares bytes with the bytes read, not revisions.
#[gpui::test]
fn dirty_compares_the_bytes_with_the_bytes_read(cx: &mut TestAppContext) {
    let (scratch, documents, _events, id) = opened("ws-dirty", cx);
    let typed = edit(&documents, id, &[(0, 0, "x")], EditMerge::NewStep, cx);
    assert!(typed.dirty);
    // Deleting the typed byte by hand gives the bytes read back: clean, with history.
    let deleted = edit(&documents, id, &[(0, 1, "")], EditMerge::NewStep, cx);
    assert!(!deleted.dirty);
    assert!(deleted.can_undo);
    assert_ne!(deleted.revision, typed.revision);
    assert!(undo(&documents, id, cx).dirty);
    assert!(!undo(&documents, id, cx).dirty);
    scratch.finish();
}

/// 3.10: a snapshot never changes; `snapshot(id)` answers the same `Arc` until the document
/// changes; the snapshot an edit returns is the one in its event and the current one. A save
/// start and end give new snapshots with the same revision, sharing the text.
#[gpui::test]
fn snapshots_are_immutable_and_shared_until_the_document_changes(cx: &mut TestAppContext) {
    let (scratch, documents, events, id) = opened("ws-arc", cx);
    let first = snapshot(&documents, id, cx);
    assert!(Arc::ptr_eq(&first, &snapshot(&documents, id, cx)));

    let edited = edit(&documents, id, MAIN_TO_PSU, EditMerge::NewStep, cx);
    assert!(Arc::ptr_eq(&edited, &snapshot(&documents, id, cx)));
    let reported = changed(events.take(), id);
    assert_eq!(reported.len(), 1);
    assert!(Arc::ptr_eq(&reported[0], &edited));
    assert_eq!(
        first.text.as_bytes(),
        DOC_LF,
        "the old snapshot is unchanged"
    );
    assert!(!first.dirty && first.last_change.is_none());

    let answer = documents.update(cx, |documents, cx| documents.save(id, cx));
    assert_eq!(answer, Ok(edited.revision));
    let saving = snapshot(&documents, id, cx);
    assert!(!Arc::ptr_eq(&saving, &edited));
    assert!(Arc::ptr_eq(&saving.text, &edited.text));
    assert_eq!(saving.revision, edited.revision);
    assert_eq!(saving.saving, Some(edited.revision));
    assert_eq!(saving.last_change, edited.last_change);
    assert!(Arc::ptr_eq(&saving, &snapshot(&documents, id, cx)));
    assert_eq!(
        edited.saving, None,
        "the snapshot before the save is unchanged"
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
    let saved = snapshot(&documents, id, cx);
    assert!(!Arc::ptr_eq(&saved, &saving));
    assert!(Arc::ptr_eq(&saved.text, &edited.text));
    assert_eq!(
        (saved.revision, saved.saving, saved.dirty),
        (edited.revision, None, false)
    );
    assert_eq!(
        saving.saving,
        Some(edited.revision),
        "the saving snapshot is unchanged"
    );
    scratch.finish();
}

/// The span of an edit runs from the first patch to the last by position, also when the
/// patches are given last first, and also over the unchanged bytes between them.
#[gpui::test]
fn an_edit_span_runs_from_the_first_patch_to_the_last_by_position(cx: &mut TestAppContext) {
    let (scratch, documents, _events, id) = opened("ws-span", cx);
    let edited = edit(
        &documents,
        id,
        &[(87, 91, "psu"), (12, 16, "psu")],
        EditMerge::NewStep,
        cx,
    );
    let change = match edited.last_change {
        Some(change) => change,
        None => panic!("no change"),
    };
    assert_eq!(change.cause, ChangeCause::Edit);
    assert_eq!(change.span, span((12, 91), (12, 89)));
    scratch.finish();
}

/// 3.11: per document `Opened` comes first, `Changed` in revision order, each naming the
/// revision before it, and `Closed` last.
#[gpui::test]
fn the_events_of_a_document_come_in_order(cx: &mut TestAppContext) {
    let scratch = Scratch::new("ws-events");
    let path = scratch.write(&FILE_NAMES, DOC_LF);
    let (documents, events) = documents(cx);
    let id = open(&documents, &events, &path, cx);
    let opened = snapshot(&documents, id, cx);
    edit(&documents, id, &[(0, 0, "a")], EditMerge::NewStep, cx);
    edit(&documents, id, &[(1, 1, "b")], EditMerge::WithPrevious, cx);
    undo(&documents, id, cx);
    redo(&documents, id, cx);
    let changes = changed(events.take(), id);
    let causes: Vec<ChangeCause> = changes
        .iter()
        .filter_map(|snapshot| snapshot.last_change.map(|change| change.cause))
        .collect();
    assert_eq!(
        causes,
        [
            ChangeCause::Edit,
            ChangeCause::Edit,
            ChangeCause::Undo,
            ChangeCause::Redo
        ]
    );
    let mut previous = opened.revision;
    for snapshot in &changes {
        let Some(change) = snapshot.last_change else {
            panic!("a change without last_change");
        };
        assert_eq!((change.before, change.after), (previous, snapshot.revision));
        assert!(snapshot.revision > previous);
        previous = snapshot.revision;
    }

    let saved = save(&documents, &events, id, cx);
    assert_eq!(
        saved,
        DocumentEvent::Saved {
            id,
            revision: previous
        }
    );
    let answer = documents.update(cx, |documents, cx| documents.close(id, cx));
    assert_eq!(answer, Ok(()));
    assert_eq!(events.take(), [DocumentEvent::Closed { id }]);
    cx.run_until_parked();
    assert_eq!(events.take(), Vec::<DocumentEvent>::new());
    scratch.finish();
}
