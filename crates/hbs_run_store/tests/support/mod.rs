//! Shared pieces of the store tests: scratch folders (TS-12), an `out` with Hangul and spaces
//! in it (WU-4), the reference scenarios of contract 19 and small file helpers.
//!
//! Every folder a test writes lies in a folder of `hbs_testkit::scratch_dir`. A test removes
//! its scratch folder as its last step, so the folder of a failed test stays for diagnosis.

use hbs_record::fixtures::{
    TEXT_RUN_FAIL_CURRENT, TEXT_RUN_FAIL_TEARDOWN, TEXT_RUN_FOREIGN_SETPOINT,
    TEXT_RUN_LIMIT_STATIC, TEXT_RUN_NO_VERDICT, TEXT_RUN_NOTHING, TEXT_RUN_PASS,
    TEXT_RUN_PEER_FAULTS, TEXT_RUN_SIM_LOST, events_fail_current, events_fail_teardown,
    events_foreign_setpoint, events_limit_static, events_no_verdict, events_nothing, events_pass,
    events_peer_faults, events_sim_lost, exit_fail_current, exit_fail_teardown,
    exit_foreign_setpoint, exit_limit_static, exit_no_verdict, exit_nothing, exit_pass,
    exit_peer_faults, exit_sim_lost, result_fail_current, result_fail_teardown,
    result_foreign_setpoint, result_limit_static, result_no_verdict, result_nothing, result_pass,
    result_peer_faults, result_sim_lost,
};
use hbs_record::{Event, EventBody, ExitCode, Header, RunResult};
use hbs_run_store::{ListedRun, RunEntry, RunStore, create_run, list_run_folders};
use hbs_schema::{Source, UnitTable};
use hbs_testkit::scratch_dir;
use hbs_wire::record::encode_line;
use std::fs;
use std::path::{Path, PathBuf};

/// A start time of the form `YYYYMMDDThhmmssZ`.
pub const STARTED: &str = "20261120T093000Z";

/// A run id of eight lowercase hex digits.
pub const RUN: &str = "0000abcd";

/// The run folder name of [`STARTED`] and [`RUN`].
pub const FOLDER: &str = "20261120T093000Z-0000abcd";

/// The record file of a run folder and the input folder of `out`, as the contract names them.
pub const RECORD: &str = "run.jsonl";
pub const INPUTS: &str = "inputs";

/// A new scratch folder of this crate's tests.
pub fn scratch(prefix: &str) -> PathBuf {
    scratch_dir(prefix)
}

/// `out` inside `scratch`: two folders that do not exist yet, with Hangul and spaces in their
/// names (WU-4).
pub fn out_in(scratch: &Path) -> PathBuf {
    scratch.join("기록 폴더").join("실행 결과 out")
}

/// Removes a scratch folder at the end of a test that passed.
pub fn remove(scratch: &Path) {
    if let Err(error) = fs::remove_dir_all(scratch) {
        panic!("removing {} failed: {error}", scratch.display());
    }
}

/// A run created in `out`, or a panic with the error.
pub fn created(out: &Path, run: &str, source: Source) -> RunStore {
    match create_run(out, STARTED, run, source) {
        Ok(store) => store,
        Err(error) => panic!("create_run in {} ({run}): {error:?}", out.display()),
    }
}

/// The run folders of `out` as `list_run_folders` lists them, for a test whose output root
/// holds run folders only: a folder listed as unreadable fails the test with its reason.
pub fn runs(out: &Path) -> Vec<RunEntry> {
    let listed = match list_run_folders(out) {
        Ok(listed) => listed,
        Err(error) => panic!("listing {} failed: {error:?}", out.display()),
    };
    listed
        .into_iter()
        .map(|item| match item {
            ListedRun::Run(entry) => entry,
            ListedRun::Unreadable { folder, error } => {
                panic!("{} is no run folder: {error:?}", folder.display())
            }
        })
        .collect()
}

/// The names in a folder, sorted.
pub fn names(folder: &Path) -> Vec<String> {
    let entries = match fs::read_dir(folder) {
        Ok(entries) => entries,
        Err(error) => panic!("listing {} failed: {error}", folder.display()),
    };
    let mut names: Vec<String> = entries
        .map(|entry| match entry {
            Ok(entry) => entry.file_name().to_string_lossy().into_owned(),
            Err(error) => panic!("listing {} failed: {error}", folder.display()),
        })
        .collect();
    names.sort();
    names
}

/// The bytes of a file.
pub fn bytes(path: &Path) -> Vec<u8> {
    match fs::read(path) {
        Ok(bytes) => bytes,
        Err(error) => panic!("reading {} failed: {error}", path.display()),
    }
}

/// Writes a file the test prepares (never one the store wrote).
pub fn write(path: &Path, bytes: &[u8]) {
    if let Err(error) = fs::write(path, bytes) {
        panic!("writing {} failed: {error}", path.display());
    }
}

/// Creates a folder the test prepares.
pub fn folder(path: &Path) {
    if let Err(error) = fs::create_dir_all(path) {
        panic!("creating {} failed: {error}", path.display());
    }
}

/// Appends every body of `events` and checks that each gets the `n` of its place.
pub fn append_all(store: &mut RunStore, events: &[Event]) {
    for (place, event) in (0u64..).zip(events) {
        assert_eq!(
            store.append(&event.body),
            Ok(place),
            "append of line {}",
            place + 1
        );
    }
}

/// One record line with its LF, written by the codec (the store's bytes are held against it).
pub fn line_of(event: &Event) -> Vec<u8> {
    match encode_line(event, &UnitTable::product()) {
        Ok(line) => {
            let mut bytes = line.into_bytes();
            bytes.push(b'\n');
            bytes
        }
        Err(error) => panic!("encode_line: {error:?}: {event:?}"),
    }
}

/// The header of an event list.
pub fn header_of(events: &[Event]) -> Header {
    match events.first().map(|event| &event.body) {
        Some(EventBody::Header(header)) => header.clone(),
        other => panic!("the first line is not a header: {other:?}"),
    }
}

/// A reference record of contract 19 (`hbs_record.md` 11.1) with its typed events and fold.
pub struct Scenario {
    pub id: &'static str,
    pub text: &'static str,
    pub events: Vec<Event>,
    pub result: RunResult,
    pub exit: ExitCode,
}

/// The nine reference records.
pub fn scenarios() -> Vec<Scenario> {
    vec![
        Scenario {
            id: "pass",
            text: TEXT_RUN_PASS,
            events: events_pass(),
            result: result_pass(),
            exit: exit_pass(),
        },
        Scenario {
            id: "fail_current",
            text: TEXT_RUN_FAIL_CURRENT,
            events: events_fail_current(),
            result: result_fail_current(),
            exit: exit_fail_current(),
        },
        Scenario {
            id: "fail_teardown",
            text: TEXT_RUN_FAIL_TEARDOWN,
            events: events_fail_teardown(),
            result: result_fail_teardown(),
            exit: exit_fail_teardown(),
        },
        Scenario {
            id: "limit_static",
            text: TEXT_RUN_LIMIT_STATIC,
            events: events_limit_static(),
            result: result_limit_static(),
            exit: exit_limit_static(),
        },
        Scenario {
            id: "foreign_setpoint",
            text: TEXT_RUN_FOREIGN_SETPOINT,
            events: events_foreign_setpoint(),
            result: result_foreign_setpoint(),
            exit: exit_foreign_setpoint(),
        },
        Scenario {
            id: "nothing",
            text: TEXT_RUN_NOTHING,
            events: events_nothing(),
            result: result_nothing(),
            exit: exit_nothing(),
        },
        Scenario {
            id: "no_verdict",
            text: TEXT_RUN_NO_VERDICT,
            events: events_no_verdict(),
            result: result_no_verdict(),
            exit: exit_no_verdict(),
        },
        Scenario {
            id: "peer_faults",
            text: TEXT_RUN_PEER_FAULTS,
            events: events_peer_faults(),
            result: result_peer_faults(),
            exit: exit_peer_faults(),
        },
        Scenario {
            id: "sim_lost",
            text: TEXT_RUN_SIM_LOST,
            events: events_sim_lost(),
            result: result_sim_lost(),
            exit: exit_sim_lost(),
        },
    ]
}
