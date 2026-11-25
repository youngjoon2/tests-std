//! FX-PORT (FR judgment 96 on the FX-ENG5 request 1), on the simulator and in a rehearsal
//! session: the judging lines a lost port cut in a setup or a body are `not_evaluated(port_lost)`,
//! after the fault `port_lost` and before the scopes are left with the flow `port_lost`, as the
//! lines any other end cut are (FX-ENG5). What stopped the part before the loss keeps its reason;
//! a cleanup the loss skipped has no such line. The record folds: the test is an error (its scope
//! left `port_lost`), the cut lines are its lines and count no check, and no setup failed for
//! them. Before FX-PORT the walk left the scopes without these lines: they were missing from the
//! record. Each test names the old behaviour it catches.

use hbs_engine::*;
use hbs_record::{
    EndState, EventBody, ExitCode, FaultKind, Flow, Mode, RunResult, ScopeKind, VerdictEvent,
    exit_code,
};
use hbs_schema::fixtures::name;
use hbs_schema::{Detail, Nanos, NotEvaluatedReason, ScopeSeg, Verdict};

use super::fx_eng1::{Drive, Driven};
use super::fx_eng4::folded;

/// One test with a level watch: it sets, powers, waits a second (line 7, where the port is
/// lost) and checks; its cleanup powers off (line 10).
const BODY: &str = "uses supply main\n\ntest Body\n  watch always main.voltage in 0V .. 20V\n  main.set voltage=12V limit=2A\n  main.on\n  wait 1 s\n  expect main.output == on\n  teardown\n    main.off\n";
const WATCH: u32 = 4;
const CHECK: u32 = 8;

const PORT_LOST: NotEvaluatedReason = NotEvaluatedReason::PortLost;

fn detail(kind: &str) -> Detail {
    Detail {
        kind: kind.to_owned(),
        text: None,
    }
}

/// The simulator's port is lost at `now`, with `outstanding` the exchange it answers.
fn port_lost(now: Nanos, outstanding: Outstanding) -> Input {
    Input::PortLost {
        detail: detail("stdout_closed"),
        now,
        outstanding,
    }
}

/// The connection of a rehearsal session is lost at `now`, nothing outstanding on it.
fn connection_lost(now: Nanos) -> Input {
    Input::Safety(Box::new(SafetyInput::ConnectionFailed {
        now,
        connection: name("c1"),
        failure: ConnectionFailure::Closed,
        outstanding: Outstanding::None,
        detail: detail("closed"),
    }))
}

/// A run of `text` on the simulator or in a rehearsal session whose port (connection) is lost
/// at its first wait.
fn lost_at_wait(text: &str, rehearsal: bool) -> Driven {
    let (mut drive, started) = if rehearsal {
        Drive::rehearsal(text)
    } else {
        Drive::simulated(text, |_| {})
    };
    let mut waited = false;
    drive.before = Box::new(move |effect, now, _| match effect {
        Effect::WaitUntil { .. } if !waited => {
            waited = true;
            if rehearsal {
                vec![connection_lost(now)]
            } else {
                vec![port_lost(now, Outstanding::None)]
            }
        }
        _ => Vec::new(),
    });
    drive.run(started)
}

/// The verdict lines of a run that are not evaluated for `reason`: line and mode. Each holds
/// nothing (no sample, value, window or time) and no plan it was blocked by.
fn not_evaluated(lines: &[EventBody], reason: NotEvaluatedReason) -> Vec<(u32, Mode)> {
    lines
        .iter()
        .filter_map(|line| match line {
            EventBody::Verdict(verdict) if verdict.verdict == Verdict::NotEvaluated(reason) => {
                assert!(bare(verdict), "{verdict:#?}");
                Some((verdict.step.line, verdict.mode))
            }
            _ => None,
        })
        .collect()
}

fn bare(verdict: &VerdictEvent) -> bool {
    verdict.samples == 0
        && verdict.value.is_none()
        && verdict.window.is_none()
        && verdict.evidence.is_none()
        && verdict.clock.is_none()
        && verdict.unrun.is_none()
}

/// Where the first line `kind` takes stands among the lines.
fn first(lines: &[EventBody], kind: impl Fn(&EventBody) -> bool) -> usize {
    lines
        .iter()
        .position(kind)
        .unwrap_or_else(|| panic!("{lines:#?}"))
}

fn fault_port_lost(line: &EventBody) -> bool {
    matches!(line, EventBody::Fault(fault) if fault.kind == FaultKind::PortLost)
}

fn cut_line(line: &EventBody) -> bool {
    matches!(line, EventBody::Verdict(verdict) if verdict.verdict == Verdict::NotEvaluated(PORT_LOST))
}

fn test_left(line: &EventBody) -> bool {
    matches!(line, EventBody::Leave(leave) if leave.scope == ScopeKind::Test)
}

/// The exit code of a run a lost port cut: 2, or 4 where an end state of a bench-shaped run is
/// not confirmed.
fn cut_code(result: &RunResult, rehearsal: bool) -> ExitCode {
    let unconfirmed = result
        .end_states
        .iter()
        .any(|end| end.state != EndState::Confirmed);
    if rehearsal && unconfirmed {
        ExitCode::Unconfirmed
    } else {
        ExitCode::Errored
    }
}

/// Acceptance 1: the simulator's port lost, and the connection of a rehearsal session lost,
/// during the wait of the body. The check after the wait (line 8) and the level watch the loss
/// did not close (line 4) are `not_evaluated(port_lost)`, after the fault and before the test is
/// left `port_lost`; no `run_end` line (the fault says the end); no cleanup is sent. The record
/// folds: the test an error, no end as its reason (a lost port is said by its own line and
/// flow), the two lines its lines with no check counted; exit 2 (4 where the bench-shaped end
/// state is not confirmed). Before FX-PORT neither line was in the record.
#[test]
fn the_lines_a_lost_port_cut_in_the_body_are_not_evaluated_for_it() {
    for rehearsal in [false, true] {
        let driven = lost_at_wait(BODY, rehearsal);
        let lines = &driven.lines;
        let what = format!("rehearsal={rehearsal}");
        let end = if rehearsal {
            RunEnd::Interrupted
        } else {
            RunEnd::PortLost
        };
        assert_eq!(driven.end, Some(end), "{what}: {lines:#?}");
        assert_eq!(
            not_evaluated(lines, PORT_LOST),
            [(CHECK, Mode::Expect), (WATCH, Mode::WatchAlways)],
            "{what}: {lines:#?}"
        );
        assert!(
            !lines
                .iter()
                .any(|line| matches!(line, EventBody::RunEnd(_))),
            "{what}: {lines:#?}"
        );
        let fault = first(lines, fault_port_lost);
        let cut = first(lines, cut_line);
        let left = first(lines, test_left);
        assert!(fault < cut && cut < left, "{what}: {lines:#?}");
        let EventBody::Leave(leave) = &lines[left] else {
            unreachable!();
        };
        assert_eq!(leave.flow, Flow::PortLost, "{what}");
        assert!(
            !driven.calls.iter().any(|call| call.member == name("off")
                && call
                    .step
                    .as_ref()
                    .is_some_and(|step| step.path.contains(&ScopeSeg::Teardown))),
            "{what}: no cleanup after a lost port"
        );
        let result = folded(lines, rehearsal);
        let [test] = result.tests.as_slice() else {
            panic!("{:#?}", result.tests);
        };
        assert_eq!(
            (test.verdict, test.cut_by, test.checks, test.setup_failed),
            (Verdict::Error, None, 0, false),
            "{what}"
        );
        assert_eq!(
            test.lines
                .iter()
                .filter(|line| line.verdict == Verdict::NotEvaluated(PORT_LOST))
                .map(|line| line.step.line)
                .collect::<Vec<_>>(),
            [CHECK, WATCH],
            "{what}"
        );
        assert_eq!(result.faults, [FaultKind::PortLost], "{what}");
        assert_eq!(exit_code(&result), cut_code(&result, rehearsal), "{what}");
    }
}

/// The port lost during the wait of a setup (line 7) on the simulator: the rest of the setup
/// (the check of line 8), the test's watch (line 4) and its body (the check of line 10) are
/// `not_evaluated(port_lost)`. The test is an error, and no setup failed: the lines the loss cut
/// are no failure (the fold rule FX-ENG5's property model found missing for a lost port). Before
/// FX-PORT none of the three lines was in the record.
#[test]
fn the_lines_a_lost_port_cut_in_a_setup_fail_no_setup() {
    let text = "uses supply main\n\ntest Setup\n  watch always main.voltage in 0V .. 20V\n  setup\n    main.set voltage=12V limit=2A\n    wait 1 s\n    expect main.output == off\n  main.on\n  expect main.output == on\n  teardown\n    main.off\n";
    let driven = lost_at_wait(text, false);
    let lines = &driven.lines;
    assert_eq!(driven.end, Some(RunEnd::PortLost));
    assert_eq!(
        not_evaluated(lines, PORT_LOST),
        [
            (8, Mode::Expect),
            (4, Mode::WatchAlways),
            (10, Mode::Expect)
        ],
        "{lines:#?}"
    );
    assert!(first(lines, fault_port_lost) < first(lines, cut_line));
    let result = folded(lines, false);
    let [test] = result.tests.as_slice() else {
        panic!("{:#?}", result.tests);
    };
    assert_eq!(
        (test.verdict, test.setup_failed, test.checks),
        (Verdict::Error, false, 0)
    );
    assert_eq!(test.lines.len(), 3);
}

/// What stopped the part before the loss keeps its reason (FX-ENG2's rule for a stop): the
/// `always` of line 7 is violated at the window's first sample, and the body waits for the other
/// reads of that instant; the port is lost while the read of line 8 is outstanding. The read is
/// `unknown`, and the lines left (line 8 of the window, the check of line 9) are
/// `not_evaluated(earlier_failure)`, not of the lost port. A cut that took every line for the
/// loss would say `port_lost` of lines a failure had already stopped.
#[test]
fn a_failure_before_the_lost_port_keeps_its_reason_for_the_lines_it_stopped() {
    let text = "uses supply main\n\ntest Window\n  main.set voltage=12V limit=2A\n  main.on\n    within 1 s\n      always main.output == off\n      always main.voltage in 11 V .. 13 V\n  expect main.output == on\n  teardown\n    main.off\n";
    let (mut drive, started) = Drive::simulated(text, |_| {});
    let mut asked = false;
    drive.before = Box::new(move |effect, now, _| match effect {
        Effect::Call { call, .. }
            if !asked
                && call.parts().member == name("voltage")
                && call.parts().cause == CallCause::Window =>
        {
            asked = true;
            vec![port_lost(
                now,
                Outstanding::Written(UnknownCause::ReplyLost),
            )]
        }
        _ => Vec::new(),
    });
    let driven = drive.run(started);
    let lines = &driven.lines;
    assert_eq!(driven.end, Some(RunEnd::PortLost));
    assert!(
        lines.iter().any(|line| matches!(line, EventBody::Verdict(v)
            if v.step.line == 7 && v.verdict == Verdict::Fail)),
        "{lines:#?}"
    );
    assert_eq!(
        not_evaluated(lines, NotEvaluatedReason::EarlierFailure),
        [(8, Mode::Always), (9, Mode::Expect)],
        "{lines:#?}"
    );
    assert!(not_evaluated(lines, PORT_LOST).is_empty(), "{lines:#?}");
    let result = folded(lines, false);
    assert_eq!(result.tests[0].verdict, Verdict::Error);
}

/// The port lost while the cleanup's `main.off` (line 10) is answered: the body ran to its end,
/// so nothing of it is left, and a cleanup the loss skipped has no not-evaluated line (as after
/// any other end, `hbs_engine.md` 17.12.3). The record folds: the body's verdict stands, the
/// cleanup failed. Catches a cut that writes the cleanup's lines.
#[test]
fn a_port_lost_in_a_cleanup_cuts_no_line_of_it() {
    let text = "uses supply main\n\ntest Cleanup\n  main.set voltage=12V limit=2A\n  main.on\n  expect main.output == on\n  teardown\n    main.off\n    expect main.output == off\n";
    let (mut drive, started) = Drive::simulated(text, |_| {});
    let mut asked = false;
    drive.before = Box::new(move |effect, now, _| match effect {
        Effect::Call { call, .. }
            if !asked
                && call.parts().member == name("off")
                && call
                    .parts()
                    .step
                    .as_ref()
                    .is_some_and(|step| step.path.contains(&ScopeSeg::Teardown)) =>
        {
            asked = true;
            vec![port_lost(
                now,
                Outstanding::Written(UnknownCause::ReplyLost),
            )]
        }
        _ => Vec::new(),
    });
    let driven = drive.run(started);
    let lines = &driven.lines;
    assert_eq!(driven.end, Some(RunEnd::PortLost));
    assert!(not_evaluated(lines, PORT_LOST).is_empty(), "{lines:#?}");
    assert!(
        !lines
            .iter()
            .any(|line| matches!(line, EventBody::Verdict(v) if v.step.line == 9)),
        "{lines:#?}"
    );
    let result = folded(lines, false);
    let [test] = result.tests.as_slice() else {
        panic!("{:#?}", result.tests);
    };
    assert_eq!((test.verdict, test.cleanup_failed), (Verdict::Pass, true));
}

/// The port lost during the wait of a file setup: the file setup's check (line 6) is
/// `not_evaluated(port_lost)` in the file's scope, and the file's tests fail with the file setup
/// as before FX-PORT (a lost port is a failure of the file setup in the record, FX-ENG4). The
/// record folds. Before FX-PORT the check was missing from the record.
#[test]
fn a_port_lost_in_a_file_setup_cuts_its_line_and_fails_its_tests_as_before() {
    let text = "uses supply main\n\nsetup\n  main.set voltage=12V limit=2A\n  wait 1 s\n  expect main.output == off\n\ntest First\n  expect main.output == off\n\ntest Second\n  expect main.output == off\n";
    let driven = lost_at_wait(text, false);
    let lines = &driven.lines;
    assert_eq!(driven.end, Some(RunEnd::PortLost));
    assert_eq!(
        not_evaluated(lines, PORT_LOST),
        [(6, Mode::Expect)],
        "{lines:#?}"
    );
    let cut = first(lines, cut_line);
    let EventBody::Verdict(verdict) = &lines[cut] else {
        unreachable!();
    };
    assert_eq!(verdict.step.path, [ScopeSeg::File, ScopeSeg::Setup]);
    assert!(first(lines, fault_port_lost) < cut);
    let result = crate::lines::folded(lines);
    assert_eq!(result.tests.len(), 2);
    assert!(result.tests.iter().all(|test| test.file_setup_failed));
    let setup = result.files[0]
        .setup
        .as_ref()
        .unwrap_or_else(|| panic!("{:#?}", result.files));
    assert_eq!(
        setup
            .lines
            .iter()
            .map(|line| (line.step.line, line.verdict))
            .collect::<Vec<_>>(),
        [(6, Verdict::NotEvaluated(PORT_LOST))]
    );
}
