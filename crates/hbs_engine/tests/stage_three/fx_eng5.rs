//! FX-ENG5 (FR judgment 96 on the FX-END requests 3a and 3b), on the simulator and in a
//! rehearsal session:
//!
//! - **A later end.** An end accepted after the run's end that skips what the walk had left (a
//!   "make safe" during the cleanup of a person's first stop) has its `run_end` line too, where
//!   it found the walk; the same end once; an end that came when nothing was left to skip (the
//!   safety sequence of an earlier end under way) has none. The fold keeps the first end as the
//!   test's reason and reads the skipped cleanup as a failed one.
//! - **The lines an end cut.** The judging lines an end other than a person's stop cut in a
//!   setup or a body (and the test's watches it did not close, or did not arm) are
//!   `not_evaluated` with that end as the reason, after its line; what stopped the part before the
//!   end came keeps its reason (FX-ENG2's rule for a stop).
//!
//! Each test names the old behaviour it catches.

use hbs_engine::*;
use hbs_plan::{ImageFact, ImageState};
use hbs_record::{
    EndState, EventBody, ExitCode, Mode, NotRunReason, RunEndEvent, RunResult, StopKind,
    VerdictEvent, exit_code,
};
use hbs_schema::fixtures::{digest, name};
use hbs_schema::{
    AddressRange, Detail, Nanos, NotEvaluatedReason, Origin, ScopeSeg, TimeSpan, Value, Verdict,
};

use super::fx_eng1::{Drive, Driven, control};
use super::fx_eng4::{folded, session};
use crate::harness::{Hooked, observed};

/// One test with a level watch: it sets, powers, waits a second (line 7, where the ends come)
/// and checks; its cleanup powers off (line 10).
const BODY: &str = "uses supply main\n\ntest Body\n  watch always main.voltage in 0V .. 20V\n  main.set voltage=12V limit=2A\n  main.on\n  wait 1 s\n  expect main.output == on\n  teardown\n    main.off\n";
const WATCH: u32 = 4;
const WAIT: u32 = 7;
const CHECK: u32 = 8;
const CLEANUP: u32 = 10;

/// An input put to the run at its time then.
type Put = Box<dyn Fn(Nanos) -> Input>;

/// The `run_end` lines of a run: reason and line.
fn ends(lines: &[EventBody]) -> Vec<(NotRunReason, Option<u32>)> {
    lines
        .iter()
        .filter_map(|line| match line {
            EventBody::RunEnd(end) => Some((end.reason, end.step.as_ref().map(|s| s.line))),
            _ => None,
        })
        .collect()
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

/// Where the first line of `kind` stands among the lines.
fn first(lines: &[EventBody], kind: impl Fn(&EventBody) -> bool) -> usize {
    lines
        .iter()
        .position(kind)
        .unwrap_or_else(|| panic!("{lines:#?}"))
}

fn test_left(line: &EventBody) -> bool {
    matches!(line, EventBody::Leave(leave) if leave.scope == hbs_record::ScopeKind::Test)
}

/// The exit code of a run the end cut: 2, or 4 where an end state of a bench-shaped run is not
/// confirmed.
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

/// A run of `text` that is put `first` at its first wait and each of `then` at the call of the
/// cleanup's `main.off`.
fn ended_twice(text: &str, rehearsal: bool, first: Put, then: Vec<Put>) -> Driven {
    let (mut drive, started) = if rehearsal {
        Drive::rehearsal(text)
    } else {
        Drive::simulated(text, |_| {})
    };
    let mut waited = false;
    let mut cleaned = false;
    drive.before = Box::new(move |effect, now, _| match effect {
        Effect::WaitUntil { .. } if !waited => {
            waited = true;
            vec![first(now)]
        }
        Effect::Call { call, .. }
            if !cleaned
                && call.parts().member == name("off")
                && call
                    .parts()
                    .step
                    .as_ref()
                    .is_some_and(|step| step.path.contains(&ScopeSeg::Teardown)) =>
        {
            cleaned = true;
            then.iter().map(|put| put(now)).collect()
        }
        _ => Vec::new(),
    });
    drive.run(started)
}

fn stop(now: Nanos) -> Input {
    control(SessionControl::Stop, now)
}

fn make_safe(now: Nanos) -> Input {
    control(SessionControl::Safety, now)
}

/// FX-END request 3a: a person's first stop during the wait, then "make safe" while the cleanup
/// it let run powers off, on the simulator and in a rehearsal session. Both ends have their
/// line: the stop at the wait, the `run_end` of "make safe" in the teardown (line 10), before the
/// test is left. The fold keeps the stop as the test's reason (중단(정지)), and the skipped cleanup
/// is a failed cleanup of `safety_requested`; the run exits 2 (4 where the bench-shaped end state
/// is not confirmed). The stop cut the check after the wait (`not_evaluated(stopped)`). Before
/// FX-ENG5 the record had no line of "make safe": the cleanup's skip folded as nothing failed.
#[test]
fn a_make_safe_in_the_cleanup_of_a_first_stop_is_said_and_fails_the_cleanup() {
    for rehearsal in [false, true] {
        let driven = ended_twice(BODY, rehearsal, Box::new(stop), vec![Box::new(make_safe)]);
        let lines = &driven.lines;
        assert_eq!(driven.end, Some(RunEnd::Interrupted), "{lines:#?}");
        let stops: Vec<_> = lines
            .iter()
            .filter_map(|line| match line {
                EventBody::Stop(stop) => Some((stop.kind, stop.step.as_ref().map(|s| s.line))),
                _ => None,
            })
            .collect();
        assert_eq!(stops, [(StopKind::Stop, Some(WAIT))], "{lines:#?}");
        // One line of the later end, no `run_error` beside it: "make safe" named its emergency.
        assert_eq!(
            ends(lines),
            [(NotRunReason::SafetyRequested, Some(CLEANUP))],
            "rehearsal={rehearsal}: {lines:#?}"
        );
        let said = first(lines, |line| matches!(line, EventBody::RunEnd(_)));
        let RunEndEvent { step, .. } = match &lines[said] {
            EventBody::RunEnd(end) => end.clone(),
            _ => unreachable!(),
        };
        assert_eq!(
            step.map(|step| step.path),
            Some(vec![ScopeSeg::File, ScopeSeg::Test(1), ScopeSeg::Teardown])
        );
        assert!(first(lines, |line| matches!(line, EventBody::Stop(_))) < said);
        assert!(said < first(lines, test_left), "{lines:#?}");
        assert_eq!(
            not_evaluated(lines, NotEvaluatedReason::Stopped),
            [(CHECK, Mode::Expect)],
            "{lines:#?}"
        );
        let result = folded(lines, rehearsal);
        let [test] = result.tests.as_slice() else {
            panic!("{:#?}", result.tests);
        };
        assert_eq!(
            (test.verdict, test.stopped, test.cut_by, test.cleanup_failed),
            (
                Verdict::Aborted,
                Some(StopKind::Stop),
                Some(NotRunReason::Stopped),
                true
            ),
            "rehearsal={rehearsal}"
        );
        assert_eq!(
            result
                .cleanup_failures
                .iter()
                .map(|failure| (failure.kind.as_str(), failure.step.as_ref().map(|s| s.line)))
                .collect::<Vec<_>>(),
            [("safety_requested", Some(CLEANUP))]
        );
        assert_eq!(
            result.ends.iter().map(|end| end.reason).collect::<Vec<_>>(),
            [NotRunReason::SafetyRequested]
        );
        assert_eq!(exit_code(&result), cut_code(&result, rehearsal));
    }
}

/// The same end once, and no line for an end that skips nothing. A second "make safe" in the
/// same cleanup adds no line. In a rehearsal session, a stop's cleanup cut by an error that ended
/// the run (a kick the device refused) has the `run_end` line of `run_error`. And an end that
/// came while the safety sequence of the run's end was under way (a suspend while "make safe"
/// safes the device, a second "make safe" on the simulator) skips nothing: only the run's end
/// has its line. Catches a line per acceptance, a later end said though nothing was left to
/// skip, and an unnamed error left out.
#[test]
fn the_same_end_is_said_once_and_an_end_that_skips_nothing_has_no_line() {
    for rehearsal in [false, true] {
        let twice = ended_twice(
            BODY,
            rehearsal,
            Box::new(stop),
            vec![Box::new(make_safe), Box::new(make_safe)],
        );
        assert_eq!(
            ends(&twice.lines),
            [(NotRunReason::SafetyRequested, Some(CLEANUP))],
            "rehearsal={rehearsal}: {:#?}",
            twice.lines
        );
        folded(&twice.lines, rehearsal);
    }
    let refused = ended_twice(
        BODY,
        true,
        Box::new(stop),
        vec![Box::new(|now| {
            Input::Safety(Box::new(SafetyInput::KickRejected {
                now,
                device: name("psu"),
                detail: Detail {
                    kind: "kick_rejected".to_owned(),
                    text: None,
                },
            }))
        })],
    );
    assert_eq!(
        ends(&refused.lines),
        [(NotRunReason::RunError, Some(CLEANUP))],
        "{:#?}",
        refused.lines
    );
    let result = folded(&refused.lines, true);
    assert!(
        result
            .cleanup_failures
            .iter()
            .any(|failure| failure.kind == "run_error"),
        "{:#?}",
        result.cleanup_failures
    );
    for rehearsal in [false, true] {
        let (mut drive, started) = if rehearsal {
            Drive::rehearsal(BODY)
        } else {
            Drive::simulated(BODY, |_| {})
        };
        let mut waited = false;
        let mut safing = false;
        drive.before = Box::new(move |effect, now, _| match effect {
            Effect::WaitUntil { .. } if !waited => {
                waited = true;
                vec![make_safe(now)]
            }
            Effect::Safe { .. } | Effect::Safety(SafetyEffect::Safe { .. }) if !safing => {
                safing = true;
                if rehearsal {
                    vec![session("suspend", now)]
                } else {
                    vec![make_safe(now)]
                }
            }
            _ => Vec::new(),
        });
        let driven = drive.run(started);
        assert_eq!(
            ends(&driven.lines),
            [(NotRunReason::SafetyRequested, Some(WAIT))],
            "rehearsal={rehearsal}: {:#?}",
            driven.lines
        );
        folded(&driven.lines, rehearsal);
    }
}

/// FX-END request 3b: "make safe", a suspend and an expired pause limit during the wait of the
/// body, on the simulator and in a rehearsal session (the simulator's pause has no limit): the
/// check after the wait (line 8) and the level watch the end did not close (line 4) are
/// `not_evaluated(<the end>)`, after the end's line and before the test is left. The record folds:
/// the test 중단(<the end>), the lines are its lines with that reason, no check counted. Before
/// FX-ENG5 the walk left the scopes without them: both lines were missing from the record.
#[test]
fn the_lines_an_end_cut_in_the_body_are_not_evaluated_for_it() {
    for rehearsal in [false, true] {
        let mut cases: Vec<(Put, NotRunReason)> = vec![
            (Box::new(make_safe), NotRunReason::SafetyRequested),
            (
                Box::new(|now| session("suspend", now)),
                NotRunReason::Suspended,
            ),
        ];
        if rehearsal {
            cases.push((
                Box::new(|now| control(SessionControl::Pause, now)),
                NotRunReason::PauseExpired,
            ));
        }
        for (put, end) in cases {
            let (mut drive, started) = if rehearsal {
                Drive::rehearsal(BODY)
            } else {
                Drive::simulated(BODY, |_| {})
            };
            let mut waited = false;
            drive.before = Box::new(move |effect, now, _| match effect {
                Effect::WaitUntil { .. } if !waited => {
                    waited = true;
                    vec![put(now)]
                }
                _ => Vec::new(),
            });
            let driven = drive.run(started);
            let lines = &driven.lines;
            let what = format!("{end:?} rehearsal={rehearsal}");
            assert_eq!(ends(lines), [(end, Some(WAIT))], "{what}: {lines:#?}");
            let cut = not_evaluated(lines, end.cut_line().expect("an end of the run cuts lines"));
            assert_eq!(
                cut,
                [(CHECK, Mode::Expect), (WATCH, Mode::WatchAlways)],
                "{what}: {lines:#?}"
            );
            let said = first(lines, |line| matches!(line, EventBody::RunEnd(_)));
            let cut_at = first(
                lines,
                |line| matches!(line, EventBody::Verdict(v) if v.verdict == Verdict::NotEvaluated(end.cut_line().expect("an end of the run cuts lines"))),
            );
            assert!(said < cut_at && cut_at < first(lines, test_left), "{what}");
            let result = folded(lines, rehearsal);
            let [test] = result.tests.as_slice() else {
                panic!("{:#?}", result.tests);
            };
            assert_eq!(
                (test.verdict, test.cut_by, test.checks),
                (Verdict::Aborted, Some(end), 0),
                "{what}"
            );
            assert_eq!(
                test.lines
                    .iter()
                    .filter(|line| line.verdict
                        == Verdict::NotEvaluated(
                            end.cut_line().expect("an end of the run cuts lines")
                        ))
                    .map(|line| line.step.line)
                    .collect::<Vec<_>>(),
                [CHECK, WATCH],
                "{what}"
            );
            assert_eq!(exit_code(&result), cut_code(&result, rehearsal), "{what}");
        }
    }
}

/// "Make safe" during the wait of a setup (line 7): the rest of the setup (the check of line 8),
/// the test's watch (line 4) and its body (the check of line 10) are `not_evaluated
/// (safety_requested)`. The test is 중단(안전 상태로) and no setup failed: the lines the end cut
/// are no failure. Before FX-ENG5 none of the three lines was in the record.
#[test]
fn the_lines_an_end_cut_in_a_setup_are_not_evaluated_for_it_and_fail_no_setup() {
    let text = "uses supply main\n\ntest Setup\n  watch always main.voltage in 0V .. 20V\n  setup\n    main.set voltage=12V limit=2A\n    wait 1 s\n    expect main.output == off\n  main.on\n  expect main.output == on\n  teardown\n    main.off\n";
    let (mut drive, started) = Drive::simulated(text, |_| {});
    let mut waited = false;
    drive.before = Box::new(move |effect, now, _| match effect {
        Effect::WaitUntil { .. } if !waited => {
            waited = true;
            vec![make_safe(now)]
        }
        _ => Vec::new(),
    });
    let driven = drive.run(started);
    let lines = &driven.lines;
    assert_eq!(
        ends(lines),
        [(NotRunReason::SafetyRequested, Some(7))],
        "{lines:#?}"
    );
    assert_eq!(
        not_evaluated(lines, NotEvaluatedReason::SafetyRequested),
        [
            (8, Mode::Expect),
            (4, Mode::WatchAlways),
            (10, Mode::Expect)
        ],
        "{lines:#?}"
    );
    let result = folded(lines, false);
    let [test] = result.tests.as_slice() else {
        panic!("{:#?}", result.tests);
    };
    assert_eq!(
        (test.verdict, test.cut_by, test.setup_failed),
        (Verdict::Aborted, Some(NotRunReason::SafetyRequested), false)
    );
    assert_eq!(test.lines.len(), 3);
}

/// An end that finds the test arming its event watch (the watch's subscription outstanding):
/// the watch (line 5) and the body (the check of line 7) do not run. "Make safe" leaves them
/// `not_evaluated(safety_requested)`, a person's stop `not_evaluated(stopped)`: the same rule.
/// Both stand at the test (line 4) and fold 중단 with that end. Before FX-ENG5 neither line was
/// in the record, for either end.
#[test]
fn the_lines_of_a_test_cut_while_its_watches_arm_are_not_evaluated_for_the_end() {
    let text = "uses supply main\nuses console uart\n\ntest Arming\n  watch never uart.line contains \"PANIC\"\n  main.set voltage=12V limit=2A\n  expect main.output == off\n  teardown\n    main.off\n";
    for (put, end) in [
        (Box::new(make_safe) as Put, NotRunReason::SafetyRequested),
        (Box::new(stop), NotRunReason::Stopped),
    ] {
        let (mut drive, started) = Drive::simulated(text, |_| {});
        let mut subscribed = false;
        drive.before = Box::new(move |effect, now, _| match effect {
            Effect::Subscribe { .. } if !subscribed => {
                subscribed = true;
                vec![put(now)]
            }
            _ => Vec::new(),
        });
        let driven = drive.run(started);
        let lines = &driven.lines;
        let place = lines.iter().find_map(|line| match line {
            EventBody::RunEnd(said) => Some((said.reason, said.step.as_ref().map(|s| s.line))),
            EventBody::Stop(said) => {
                Some((NotRunReason::Stopped, said.step.as_ref().map(|s| s.line)))
            }
            _ => None,
        });
        assert_eq!(place, Some((end, Some(4))), "{lines:#?}");
        assert_eq!(
            not_evaluated(lines, end.cut_line().expect("an end of the run cuts lines")),
            [(5, Mode::WatchNever), (7, Mode::Expect)],
            "{end:?}: {lines:#?}"
        );
        let result = folded(lines, false);
        assert_eq!(
            (result.tests[0].verdict, result.tests[0].cut_by),
            (Verdict::Aborted, Some(end))
        );
    }
}

/// What stopped the part before the end came keeps its reason (FX-ENG2's rule for a stop): the
/// `always` of line 7 is violated at the window's first sample, and the body waits for the other
/// reads of that instant; "make safe" comes while the read of line 8 is outstanding. The lines
/// left (line 8 of the window, the check of line 9) are `not_evaluated(earlier_failure)`, not of
/// the end. A cut that took every line for the end would say `safety_requested` of lines a
/// failure had already stopped.
#[test]
fn a_failure_before_the_end_keeps_its_reason_for_the_lines_it_stopped() {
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
            vec![make_safe(now)]
        }
        _ => Vec::new(),
    });
    let driven = drive.run(started);
    let lines = &driven.lines;
    assert_eq!(
        ends(lines),
        [(NotRunReason::SafetyRequested, Some(5))],
        "{lines:#?}"
    );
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
    assert!(not_evaluated(lines, NotEvaluatedReason::SafetyRequested).is_empty());
    let result = folded(lines, false);
    assert_eq!(
        (result.tests[0].verdict, result.tests[0].cut_by),
        (Verdict::Aborted, Some(NotRunReason::SafetyRequested))
    );
}

/// A person's first stop during the wait of the first of two tests, then an identity mismatch
/// at the destructive `load` of its cleanup (`ecu_a`'s identity read answers otherwise): the
/// mismatch is a later end that cut the cleanup, said by its `run_end` line there (line 11), a
/// failed cleanup of `identity_mismatch`. The test it leaves unrun is unrun for the run's end,
/// the stop (`not_run(stopped)`): the end that came first. Before FX-ENG5 the mismatch had no line
/// and the unrun test took its reason.
#[test]
fn a_mismatch_in_the_cleanup_of_a_first_stop_is_said_and_leaves_the_stop_as_the_end() {
    let text = "uses supply main\nuses debugger probe\n\ntest Flash\n  setup\n    main.set voltage=12V limit=2A\n    main.on\n    probe.connect\n  wait 1 s\n  teardown\n    probe.load image=$dut.image.app\n    main.off\n\ntest Second\n  expect main.output == on\n";
    let images = vec![ImageFact {
        name: name("app"),
        state: ImageState::Present {
            digest: digest('a'),
            segments: vec![AddressRange {
                first: 0x0800_0000,
                last: 0x0800_0fff,
            }],
        },
    }];
    let (mut drive, started) = Drive::simulated_imaged(
        hbs_catalog::fixtures::std_registry_declared(),
        text,
        images,
        |_| {},
        |port| {
            port.on_call(|call, now| {
                if call.member.as_str() != "read32" {
                    return Hooked::Twin;
                }
                Hooked::Instead(Input::Reply {
                    serial: call.serial,
                    reply: CallReply::Done {
                        values: vec![observed(
                            "read32",
                            Value::Int(0xDEAD),
                            Origin::Measured,
                            now,
                        )],
                    },
                    at: TimeSpan {
                        start: now,
                        end: now,
                    },
                })
            })
        },
        &mut |_| {},
    );
    let mut waited = false;
    drive.before = Box::new(move |effect, now, _| match effect {
        Effect::WaitUntil { .. } if !waited => {
            waited = true;
            vec![stop(now)]
        }
        _ => Vec::new(),
    });
    let driven = drive.run(started);
    let lines = &driven.lines;
    assert_eq!(
        ends(lines),
        [(NotRunReason::IdentityMismatch, Some(11))],
        "{lines:#?}"
    );
    let unrun: Vec<_> = lines
        .iter()
        .filter_map(|line| match line {
            EventBody::NotRun(test) => Some((test.step.line, test.reason)),
            _ => None,
        })
        .collect();
    assert_eq!(unrun, [(14, NotRunReason::Stopped)], "{lines:#?}");
    let result = folded(lines, false);
    assert_eq!(
        (
            result.tests[0].verdict,
            result.tests[0].cut_by,
            result.tests[0].cleanup_failed
        ),
        (Verdict::Aborted, Some(NotRunReason::Stopped), true)
    );
    assert!(
        result
            .cleanup_failures
            .iter()
            .any(|failure| failure.kind == "identity_mismatch"),
        "{:#?}",
        result.cleanup_failures
    );
    assert_eq!(exit_code(&result), ExitCode::Errored);
}
