//! FX-STOP (FR judgment D-1, FR-FNA-2, FR-FNA-3): what the engine records of a person's stop
//! on the simulator. The record says the stop it accepted (first or second, where, when, on
//! which clock), the rest of what the stop cut is not evaluated, and the selected tests it left
//! unrun are `not_run` lines; the record folds, the cut test is aborted with the stop's kind
//! and the run exits 2. Each test names the old behaviour it catches.

use hbs_engine::*;
use hbs_record::fixtures::events_pass;
use hbs_record::{
    Event, EventBody, ExitCode, NotRunReason, RECORD_VERSION, RunResult, StopKind, exit_code, fold,
};
use hbs_schema::fixtures::name;
use hbs_schema::{ClockName, NotEvaluatedReason, ScopeSeg, Source, Verdict};

use super::fx_eng1::{Drive, Driven, control};

/// Two tests; the first has a step after its `main.on`, which a stop there leaves unentered.
const TWO: &str = "uses supply main\n\ntest First\n  main.set voltage=12V limit=2A\n  main.on\n  step Later\n    expect main.output == on\n  teardown\n    main.off\n\ntest Second\n  expect main.output == off\n";

/// The same tests behind a setup that checks a line, and a file setup in front of them.
const SETUP: &str = "uses supply main\n\ntest First\n  setup\n    main.set voltage=12V limit=2A\n    expect main.output == off\n  main.on\n  step Later\n    expect main.output == on\n  teardown\n    main.off\n\ntest Second\n  expect main.output == off\n";
const FILE_SETUP: &str = "uses supply main\n\nsetup\n  main.set voltage=12V limit=2A\n  expect main.output == off\n\ntest First\n  expect main.output == off\n\ntest Second\n  expect main.output == off\n";

/// A run on the simulator whose `n` stops are put to the engine just before the answer to the
/// first call of `member`.
fn stopped(text: &str, member: &str, stops: usize) -> Driven {
    let (mut drive, started) = Drive::simulated(text, |_| {});
    let member = name(member);
    let mut left = stops;
    drive.before = Box::new(move |effect, now, _| match effect {
        Effect::Call { call, .. } if left > 0 && call.parts().member == member => {
            let inputs = (0..left)
                .map(|_| control(SessionControl::Stop, now))
                .collect();
            left = 0;
            inputs
        }
        _ => Vec::new(),
    });
    drive.run(started)
}

/// The fold of the driven lines behind a header of this record version and before the tail
/// the host writes.
fn folded(lines: &[EventBody]) -> RunResult {
    let Some(EventBody::Header(mut header)) = events_pass().into_iter().next().map(|e| e.body)
    else {
        panic!("events_pass() has no header");
    };
    header.record = RECORD_VERSION;
    let bodies = std::iter::once(EventBody::Header(header))
        .chain(lines.iter().cloned())
        .chain(std::iter::once(EventBody::Tail));
    let events: Vec<Event> = bodies
        .zip(0u64..)
        .map(|(body, n)| Event {
            n,
            source: Source::Simulated,
            body,
            redacted: None,
        })
        .collect();
    match fold(&events) {
        Ok(result) => result,
        Err(error) => panic!("the stopped record does not fold: {error:?}\n{lines:#?}"),
    }
}

fn stops(lines: &[EventBody]) -> Vec<(StopKind, Option<u32>)> {
    lines
        .iter()
        .filter_map(|line| match line {
            EventBody::Stop(stop) => {
                assert_eq!(stop.clock, ClockName::Virtual);
                Some((stop.kind, stop.step.as_ref().map(|step| step.line)))
            }
            _ => None,
        })
        .collect()
}

fn not_run(lines: &[EventBody]) -> Vec<(u32, String)> {
    lines
        .iter()
        .filter_map(|line| match line {
            EventBody::NotRun(test) => {
                assert_eq!(test.reason, NotRunReason::Stopped);
                assert_eq!(test.step.path.len(), 2);
                Some((test.step.line, test.title.clone()))
            }
            _ => None,
        })
        .collect()
}

/// FR-FNA-2, FR-FNA-3: a first stop while `main.on` is outstanding. The old engine wrote no
/// line of the stop and nothing of the second test: the record folded `pass`-less test 1 to
/// 미평가 and exit 0, the second test vanished; and its not-evaluated line of the step it left
/// unentered made the fold refuse the record. Now the stop stands at `main.on` (line 5), the
/// cleanup runs, test 2 is unrun, and the record folds: aborted (stop), exit 2. The line the
/// stop left unentered is not evaluated with the reason `stopped` (FX-ENG2, FR judgment D-1):
/// FX-STOP wrote `earlier_error`, an error that never came.
#[test]
fn a_first_stop_records_itself_cleans_up_and_leaves_the_next_test_unrun() {
    let driven = stopped(TWO, "on", 1);
    assert_eq!(driven.end, Some(RunEnd::Interrupted));
    assert_eq!(stops(&driven.lines), [(StopKind::Stop, Some(5))]);
    assert!(driven.calls.iter().any(|call| call.member == name("off")));
    assert_eq!(not_run(&driven.lines), [(11, "Second".to_owned())]);
    let unentered = driven.lines.iter().any(|line| {
        matches!(line, EventBody::Verdict(v) if v.step.line == 7
            && v.step.path == [ScopeSeg::File, ScopeSeg::Test(1), ScopeSeg::Step(1)]
            && v.verdict == Verdict::NotEvaluated(NotEvaluatedReason::Stopped))
    });
    assert!(unentered, "{:#?}", driven.lines);
    let result = folded(&driven.lines);
    assert_eq!(result.tests.len(), 1);
    assert_eq!(result.tests[0].verdict, Verdict::Aborted);
    assert_eq!(result.tests[0].stopped, Some(StopKind::Stop));
    assert_eq!(result.not_run.len(), 1);
    assert_eq!(exit_code(&result), ExitCode::Errored);
}

/// A second stop cancels the call and skips the cleanup (design 7). The old engine wrote no line
/// of either stop, and the simulator path left the scopes without any line of the second test.
/// Now both stops are lines, no `main.off` is sent, test 2 is unrun, and the reason is the second
/// stop.
#[test]
fn a_second_stop_records_both_stops_skips_the_cleanup_and_leaves_the_next_test_unrun() {
    let driven = stopped(TWO, "on", 2);
    assert_eq!(driven.end, Some(RunEnd::Interrupted));
    assert_eq!(
        stops(&driven.lines),
        [(StopKind::Stop, Some(5)), (StopKind::SecondStop, Some(5))]
    );
    assert!(!driven.calls.iter().any(|call| call.member == name("off")));
    assert_eq!(not_run(&driven.lines), [(11, "Second".to_owned())]);
    let result = folded(&driven.lines);
    assert_eq!(result.tests[0].verdict, Verdict::Aborted);
    assert_eq!(result.tests[0].stopped, Some(StopKind::SecondStop));
    assert_eq!(exit_code(&result), ExitCode::Errored);
}

/// A stop in a test's setup cuts the test before its body. The old fold made it an error with
/// 준비 실패 out of the lines the stop left; now it is aborted and no setup failed.
#[test]
fn a_stop_in_the_setup_aborts_the_test_and_fails_no_setup() {
    let driven = stopped(SETUP, "set", 1);
    assert_eq!(stops(&driven.lines), [(StopKind::Stop, Some(5))]);
    assert!(!driven.calls.iter().any(|call| call.member == name("on")));
    let result = folded(&driven.lines);
    assert_eq!(result.tests[0].verdict, Verdict::Aborted);
    assert!(!result.tests[0].setup_failed);
    assert_eq!(result.not_run.len(), 1);
    assert_eq!(exit_code(&result), ExitCode::Errored);
}

/// A stop in the file's setup. The old engine wrote every test of the file `file_setup_failed`
/// (an error each, 파일 준비 실패) though nothing failed; now the file setup did not fail and both
/// tests are unrun.
#[test]
fn a_stop_in_the_file_setup_leaves_its_tests_unrun_not_failed() {
    let driven = stopped(FILE_SETUP, "set", 1);
    assert_eq!(stops(&driven.lines), [(StopKind::Stop, Some(4))]);
    assert_eq!(
        not_run(&driven.lines),
        [(7, "First".to_owned()), (10, "Second".to_owned())]
    );
    let result = folded(&driven.lines);
    assert!(result.tests.is_empty());
    assert!(!result.files[0].setup_failed);
    assert_eq!(exit_code(&result), ExitCode::Errored);
}
