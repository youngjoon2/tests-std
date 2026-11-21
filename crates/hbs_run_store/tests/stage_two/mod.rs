//! The stage-2 reference records of contract 29 (`fixtures/s2/runs/`, `fixtures/s2/demo/runs/`,
//! `hbs_record.md` 16.5) through the store: written, they are the reference byte for byte;
//! read back, they are their events and fold to their results (EXE-3). `demo_fan` and
//! `demo_fan_limit` declare the pack unit `rpm` in their header, so their quantities are
//! written and read with the record's own unit table and no registry (`hbs_run_store.md` 14.1).

use crate::support::{RECORD, append_all, bytes, created, out_in, remove, scratch};
use hbs_record::fixtures::{
    TEXT_RUN_DEMO_FAN, TEXT_RUN_DEMO_FAN_LIMIT, TEXT_RUN_PAIR, TEXT_RUN_S1_BOOT, TEXT_RUN_S2_FLASH,
    TEXT_RUN_S3_CYCLE, TEXT_RUN_STREAM_FAULTS, TEXT_RUN_SUITE, events_demo_fan,
    events_demo_fan_limit, events_pair, events_s1_boot, events_s2_flash, events_s3_cycle,
    events_stream_faults, events_suite, exit_demo_fan, exit_demo_fan_limit, exit_pair,
    exit_s1_boot, exit_s2_flash, exit_s3_cycle, exit_stream_faults, exit_suite, result_demo_fan,
    result_demo_fan_limit, result_pair, result_s1_boot, result_s2_flash, result_s3_cycle,
    result_stream_faults, result_suite,
};
use hbs_record::{Event, ExitCode, RunResult, exit_code, fold};
use hbs_run_store::read_run;
use hbs_schema::Source;

/// One stage-2 reference record with its fixtures.
struct Reference {
    id: &'static str,
    text: &'static str,
    events: fn() -> Vec<Event>,
    result: fn() -> RunResult,
    exit: fn() -> ExitCode,
}

/// The eight stage-2 reference records.
fn references() -> [Reference; 8] {
    [
        Reference {
            id: "s1_boot",
            text: TEXT_RUN_S1_BOOT,
            events: events_s1_boot,
            result: result_s1_boot,
            exit: exit_s1_boot,
        },
        Reference {
            id: "s2_flash",
            text: TEXT_RUN_S2_FLASH,
            events: events_s2_flash,
            result: result_s2_flash,
            exit: exit_s2_flash,
        },
        Reference {
            id: "s3_cycle",
            text: TEXT_RUN_S3_CYCLE,
            events: events_s3_cycle,
            result: result_s3_cycle,
            exit: exit_s3_cycle,
        },
        Reference {
            id: "suite",
            text: TEXT_RUN_SUITE,
            events: events_suite,
            result: result_suite,
            exit: exit_suite,
        },
        Reference {
            id: "stream_faults",
            text: TEXT_RUN_STREAM_FAULTS,
            events: events_stream_faults,
            result: result_stream_faults,
            exit: exit_stream_faults,
        },
        Reference {
            id: "pair",
            text: TEXT_RUN_PAIR,
            events: events_pair,
            result: result_pair,
            exit: exit_pair,
        },
        Reference {
            id: "demo_fan",
            text: TEXT_RUN_DEMO_FAN,
            events: events_demo_fan,
            result: result_demo_fan,
            exit: exit_demo_fan,
        },
        Reference {
            id: "demo_fan_limit",
            text: TEXT_RUN_DEMO_FAN_LIMIT,
            events: events_demo_fan_limit,
            result: result_demo_fan_limit,
            exit: exit_demo_fan_limit,
        },
    ]
}

/// The slips it catches: a store that writes a stage-2 line with other bytes than the
/// reference, a quantity in a unit the header declares written or read with the product
/// table (refused, or read back as a value that keeps its text), an event lost or added on
/// the way back, and a record read back that folds to another result or exit code.
#[test]
fn every_stage_two_reference_record_written_and_read_back_is_its_events_and_its_bytes() {
    let scratch = scratch("stage-two");
    let out = out_in(&scratch);
    for (place, reference) in references().into_iter().enumerate() {
        let id = reference.id;
        let events = (reference.events)();
        let mut store = created(&out, &format!("{:08x}", place + 1), Source::Simulated);
        append_all(&mut store, &events);
        assert_eq!(
            bytes(&store.folder().join(RECORD)),
            reference.text.as_bytes(),
            "{id}: the file is the reference"
        );
        let record = match read_run(store.folder()) {
            Ok(record) => record,
            Err(error) => panic!("{id}: read_run: {error:?}"),
        };
        assert_eq!(record.events, events, "{id}: the events read back");
        assert_eq!(record.trailing, None, "{id}");
        let folded = fold(&record.events);
        assert_eq!(folded, Ok((reference.result)()), "{id}: the fold");
        assert_eq!(
            folded.map(|result| exit_code(&result)),
            Ok((reference.exit)()),
            "{id}"
        );
    }
    remove(&scratch);
}
