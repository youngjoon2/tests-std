//! The context of a line decides what a failure does (description document, section 5.5, design
//! 6.6): the process-free cases `setup_expect_fails`, `teardown_expect_fails`,
//! `teardown_action_fails` and `earlier_error`, and an error inside a window of the body. The
//! verdict of each test is read from the lines folded as a record (`hbs_record::fold`).

use hbs_bench::fixtures::{dut_board_a, sim_board_a};
use hbs_catalog::fixtures::registry_std;
use hbs_engine::{CallCause, CallParts, CallReply, Input};
use hbs_plan::fixtures::runnable_pass;
use hbs_record::{Flow, LineOutcome, Mode, ReadCause};
use hbs_schema::{Nanos, NotEvaluatedReason, Origin, ScopeSeg, StepRef, Verdict};

use crate::harness::{Hooked, Ran, Twin, detail as port_detail, drive, engine, point, started};
use crate::lines::{
    In, Judged, P, SECOND, assert_lines, at, checked, detail, done, enter, flows, interval, issued,
    leave, not_evaluated, read_one, runnable_of, safe_plan, safed, set_12_2, setpoint, span,
    tests_of, verdict, verdicts, wait, word,
};

const EARLIER_ERROR: Verdict = Verdict::NotEvaluated(NotEvaluatedReason::EarlierError);

/// Runs `text` against `board_a` on the twin (no model); `failing` names a call that answers
/// `failed` the first time it is made in the context `cause`.
fn run(text: &str, failing: Option<(&'static str, CallCause)>) -> Ran {
    let registry = registry_std();
    let dut = dut_board_a();
    let plan = runnable_of(text, &registry, &dut);
    let mut engine = engine(plan, &registry, &dut);
    let mut failed = false;
    let twin = Twin::new(&registry, &dut, None).on_call(move |call: &CallParts, now: Nanos| {
        let hit = failing
            .is_some_and(|(member, cause)| call.member.as_str() == member && call.cause == cause);
        if hit && !failed {
            failed = true;
            return Hooked::Instead(Input::Reply {
                serial: call.serial,
                reply: CallReply::Failed {
                    detail: port_detail("failed", None),
                },
                at: point(now),
            });
        }
        Hooked::Twin
    });
    let mut twin = twin;
    drive(&mut engine, started(&["main"]), &mut twin)
}

const SETUP_FAILS: &str = "\
uses supply main

test Setup check fails
  setup
    main.set voltage=12V limit=2A
    expect main.output == on
  main.on
    within 1 s
      expect main.current in 0.1 A .. 0.5 A
  expect main.output == on
  teardown
    main.off
";

/// `setup_expect_fails`: a check of the setup that fails stops the setup; the body does not run
/// and its judging lines are not evaluated (an earlier error); the teardown runs. The test errs
/// with a failed setup.
#[test]
fn setup_expect_fails_stops_before_the_body() {
    let ran = run(SETUP_FAILS, None);
    let mut expected = vec![
        safe_plan("main", LineOutcome::Done, None),
        enter(at(3, In::Body(1)), "Setup check fails", 0),
        set_12_2(at(5, In::Setup(1)), 0),
        read_one(
            Some(at(6, In::Setup(1))),
            "output",
            ReadCause::Line,
            0,
            word("off"),
            Origin::SetpointReadback,
        ),
        checked(
            at(6, In::Setup(1)),
            0,
            word("off"),
            Origin::SetpointReadback,
            Verdict::Fail,
        ),
        not_evaluated(at(9, In::Body(1)), Mode::Expect, EARLIER_ERROR),
        not_evaluated(at(10, In::Body(1)), Mode::Expect, EARLIER_ERROR),
        done(at(12, In::Teardown(1)), "off", Vec::new(), 0),
        leave(at(3, In::Body(1)), Flow::StoppedOnError, 0),
    ];
    expected.extend(safed(0));
    assert_lines(&ran.lines, &expected, "setup_expect_fails");
    assert_eq!(ran.members(), ["set", "output", "off", "output"]);
    assert_eq!(tests_of(&ran.lines), [(Verdict::Error, true, false)]);
}

const TEARDOWN_CHECK_FAILS: &str = "\
uses supply main

test Teardown check fails
  setup
    main.set voltage=12V limit=2A
  main.on
  expect main.output == on
  teardown
    main.off
    expect main.output == on
    main.off
";

/// `teardown_expect_fails`: the body passes; a failing check of the teardown is a cleanup
/// failure only: the teardown goes on, and neither the verdict nor the flow changes.
#[test]
fn teardown_expect_fails_is_a_cleanup_failure() {
    let ran = run(TEARDOWN_CHECK_FAILS, None);
    let mut expected = vec![
        safe_plan("main", LineOutcome::Done, None),
        enter(at(3, In::Body(1)), "Teardown check fails", 0),
        set_12_2(at(5, In::Setup(1)), 0),
        setpoint(
            at(6, In::Body(1)),
            0,
            crate::lines::v(12, 0),
            crate::lines::a(2, 0),
        ),
        done(at(6, In::Body(1)), "on", Vec::new(), 0),
        read_one(
            Some(at(7, In::Body(1))),
            "output",
            ReadCause::Line,
            0,
            word("on"),
            Origin::SetpointReadback,
        ),
        checked(
            at(7, In::Body(1)),
            0,
            word("on"),
            Origin::SetpointReadback,
            Verdict::Pass,
        ),
        done(at(9, In::Teardown(1)), "off", Vec::new(), 0),
        read_one(
            Some(at(10, In::Teardown(1))),
            "output",
            ReadCause::Line,
            0,
            word("off"),
            Origin::SetpointReadback,
        ),
        checked(
            at(10, In::Teardown(1)),
            0,
            word("off"),
            Origin::SetpointReadback,
            Verdict::Fail,
        ),
        done(at(11, In::Teardown(1)), "off", Vec::new(), 0),
        leave(at(3, In::Body(1)), Flow::RanToEnd, 0),
    ];
    expected.extend(safed(0));
    assert_lines(&ran.lines, &expected, "teardown_expect_fails");
    assert_eq!(tests_of(&ran.lines), [(Verdict::Pass, false, true)]);
}

const TEARDOWN_ACTION_FAILS: &str = "\
uses supply main

test Teardown action fails
  setup
    main.set voltage=12V limit=2A
  main.on
  expect main.output == on
  teardown
    main.off
      within 1 s
        expect main.output == off
    expect main.output == on
";

/// `teardown_action_fails`: an action of the teardown that fails opens no window: its judging
/// line is not evaluated (an earlier error) and the next node runs. The verdict stays; the
/// cleanup failed (section 15, 18).
#[test]
fn teardown_action_fails_keeps_the_verdict() {
    let ran = run(TEARDOWN_ACTION_FAILS, Some(("off", CallCause::Line)));
    let mut expected = vec![
        safe_plan("main", LineOutcome::Done, None),
        enter(at(3, In::Body(1)), "Teardown action fails", 0),
        set_12_2(at(5, In::Setup(1)), 0),
        setpoint(
            at(6, In::Body(1)),
            0,
            crate::lines::v(12, 0),
            crate::lines::a(2, 0),
        ),
        done(at(6, In::Body(1)), "on", Vec::new(), 0),
        read_one(
            Some(at(7, In::Body(1))),
            "output",
            ReadCause::Line,
            0,
            word("on"),
            Origin::SetpointReadback,
        ),
        checked(
            at(7, In::Body(1)),
            0,
            word("on"),
            Origin::SetpointReadback,
            Verdict::Pass,
        ),
        issued(
            at(9, In::Teardown(1)),
            "off",
            Vec::new(),
            Some(span(0, 0)),
            LineOutcome::Failed,
            detail("failed", None),
        ),
        not_evaluated(at(11, In::Teardown(1)), Mode::Expect, EARLIER_ERROR),
        read_one(
            Some(at(12, In::Teardown(1))),
            "output",
            ReadCause::Line,
            0,
            word("on"),
            Origin::SetpointReadback,
        ),
        checked(
            at(12, In::Teardown(1)),
            0,
            word("on"),
            Origin::SetpointReadback,
            Verdict::Pass,
        ),
        leave(at(3, In::Body(1)), Flow::RanToEnd, 0),
    ];
    expected.extend(safed(0));
    assert_lines(&ran.lines, &expected, "teardown_action_fails");
    assert_eq!(tests_of(&ran.lines), [(Verdict::Pass, false, true)]);
}

const ACTION_FAILS: &str = "\
uses supply main

test An action fails
  setup
    main.set voltage=12V limit=2A
  main.on
    within 1 s
      expect main.current in 0.1 A .. 0.5 A
  expect main.output == on
  teardown
    main.off
";

/// `earlier_error`: an action of the body that fails stops the body: its window does not open,
/// the judging lines that do not run are not evaluated (an earlier error), the teardown runs and
/// the test errs.
#[test]
fn earlier_error_stops_the_body() {
    let ran = run(ACTION_FAILS, Some(("on", CallCause::Line)));
    let mut expected = vec![
        safe_plan("main", LineOutcome::Done, None),
        enter(at(3, In::Body(1)), "An action fails", 0),
        set_12_2(at(5, In::Setup(1)), 0),
        setpoint(
            at(6, In::Body(1)),
            0,
            crate::lines::v(12, 0),
            crate::lines::a(2, 0),
        ),
        issued(
            at(6, In::Body(1)),
            "on",
            Vec::new(),
            Some(span(0, 0)),
            LineOutcome::Failed,
            detail("failed", None),
        ),
        not_evaluated(at(8, In::Body(1)), Mode::Expect, EARLIER_ERROR),
        not_evaluated(at(9, In::Body(1)), Mode::Expect, EARLIER_ERROR),
        done(at(11, In::Teardown(1)), "off", Vec::new(), 0),
        leave(at(3, In::Body(1)), Flow::StoppedOnError, 0),
    ];
    expected.extend(safed(0));
    assert_lines(&ran.lines, &expected, "earlier_error");
    assert_eq!(tests_of(&ran.lines), [(Verdict::Error, false, false)]);
}

fn pass_step(line: u32) -> StepRef {
    StepRef {
        input: hbs_script::fixtures::digest_pass(),
        line,
        path: vec![ScopeSeg::File, ScopeSeg::Test(1)],
    }
}

/// A sample read of the body that does not end `done` is an error of its line at once (the
/// samples before it are its evidence): the other reads of that instant are not made, the lines
/// that do not run are not evaluated, the body stops.
#[test]
fn an_error_in_a_window_of_the_body_stops_at_once() {
    let registry = registry_std();
    let dut = dut_board_a();
    let mut engine = engine(runnable_pass(), &registry, &dut);
    let model = sim_board_a();
    let twin = Twin::new(&registry, &dut, Some(&model)).on_call(|call: &CallParts, now: Nanos| {
        if call.member.as_str() == "current" && now == Nanos(2 * P) {
            return Hooked::Instead(Input::Reply {
                serial: call.serial,
                reply: CallReply::NotSent {
                    detail: port_detail("not_sent", Some("port closed")),
                },
                at: point(now),
            });
        }
        Hooked::Twin
    });
    let mut twin = twin;
    let ran = drive(&mut engine, started(&["main"]), &mut twin);
    let judged = verdicts(&ran.lines);
    let expected = [
        verdict(
            pass_step(9),
            Mode::Expect,
            Judged {
                window: Some(span(0, SECOND)),
                evidence: Some(interval(0, P)),
                value: None,
                origin: None,
                samples: 2,
                gap: Some(P),
                verdict: Verdict::Error,
            },
        ),
        not_evaluated(pass_step(10), Mode::Always, EARLIER_ERROR),
        not_evaluated(pass_step(12), Mode::Expect, EARLIER_ERROR),
    ];
    let expected: Vec<_> = expected
        .iter()
        .map(|line| match line {
            hbs_record::EventBody::Verdict(verdict) => verdict,
            _ => unreachable!(),
        })
        .collect();
    assert_eq!(judged, expected);
    assert_eq!(flows(&ran.lines), [Flow::StoppedOnError]);
    assert_eq!(
        ran.members(),
        [
            "set", "setpoint", "on", "current", "voltage", "current", "voltage", "current", "off",
            "output"
        ]
    );
    assert_eq!(tests_of(&ran.lines), [(Verdict::Error, false, false)]);
}

const LATE_WAIT: &str = "\
uses supply main

test Waits
  wait 100 ms
  wait 0 s
  main.off
";

/// A wait line holds the engine clock from the start of the wait to the instant the time was
/// reached, and how much later than asked that was. A wait of zero does not wait.
#[test]
fn a_wait_records_how_late_its_time_was_reached() {
    let registry = registry_std();
    let dut = dut_board_a();
    let plan = runnable_of(LATE_WAIT, &registry, &dut);
    let mut engine = engine(plan, &registry, &dut);
    let mut twin = Twin::new(&registry, &dut, None).on_wait(|at, _| {
        Some(Input::TimeReached {
            now: Nanos(at.0 + 7),
        })
    });
    let ran = drive(&mut engine, started(&["main"]), &mut twin);
    let mut expected = vec![
        safe_plan("main", LineOutcome::Done, None),
        enter(at(3, In::Body(1)), "Waits", 0),
        wait(at(4, In::Body(1)), 0, P + 7, 7),
        wait(at(5, In::Body(1)), P + 7, P + 7, 0),
        done(at(6, In::Body(1)), "off", Vec::new(), P + 7),
        leave(at(3, In::Body(1)), Flow::RanToEnd, P + 7),
    ];
    expected.extend(safed(P + 7));
    assert_lines(&ran.lines, &expected, "late wait");
    let waits = ran
        .asked
        .iter()
        .filter(|asked| matches!(asked, crate::harness::Asked::Wait(_)))
        .count();
    assert_eq!(waits, 1, "a wait of zero asks for no time");
}
