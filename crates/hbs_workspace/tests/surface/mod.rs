//! The surface of contract 45 that works in the skeleton (`hbs_workspace.md` 2): the listed
//! traits of the value types, the open limit, the signatures of the calls, and `new`, `ids`
//! and `snapshot` of a new service. This module fails to compile when a trait is taken away
//! or a signature changes. That ids have no public constructor is checked by the
//! `compile_fail` examples on the two types.
//!
//! `contract27` holds the same for the surface of contract 27 row a and the probes of S2-CG
//! plan 9 (checks 2, 6, 9 and 10), `contract27a2` for row a2, `contract27b` for row b.

mod contract27;
mod contract27a2;
mod contract27b;

use std::fmt::Debug;
use std::hash::Hash;
use std::path::Path;
use std::sync::Arc;

use gpui::{Context, EventEmitter, TestAppContext};
use hbs_text::{Patch, Revision};
use hbs_workspace::fixtures::snapshot_lf;
use hbs_workspace::{
    ChangeCause, ChangeSpan, CloseError, DOCUMENT_MAX_BYTES, DocumentChange, DocumentEvent,
    DocumentId, DocumentSnapshot, Documents, EditFailure, EditMerge, IoFailure, OpenError,
    OpenRequest, SaveError, SaveStep,
};

use crate::support::documents;

fn value<T: Clone + Debug + PartialEq + Eq>() {}
fn copied<T: Copy>() {}
fn hashed<T: Hash>() {}
fn shared_between_threads<T: Send + Sync>() {}
fn emits<T: EventEmitter<E>, E: 'static>() {}

#[test]
fn every_value_type_is_a_comparable_value() {
    value::<DocumentId>();
    value::<OpenRequest>();
    value::<IoFailure>();
    value::<OpenError>();
    value::<EditFailure>();
    value::<SaveStep>();
    value::<SaveError>();
    value::<CloseError>();
    value::<EditMerge>();
    value::<ChangeCause>();
    value::<ChangeSpan>();
    value::<DocumentChange>();
    value::<DocumentSnapshot>();
    value::<DocumentEvent>();
}

#[test]
fn ids_steps_and_changes_are_copied_and_ids_are_hashed() {
    copied::<DocumentId>();
    hashed::<DocumentId>();
    copied::<OpenRequest>();
    hashed::<OpenRequest>();
    copied::<SaveStep>();
    copied::<EditMerge>();
    copied::<ChangeCause>();
    copied::<ChangeSpan>();
    copied::<DocumentChange>();
}

/// A view may hand a snapshot to the background executor, for a search for example.
#[test]
fn a_snapshot_can_be_handed_to_another_thread() {
    shared_between_threads::<DocumentSnapshot>();
}

#[test]
fn the_service_emits_document_events() {
    emits::<Documents, DocumentEvent>();
}

/// GD-15: 2 MiB, written here by hand.
#[test]
fn the_open_limit_is_two_mebibytes() {
    assert_eq!(DOCUMENT_MAX_BYTES, 2_097_152);
}

/// The calls of `Documents` with the argument and result types the contract lists.
/// The answer of `edit`, `undo` and `redo`.
type Changed = Result<Arc<DocumentSnapshot>, EditFailure>;

/// `edit` as a function pointer.
type EditCall = fn(
    &mut Documents,
    DocumentId,
    Revision,
    &[Patch],
    EditMerge,
    &mut Context<Documents>,
) -> Changed;

/// `undo` and `redo` as function pointers.
type HistoryCall = fn(&mut Documents, DocumentId, &mut Context<Documents>) -> Changed;

#[test]
fn the_calls_have_their_listed_signatures() {
    let _: fn(&mut Context<Documents>) -> Documents = Documents::new;
    let _: fn(&Documents) -> Vec<DocumentId> = Documents::ids;
    let _: fn(&Documents, DocumentId) -> Option<Arc<DocumentSnapshot>> = Documents::snapshot;
    let _: fn(&mut Documents, &Path, &mut Context<Documents>) -> Result<OpenRequest, OpenError> =
        Documents::open;
    let _: EditCall = Documents::edit;
    let _: HistoryCall = Documents::undo;
    let _: HistoryCall = Documents::redo;
    let _: fn(&mut Documents, DocumentId, &mut Context<Documents>) -> Result<Revision, SaveError> =
        Documents::save;
    let _: fn(&mut Documents, DocumentId, &mut Context<Documents>) -> Result<(), CloseError> =
        Documents::close;
}

/// `new` builds an idle service: no document, no snapshot, and no event.
#[gpui::test]
fn a_new_service_holds_no_document(cx: &mut TestAppContext) {
    let (documents, events) = documents(cx);
    let id = snapshot_lf("uses supply main\n").id;
    cx.run_until_parked();
    assert_eq!(
        documents.read_with(cx, |documents, _| documents.ids()),
        Vec::<DocumentId>::new()
    );
    assert_eq!(
        documents.read_with(cx, |documents, _| documents.snapshot(id)),
        None
    );
    assert_eq!(events.take(), Vec::<DocumentEvent>::new());
}
