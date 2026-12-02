//! Package SUITE-N1 (ADR 0058; `hbs_cli.md` 「엔진 제어의 묶음 시작」, `hbs_wire.md` "P2-C"):
//! the start of a run suite through the real `hbs.exe engine` and `hbs-sim.exe`, the path the
//! app takes. The command line `hbs run --suite` and the export of several records are package
//! SUITE-N2's (`args`, `resolve`, `command_line`, `export`). The project is the
//! regression project `fixtures/s1/project` with `fixtures/s11/suites/project` laid over it; the
//! bodies are the hand lines of `fixtures/s11/suites/start.lines` as written, and the record is
//! the hand record `fixtures/s11/suites/nightly.run.jsonl` (its header masked). Every process
//! test waits for events, never sleeps.

mod args;
mod command_line;
mod export;
mod resolve;

use crate::fx_start::Engine;
use crate::support;
use hbs_wire::control as c;
use std::{ffi::OsString, fs};

const START: &str = include_str!("../../../../fixtures/s11/suites/start.lines");
const NIGHTLY: &str = include_str!("../../../../fixtures/s11/suites/nightly.run.jsonl");

fn body(n: usize) -> Box<hbs_rpc::RawValue> {
    let lines: Vec<&str> = START.lines().collect();
    assert_eq!(lines[0], "hbs-lines 1 control");
    hbs_rpc::RawValue::from_string(lines[n].to_owned()).unwrap()
}

/// The usage refusal's detail of a start the engine did not start.
fn refused(engine: &mut Engine, n: usize) -> String {
    match engine.start(c::Method::Start, &body(n)) {
        c::StartReply::NotStarted(not) => match not.reason {
            c::RefusalData::Usage { detail } => detail,
            other => panic!("not a usage refusal: {other:?}"),
        },
        other => panic!("started: {other:?}"),
    }
}

/// Acceptance 2, 5 and 6 at the engine: the hand start runs the hand suite to the hand record
/// (the first test fails, the stop policy stops the suite, the second test is unrun
/// `suite_stopped`, the suite's teardown runs) with exit code 1, twice with the same record; the
/// JUnit export of the record names the suite and its digest. The start whose digest is one per
/// test file is not read (`test_inputs`); the start with a selection and the start whose tests are
/// not the suite's entries are refused (`usage` `suite_selection`, `suite_entries`) before any
/// folder. Catches a suite started as two runs, a record whose suite lines or header differ from
/// the contract's, a stop that exits 2, and a refused start that leaves a folder.
#[test]
fn the_hand_suite_runs_through_engine_control_to_its_record() {
    if support::supervised("suites::the_hand_suite_runs_through_engine_control_to_its_record") {
        return;
    }
    support::assert_user_place_holds_nothing();
    let folder = support::case_folder();
    let exe = support::frozen_install(&folder.join("install"), support::Simulator::Real);
    let project = support::project(&folder.join("project"));
    support::copy_tree(
        &support::in_repository("fixtures/s11/suites/project"),
        &project,
    );
    let mut engine = Engine::launch(&exe, &project);
    let mut folders = Vec::new();
    for _ in 0..2 {
        let started = engine.started(c::Method::Start, &body(1));
        let finished = engine.finished(&started.run);
        assert_eq!(finished.exit_code, 1, "a suite's stop is no end of the run");
        assert!(finished.complete);
        let run = project.join(&finished.directory);
        support::assert_record(&run, NIGHTLY, "nightly");
        folders.push(run);
    }
    let answer = engine.call(c::Method::Start, &body(2));
    assert!(
        answer.field("error").is_some(),
        "a suite's start with test_inputs is not read: {}",
        answer.raw()
    );
    assert_eq!(refused(&mut engine, 3), c::SUITE_SELECTION);
    assert_eq!(refused(&mut engine, 4), c::SUITE_ENTRIES);
    engine.close();
    // The run folders beside the input store (`inputs`): the two runs', no other.
    let made: Vec<_> = fs::read_dir(project.join("runs"))
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.file_name().is_some_and(|name| name != "inputs"))
        .collect();
    assert_eq!(made.len(), 2, "a refused start makes no folder: {made:?}");

    let args: Vec<OsString> = [
        OsString::from("export"),
        folders[0].as_os_str().to_owned(),
        OsString::from("--format"),
        OsString::from("junit"),
    ]
    .into();
    let exported = support::run_hbs(&exe, &args, &project);
    let xml = String::from_utf8_lossy(&exported.stdout).into_owned();
    assert!(
        xml.contains(r#"<property name="suite" value="nightly"/>"#)
            && xml.contains(r#"<property name="suite_digest" value="sha256:4525ab372d6cf15d4a9e56aca5db3beb423c21a2addf3554e69b44d981e482b5"/>"#),
        "{xml}\n{}",
        String::from_utf8_lossy(&exported.stderr)
    );
}
