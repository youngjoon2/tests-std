//! The store of the skeleton answers with the stage error, creates nothing and reads
//! nothing.

use hbs_record::fixtures::events_pass;
use hbs_record::{Event, EventBody};
use hbs_run_store::{RunRecord, RunStore, StoreError, create_run, read_run};
use hbs_schema::{Digest, Source};
use std::path::{Path, PathBuf};

/// A folder name under this crate's test scratch folder that no test creates: the skeleton
/// must leave it absent. Hangul and a space as `--out` may hold them (WU-4).
fn absent(name: &str) -> PathBuf {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("hbs_run_store 기록-{name}-{}", std::process::id()));
    assert!(!path.exists(), "{} exists before the test", path.display());
    path
}

#[test]
fn create_run_answers_with_the_stage_error_and_creates_nothing() {
    let out = absent("create");
    for source in [Source::Simulated, Source::Bench] {
        let created = create_run(&out, "20261120T000000Z", "0000abcd", source);
        assert_eq!(created.err(), Some(StoreError::NotInThisStage));
    }
    assert!(!out.exists());
}

#[test]
fn read_run_answers_with_the_stage_error() {
    let folder = absent("read");
    assert_eq!(read_run(&folder), Err(StoreError::NotInThisStage));
    assert!(!folder.exists());
}

#[test]
fn the_store_keeps_its_contract_signatures() {
    let _: fn(&Path, &str, &str, Source) -> Result<RunStore, StoreError> = create_run;
    let _: fn(&RunStore) -> &Path = RunStore::folder;
    let _: fn(&RunStore) -> &str = RunStore::run;
    let _: fn(&mut RunStore, &[u8], &Digest) -> Result<PathBuf, StoreError> = RunStore::store_input;
    let _: fn(&mut RunStore, &EventBody) -> Result<u64, StoreError> = RunStore::append;
    let _: fn(&Path) -> Result<RunRecord, StoreError> = read_run;
}

#[test]
fn a_run_record_keeps_its_events_and_the_bytes_of_a_torn_line() {
    let events: Vec<Event> = events_pass();
    let torn = b"a line cut before its LF".to_vec();
    let record = RunRecord {
        events: events.clone(),
        trailing: Some(torn.clone()),
    };
    assert_eq!(record.events, events);
    assert_eq!(record.trailing, Some(torn));
    assert_ne!(
        record,
        RunRecord {
            events,
            trailing: None,
        }
    );
}
