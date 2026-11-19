//! The traits the contract lists for each type and the signatures of the edit calls. This
//! module fails to compile when a trait is taken away or a signature changes. That `LineId`
//! has no order and no public constructor is checked by the `compile_fail` examples on the
//! type.

use std::fmt::Debug;
use std::hash::Hash;

use hbs_text::{
    ByteRange, EditError, EditOutcome, Line, LineEnding, LineId, Patch, Position, Revision,
    TextBuffer, TextDocument, TextError,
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

#[test]
fn a_snapshot_can_be_handed_to_another_thread() {
    shared_between_threads::<TextDocument>();
}

/// The four calls that change a buffer, with the argument and result types the contract lists.
/// `apply_merged` takes what `apply` takes and answers what `apply` answers.
#[test]
fn the_edit_calls_have_their_listed_signatures() {
    let _: fn(&mut TextBuffer, &[Patch]) -> Result<EditOutcome, EditError> = TextBuffer::apply;
    let _: fn(&mut TextBuffer, &[Patch]) -> Result<EditOutcome, EditError> =
        TextBuffer::apply_merged;
    let _: fn(&mut TextBuffer) -> Result<EditOutcome, EditError> = TextBuffer::undo;
    let _: fn(&mut TextBuffer) -> Result<EditOutcome, EditError> = TextBuffer::redo;
}
