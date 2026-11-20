//! What the store part of contract 29c (S2-C2 row e2) fixed before its wave package (S2-N13)
//! writes the attachment files (`hbs_run_store.md` 14): the two attachment functions keep
//! their contract signatures, are the stage stub, and leave the run folder and the record as
//! they were.

use crate::support::{
    FOLDER, RECORD, RUN, append_all, bytes, created, line_of, names, out_in, remove, scratch,
};
use hbs_record::EventBody;
use hbs_record::fixtures::events_pass;
use hbs_run_store::{RunStore, StoreError, read_attachment};
use hbs_schema::{Name, Source};
use std::path::Path;

/// The slip it catches: a changed signature of an attachment function, which the engine host
/// of contract 29f (S2-C3 row i3) is written against. The record functions keep theirs
/// (`tests/surface/`).
#[test]
fn the_attachment_functions_keep_their_contract_signatures() {
    let _: fn(&mut RunStore, &Name, &EventBody) -> Result<u64, StoreError> =
        RunStore::append_attachment;
    let _: fn(&Path, &Name) -> Result<Vec<EventBody>, StoreError> = read_attachment;
}

/// The slip it catches: a stub that creates `attachments\` or a file in it, that writes into
/// the record, or that takes a line number from the record (the next `append` would then not
/// get the next `n`); and a reading stub that answers anything but the stage stub.
#[test]
fn the_attachment_functions_are_not_in_this_stage_and_change_nothing() {
    let scratch = scratch("store-attachment");
    let out = out_in(&scratch);
    let mut store = created(&out, RUN, Source::Simulated);
    let events = events_pass();
    append_all(&mut store, &events[..1]);
    let handle = Name::new("trace").unwrap();
    assert_eq!(
        store.append_attachment(&handle, &events[1].body),
        Err(StoreError::NotInThisStage)
    );
    let run_folder = out.join(FOLDER);
    assert_eq!(names(&run_folder), [RECORD]);
    assert_eq!(bytes(&run_folder.join(RECORD)), line_of(&events[0]));
    assert_eq!(store.append(&events[1].body), Ok(1));
    assert_eq!(
        read_attachment(&run_folder, &handle),
        Err(StoreError::NotInThisStage)
    );
    assert_eq!(names(&run_folder), [RECORD]);
    drop(store);
    remove(&scratch);
}
