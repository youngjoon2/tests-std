//! The traits the contract lists for each type. This module fails to compile when one is
//! taken away. That `LineId` has no order and no public constructor is checked by the
//! `compile_fail` examples on the type.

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
