//! The contract surface of the store (`hbs_run_store.md` 2) keeps its signatures.

use hbs_record::EventBody;
use hbs_run_store::{RunRecord, RunStore, StoreError, create_run, read_run};
use hbs_schema::{Digest, Source};
use std::path::{Path, PathBuf};

/// The slip it catches: a changed signature of a contract function (an owned path, another
/// error type, a `&self` where the store takes `&mut self`), which the callers of contract 21
/// were written against.
#[test]
fn the_store_keeps_its_contract_signatures() {
    let _: fn(&Path, &str, &str, Source) -> Result<RunStore, StoreError> = create_run;
    let _: fn(&RunStore) -> &Path = RunStore::folder;
    let _: fn(&RunStore) -> &str = RunStore::run;
    let _: fn(&mut RunStore, &[u8], &Digest) -> Result<PathBuf, StoreError> = RunStore::store_input;
    let _: fn(&mut RunStore, &EventBody) -> Result<u64, StoreError> = RunStore::append;
    let _: fn(&Path) -> Result<RunRecord, StoreError> = read_run;
}
