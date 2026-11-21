//! The traits the contract lists for each type, the signatures of the edit calls and of the
//! line comparison, and the value of its limit. This module fails to compile when a trait is
//! taken away or a signature changes. That `LineId` has no order and no public constructor is
//! checked by the `compile_fail` examples on the type.

use std::fmt::Debug;
use std::hash::Hash;
use std::ops::Range;

use hbs_text::fixtures::document_lf;
use hbs_text::{
    ByteRange, COMPARE_CELLS, CompareError, EditError, EditOutcome, Line, LineEnding, LineId,
    LineLink, Patch, Position, Revision, TextBuffer, TextDocument, TextError, compare_lines,
};

fn value<T: Clone + Debug + PartialEq + Eq>() {}
fn copied<T: Copy>() {}
fn hashed<T: Hash>() {}
fn ordered<T: Ord>() {}
fn shared_between_threads<T: Send + Sync>() {}

#[test]
fn every_type_is_a_comparable_value() {
    value::<ByteRange>();
    value::<LineId>();
    value::<Revision>();
    value::<LineEnding>();
    value::<Line>();
    value::<Position>();
    value::<TextError>();
    value::<TextDocument>();
    value::<Patch>();
    value::<EditOutcome>();
    value::<EditError>();
    value::<TextBuffer>();
    value::<LineLink>();
    value::<CompareError>();
}

#[test]
fn ranges_ids_revisions_and_endings_have_their_listed_traits() {
    copied::<ByteRange>();
    hashed::<ByteRange>();
    copied::<LineId>();
    hashed::<LineId>();
    copied::<Revision>();
    hashed::<Revision>();
    ordered::<Revision>();
    copied::<LineEnding>();
}

/// The two answers of the line comparison (`hbs_text.md` 10.2) are copied like the ids that
/// one of them carries.
#[test]
fn the_answers_of_the_line_comparison_are_copied() {
    copied::<LineLink>();
    copied::<CompareError>();
}

#[test]
fn a_snapshot_can_be_handed_to_another_thread() {
    shared_between_threads::<TextDocument>();
}

/// The five calls that change a buffer, with the argument and result types the contract lists.
/// `apply_merged` takes what `apply` takes and answers what `apply` answers; `move_lines`
/// answers what `apply` answers.
#[test]
fn the_edit_calls_have_their_listed_signatures() {
    let _: fn(&mut TextBuffer, &[Patch]) -> Result<EditOutcome, EditError> = TextBuffer::apply;
    let _: fn(&mut TextBuffer, &[Patch]) -> Result<EditOutcome, EditError> =
        TextBuffer::apply_merged;
    let _: fn(&mut TextBuffer, Range<usize>, isize) -> Result<EditOutcome, EditError> =
        TextBuffer::move_lines;
    let _: fn(&mut TextBuffer) -> Result<EditOutcome, EditError> = TextBuffer::undo;
    let _: fn(&mut TextBuffer) -> Result<EditOutcome, EditError> = TextBuffer::redo;
}

/// A refused line move carries the two arguments it was given, with their listed types
/// (`hbs_text.md` 4.8 number 1). This fails to compile when a field is renamed or retyped.
#[test]
fn a_refused_line_move_carries_its_arguments() {
    let refused = EditError::InvalidLines {
        lines: 2_usize..5_usize,
        by: -3_isize,
    };
    let EditError::InvalidLines { lines, by } = refused.clone() else {
        panic!("the value was built as InvalidLines: {refused:?}");
    };
    assert_eq!((lines, by), (2..5, -3));
}

/// The line comparison takes two snapshots by reference and answers a link per old line or an
/// error (`hbs_text.md` 10.2).
#[test]
fn the_line_comparison_has_its_listed_signature() {
    let _: fn(&TextDocument, &TextDocument) -> Result<Vec<LineLink>, CompareError> = compare_lines;
}

/// The limit of 10.5: a middle of 2048 old lines by 2048 new lines. A changed value fails
/// here; the description document and its case table change with it.
#[test]
fn the_comparison_limit_is_2048_lines_by_2048_lines() {
    assert_eq!(COMPARE_CELLS, 4_194_304);
    assert_eq!(COMPARE_CELLS, 2048 * 2048);
}

/// An over-limit answer carries the two counts of the middle, with their listed names and
/// types (10.2, 10.5). This fails to compile when a field is renamed or retyped, and, as the
/// over-limit answer is the only comparison error (10.9: the stage marker of the skeleton is
/// gone), also when a second variant makes the pattern refutable.
#[test]
fn an_over_limit_answer_carries_the_two_middle_counts() {
    let refused = CompareError::OverLimit {
        old_lines: 2049_usize,
        new_lines: 2048_usize,
    };
    let CompareError::OverLimit {
        old_lines,
        new_lines,
    } = refused;
    assert_eq!((old_lines, new_lines), (2049, 2048));
}

/// A link is one of three answers, and the two that link carry the id of a new line (10.3).
/// The match lists no wildcard, so a fourth answer fails to compile here.
#[test]
fn a_link_is_one_of_three_answers() {
    let new = document_lf("a\nb\n");
    let (first, second) = (new.lines()[0].id, new.lines()[1].id);
    let carried = |link: LineLink| match link {
        LineLink::Same(id) | LineLink::Moved(id) => Some(id),
        LineLink::Gone => None,
    };
    assert_eq!(carried(LineLink::Same(first)), Some(first));
    assert_eq!(carried(LineLink::Moved(second)), Some(second));
    assert_eq!(carried(LineLink::Gone), None);
    assert_ne!(LineLink::Same(first), LineLink::Moved(first));
}
