//! `TextBuffer`: what a new buffer holds, and the stage stubs of the edit calls.

use std::sync::Arc;

use hbs_text::fixtures::document_lf;
use hbs_text::{ByteRange, EditError, HISTORY_BYTES, HISTORY_LIMIT, Patch, TextBuffer};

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

/// The skeleton answers with the stage error and changes nothing. The implementation
/// package replaces this test when it writes the edit calls.
#[test]
fn the_edit_calls_answer_with_the_stage_error_and_leave_the_buffer_as_it_was() {
    let mut buffer = TextBuffer::new(document_lf("a\n"));
    let before = buffer.snapshot();
    let revision = buffer.revision();
    let patch = Patch {
        range: ByteRange { start: 0, end: 1 },
        text: "b".to_owned(),
    };
    assert_eq!(
        buffer.apply(std::slice::from_ref(&patch)),
        Err(EditError::NotInThisStage)
    );
    assert_eq!(
        buffer.apply_merged(&[patch]),
        Err(EditError::NotInThisStage)
    );
    assert_eq!(buffer.undo(), Err(EditError::NotInThisStage));
    assert_eq!(buffer.redo(), Err(EditError::NotInThisStage));
    assert!(Arc::ptr_eq(&buffer.snapshot(), &before));
    assert_eq!(buffer.revision(), revision);
    assert!(!buffer.can_undo());
    assert!(!buffer.can_redo());
}
