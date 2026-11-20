//! `TextBuffer`: what a new buffer holds, the four edit calls moving it, and snapshots (4.5).

use std::sync::Arc;

use hbs_text::fixtures::document_lf;
use hbs_text::{ByteRange, HISTORY_BYTES, HISTORY_LIMIT, Patch, TextBuffer};

#[test]
fn a_new_buffer_holds_its_document_with_its_ids_and_no_history() {
    let document = document_lf("a\nb\n");
    let buffer = TextBuffer::new(document.clone());
    // Document equality covers the bytes, the lines and their ids.
    assert_eq!(*buffer.snapshot(), document);
    assert!(!buffer.can_undo());
    assert!(!buffer.can_redo());
}

#[test]
fn snapshots_of_one_state_are_one_shared_document() {
    let buffer = TextBuffer::new(document_lf("a\n"));
    assert!(Arc::ptr_eq(&buffer.snapshot(), &buffer.snapshot()));
}

#[test]
fn the_history_limits_are_the_contract_values() {
    assert_eq!(HISTORY_LIMIT, 200);
    assert_eq!(HISTORY_BYTES, 67_108_864);
}

fn patch(start: usize, end: usize, text: &str) -> Patch {
    Patch {
        range: ByteRange { start, end },
        text: text.to_owned(),
    }
}

/// Each edit call moves the buffer: `apply` makes a step, `apply_merged` joins it, `undo`
/// and `redo` go over it, and every move raises the revision.
#[test]
fn the_edit_calls_move_the_buffer_and_raise_the_revision() {
    let original = document_lf("a\n");
    let mut buffer = TextBuffer::new(original.clone());
    let first = buffer.revision();
    let applied = buffer.apply(&[patch(0, 1, "b")]);
    assert!(applied.as_ref().is_ok_and(|outcome| outcome.changed));
    assert_eq!(buffer.snapshot().as_bytes(), b"b\n");
    assert!(buffer.revision() > first);
    assert_eq!(
        applied.map(|outcome| outcome.revision),
        Ok(buffer.revision())
    );
    let merged = buffer.apply_merged(&[patch(1, 1, "c")]);
    assert!(merged.is_ok_and(|outcome| outcome.changed));
    assert_eq!(buffer.snapshot().as_bytes(), b"bc\n");
    let before_undo = buffer.revision();
    assert!(buffer.undo().is_ok_and(|outcome| outcome.changed));
    assert_eq!(*buffer.snapshot(), original);
    assert!(buffer.revision() > before_undo);
    assert!(!buffer.can_undo());
    assert!(buffer.can_redo());
    assert!(buffer.redo().is_ok_and(|outcome| outcome.changed));
    assert_eq!(buffer.snapshot().as_bytes(), b"bc\n");
    assert!(buffer.can_undo());
    assert!(!buffer.can_redo());
}

/// 4.5: a snapshot handed out does not change with what the buffer does later.
#[test]
fn a_snapshot_stays_as_it_was_after_later_edits() {
    let mut buffer = TextBuffer::new(document_lf("a\nb\n"));
    let kept = buffer.snapshot();
    let copy = (*kept).clone();
    assert!(
        buffer
            .apply(&[patch(0, 4, "x\n")])
            .is_ok_and(|outcome| outcome.changed)
    );
    assert!(buffer.undo().is_ok());
    assert!(buffer.redo().is_ok());
    assert_eq!(*kept, copy);
    assert_ne!(*buffer.snapshot(), copy);
    assert!(!Arc::ptr_eq(&kept, &buffer.snapshot()));
}
