//! The example project of design 14 run as its chapter writes it, through `hbs.exe` and the real
//! `hbs-sim.exe` under the bounded supervisor, in a copy of the project whose folder names hold
//! Hangul and a space (package S2-RF-N row r2):
//!
//! - `hbs run tests\boot.hbt --dut duts\ecu_a.dut.toml --simulated --out runs\` from the project
//!   folder ends with exit code 0, as design 14 item 2 says (the stage-wide review's e2e-8 and
//!   contract problem 20). No reference record holds this run; what is checked is what the
//!   chapter says: both tests pass, every line of the record is `simulated`, every time has the
//!   virtual clock, the image is loaded, and the record folds to the same exit code.
//! - A file scope whose cleanup or setup goes wrong is on the result lines with the fixed words
//!   (`hbs_cli.md` 7.1, `ux.md` 3; the stage-wide review's honesty-1 and contract problem 1),
//!   the lines written here by hand: the scenario projection (`scenarios::lines_of`) has no such
//!   line.
//! - A selection that chooses none of the plan's tests says so on the error stream and runs
//!   nothing (exit code 3; the review's contract problem 4).

use std::ffi::OsString;
use std::fs;
use std::path::{Path, PathBuf};

use hbs_record::{ActionOutcome, Event, EventBody, ExitCode, LineOutcome, exit_code, fold};
use hbs_run_store::read_run;
use hbs_schema::{ClockName, Source};

use super::{Project, copy_project, host_lines};
use crate::support::{
    Simulator, case_folder, frozen_install as install, lines_of, result_lines, run_folder, run_hbs,
    supervised,
};

/// One run of `hbs.exe` from the folder of a copy of the example project.
struct Ran {
    code: Option<i64>,
    stdout: Vec<String>,
    stderr: Vec<String>,
    /// The run folder in `<project>\runs`.
    folder: PathBuf,
}

/// Copies the example project into the worker's case folder, lets `edit` change the copy, and
/// runs `hbs.exe run <args> --simulated --out runs\` with the real simulator from the copy's
/// folder: the arguments are the relative paths of design 14.
fn run_example(name: &str, args: &[&str], edit: &dyn Fn(&Path)) -> Ran {
    // Each run owns its install: never overwrite an executable used by an earlier run.
    let case = case_folder().join(name);
    let hbs = install(&case.join("설치 폴더"), Simulator::Real);
    let project = case.join("예제 프로젝트");
    copy_project(Project::Example, &project);
    edit(&project);
    let mut arguments = vec![OsString::from("run")];
    arguments.extend(args.iter().map(OsString::from));
    arguments.extend(["--simulated", "--out", r"runs\"].map(OsString::from));
    let ran = run_hbs(&hbs, &arguments, &project);
    Ran {
        code: ran.exit_code,
        stdout: lines_of(&ran.stdout),
        stderr: lines_of(&ran.stderr),
        folder: run_folder(&project.join("runs")),
    }
}

/// The exit code of the record in `folder` read back and folded.
fn folded_code(folder: &Path) -> ExitCode {
    let read = read_run(folder).unwrap();

    exit_code(&fold(&read.events).unwrap())
}

/// Design 14 item 2. Slips this catches: a run of the chapter's example that does not end with 0
/// (the file setup that begins with `call power_up` gave a record the fold refused, exit code 4,
/// until this row), a test of it that does not pass, a line of the record from another source
/// or a time on another clock, the image not loaded, an exit code that is not the record's fold.
#[test]
fn the_boot_test_of_design_14_runs_with_exit_code_0() {
    if supervised("streams::example::the_boot_test_of_design_14_runs_with_exit_code_0") {
        return;
    }
    let ran = run_example(
        "boot",
        &[r"tests\boot.hbt", "--dut", r"duts\ecu_a.dut.toml"],
        &|_| {},
    );
    assert_eq!(ran.code, Some(0), "{:#?}", ran.stderr);
    assert_eq!(
        ran.stdout,
        result_lines(
            "ecu_a",
            &[
                "[시뮬레이션 실행] 통과: Boot banner and current",
                "[시뮬레이션 실행] 통과: Marker in RAM",
            ],
            &ran.folder
        )
    );
    assert_eq!(host_lines(&ran.stderr), Vec::<&str>::new());
    let read = read_run(&ran.folder).unwrap();
    let Some(Event {
        body: EventBody::Header(header),
        ..
    }) = read.events.first()
    else {
        panic!("the record begins with its header")
    };
    assert_eq!(
        (header.target, header.clock),
        (Source::Simulated, ClockName::Virtual)
    );
    let mut timed = 0;
    for event in &read.events {
        assert_eq!(event.source, Source::Simulated, "every line: {event:?}");
        // Every time of a line travels with its clock (`clock: <ClockName>` or `clock:
        // Some(<ClockName>)` in the value's `Debug` text): none is another clock than the
        // virtual one.
        let text = format!("{:?}", event.body);
        for other in ["Engine", "Adapter", "Device"] {
            for form in [format!("clock: {other}"), format!("clock: Some({other})")] {
                assert!(!text.contains(&form), "every time is virtual: {text}");
            }
        }
        timed += text.matches("clock: Virtual").count();
        timed += text.matches("clock: Some(Virtual)").count();
    }
    // The text has the form the check reads: the clocks of the timed lines are seen.
    assert!(timed > 10, "the clocks of the timed lines: {timed}");
    assert!(
        read.events.iter().any(|event| matches!(
            &event.body,
            EventBody::Action(action) if action.role.as_str() == "probe"
                && action.verb.as_str() == "load"
                && action.outcome == ActionOutcome::Issued(LineOutcome::Done)
        )),
        "the image was loaded: {:#?}",
        read.events
    );
    assert_eq!(folded_code(&ran.folder), ExitCode::Clean);
}

/// A test file whose file teardown has a check that fails after `main.off`: its one test passes,
/// the file scope's cleanup failed. A test file whose file setup has a check that fails before
/// `main.on`: neither test runs, each is an error of the failed file setup.
const CLEANUP_FAILS: &str = "\
uses supply main

setup
  main.set voltage=12V limit=2A
  main.on

teardown
  main.off
  expect main.output == on

test Output on
  expect main.output == on
";

const SETUP_FAILS: &str = "\
uses supply main

setup
  expect main.output == on

teardown
  main.off

test First
  expect main.output == off

test Second
  expect main.output == off
";

/// `hbs_cli.md` 7.1 row 3 and the words of 7.1: a file scope's cleanup failure has its line
/// after the tests (`[시뮬레이션 실행] 파일 <경로>: 정리 실패`) and changes neither the verdict
/// nor the exit code (6.2, OD-14); a failed file setup is `파일 준비 실패` on each test it kept
/// from running and on the file's line, and the verdict `오류` gives exit code 2 (the fold's,
/// `hbs_record.md` 6.3). The path is the test file's as given. Slips: the file scope's flags not
/// read (the cleanup failure unseen, the setup failure an error of the body), another word or
/// order, the cleanup failure changing the exit code.
#[test]
fn a_file_scope_that_went_wrong_is_on_the_result_lines() {
    if supervised("streams::example::a_file_scope_that_went_wrong_is_on_the_result_lines") {
        return;
    }
    let write = |name: &'static str, text: &'static str| {
        move |project: &Path| fs::write(project.join("tests").join(name), text).unwrap()
    };
    let cleanup = run_example(
        "cleanup",
        &[r"tests\정리 실패.hbt", "--dut", r"duts\ecu_a.dut.toml"],
        &write("정리 실패.hbt", CLEANUP_FAILS),
    );
    assert_eq!(cleanup.code, Some(0), "{:#?}", cleanup.stderr);
    assert_eq!(
        cleanup.stdout,
        result_lines(
            "ecu_a",
            &[
                "[시뮬레이션 실행] 통과: Output on",
                // The header names the file from the project root (GEN-R-18).
                "[시뮬레이션 실행] 파일 tests/정리 실패.hbt: 정리 실패",
                "[시뮬레이션 실행] 정리 실패: tests/정리 실패.hbt:9 [file/teardown] (fail)",
            ],
            &cleanup.folder
        )
    );
    assert_eq!(folded_code(&cleanup.folder), ExitCode::Clean);
    let setup = run_example(
        "setup",
        &[r"tests\준비 실패.hbt", "--dut", r"duts\ecu_a.dut.toml"],
        &write("준비 실패.hbt", SETUP_FAILS),
    );
    assert_eq!(setup.code, Some(2), "{:#?}", setup.stderr);
    assert_eq!(
        setup.stdout,
        result_lines(
            "ecu_a",
            &[
                "[시뮬레이션 실행] 오류, 파일 준비 실패: First",
                "[시뮬레이션 실행] 오류, 파일 준비 실패: Second",
                "[시뮬레이션 실행] 파일 tests/준비 실패.hbt: 파일 준비 실패",
            ],
            &setup.folder
        )
    );
    assert_eq!(folded_code(&setup.folder), ExitCode::Errored);
}

/// `hbs_cli.md` 8.5 and 20.7 step 9: a `--test` that names no test of the plan is no refusal;
/// the run runs nothing (exit code 3, no test line) and one line on the error stream says why.
/// Slips: the line missing (a mistyped title reads as a run with nothing to do), the run
/// refused, a test run that the selection did not choose.
#[test]
fn a_selection_that_chooses_no_test_says_so() {
    if supervised("streams::example::a_selection_that_chooses_no_test_says_so") {
        return;
    }
    let ran = run_example(
        "selection",
        &[
            r"tests\boot.hbt",
            "--dut",
            r"duts\ecu_a.dut.toml",
            "--test",
            "Boot banner",
        ],
        &|_| {},
    );
    assert_eq!(ran.code, Some(3), "{:#?}", ran.stderr);
    assert_eq!(ran.stdout, result_lines("ecu_a", &[], &ran.folder));
    assert_eq!(
        host_lines(&ran.stderr),
        ["hbs: 선택(--test, --tag)이 아무 테스트도 고르지 않았다"]
    );
    assert_eq!(folded_code(&ran.folder), ExitCode::NothingRan);
}
