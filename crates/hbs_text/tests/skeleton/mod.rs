//! The stage-2 skeleton of the line move (`hbs_text.md` 4.8 number 11). The contract row
//! (package S2-C1, row a3) adds `TextBuffer::move_lines` without a body: every call answers
//! `EditError::NotInThisStage` and leaves the buffer as it was. The implementation package
//! S2-N3 removes this module together with the stub and tests section 4.8 in its place.

use std::ops::Range;
use std::sync::Arc;

use hbs_text::{EditError, TextBuffer};

use crate::support::{parsed, patch};

/// Valid moves up and down, moves that move nothing, and refused ones alike. A stub that
/// answers anything else, or touches the snapshot, the revision or either side of the
/// history, fails here.
#[test]
fn every_line_move_answers_the_stage_error_and_changes_nothing() {
    let mut buffer = TextBuffer::new(parsed(b"a\nb\r\nc"));
    // A step on each side of the history, so that a change of either shows.
    assert!(
        buffer
            .apply(&[patch(0, 1, "x")])
            .is_ok_and(|done| done.changed)
    );
    assert!(
        buffer
            .apply(&[patch(0, 1, "y")])
            .is_ok_and(|done| done.changed)
    );
    assert!(buffer.undo().is_ok_and(|done| done.changed));
    assert!(buffer.can_undo() && buffer.can_redo());
    let before = buffer.clone();
    let snapshot = buffer.snapshot();
    let calls = [
        (1..2, -1),
        (0..1, 1),
        (0..2, 1),
        (0..1, 2),
        (0..3, 0),
        (1..1, -1),
        (0..1, -1),
        (2..3, 1),
        // Reversed: written as a struct, as the range syntax for it is refused by clippy.
        (Range { start: 2, end: 1 }, 0),
        (0..4, 0),
    ];
    for (lines, by) in calls {
        assert_eq!(
            buffer.move_lines(lines.clone(), by),
            Err(EditError::NotInThisStage),
            "lines {lines:?} by {by}"
        );
        assert_eq!(buffer, before, "lines {lines:?} by {by}");
        assert!(Arc::ptr_eq(&buffer.snapshot(), &snapshot));
    }
}
