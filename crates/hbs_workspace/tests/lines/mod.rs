//! The lines of contract 27 row a2, part 1b of the contract: the id-keeping line move
//! (`hbs_workspace.md` 27.17) and the line-length limit of opening and reloading (27.18).
//! Package S2-G3b writes their bodies and the cases of 27.24 ("줄 옮기기", "줄 길이의 한도")
//! here.
//!
//! Until then this module holds the test that sees the stage stub (S2-CG decisions 9):
//! `move_lines` answers `EditFailure::NotInThisStage` and changes nothing.

use std::sync::Arc;

use gpui::TestAppContext;
use hbs_workspace::fixtures::{DOC_LF, FILE_NAMES};
use hbs_workspace::{DocumentEvent, EditFailure};

use crate::support::{Scratch, documents};

/// The stage stub: the call is refused with `NotInThisStage`, the snapshot is the same `Arc`
/// and no event comes.
#[gpui::test]
fn the_line_move_is_a_stage_stub(cx: &mut TestAppContext) {
    let scratch = Scratch::new("ws2b-move-stub");
    let path = scratch.write(&FILE_NAMES, DOC_LF);
    let (documents, events) = documents(cx);
    let opened = documents.update(cx, |documents, cx| documents.open(&path, cx));
    assert!(opened.is_ok(), "{opened:?}");
    cx.run_until_parked();
    let id = match events.take().as_slice() {
        [DocumentEvent::Opened { id, .. }] => *id,
        other => panic!("not opened: {other:?}"),
    };
    let Some(before) = documents.read_with(cx, |documents, _| documents.snapshot(id)) else {
        panic!("no snapshot");
    };
    let moved = documents.update(cx, |documents, cx| {
        documents.move_lines(id, before.revision, 0..1, 1, cx)
    });
    assert_eq!(moved, Err(EditFailure::NotInThisStage));
    cx.run_until_parked();
    assert_eq!(events.take(), Vec::<DocumentEvent>::new());
    let Some(after) = documents.read_with(cx, |documents, _| documents.snapshot(id)) else {
        panic!("no snapshot");
    };
    assert!(Arc::ptr_eq(&before, &after));
    scratch.finish();
}
