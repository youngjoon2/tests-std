//! FX-END (FR judgment 96 on the FX-ENG4 request 1): an end that has no line of its own ("make
//! safe", a suspend, an expired limit, an unstored safe plan, an identity mismatch, an error that
//! ended the run) is said by its `run_end` line, where it found the run, even when it cut the
//! last selected test and left none unrun. The test it cut folds 중단 with the end as its reason
//! (`TestResult::cut_by`), the run exits 2 (4 first where a bench-shaped end state is not
//! confirmed), and the JUnit and CSV reports say the same. Before FX-END such a run's record held
//! nothing of the end: the cut test left `stopped_on_error` with the verdict of the lines before
//! (판정 없음 or 통과) and the run folded to exit 0.
//!
//! And two rules of a bench's stream messages (the FX-BENCH judgments): an item a line of a
//! window without a delay received after its action was sent is evidence from the send instant
//! (judgment 3), and a message that comes while no exchange is outstanding (a call waiting for
//! its energize journal) is taken, written and judged, not an engine error (the fix round's
//! request 1). Each test names the old behaviour it catches.

use std::cell::Cell;
use std::rc::Rc;

use hbs_bench::fixtures::{dut_ecu_a, sim_ecu_a};
use hbs_catalog::fixtures::std_registry_declared;
use hbs_engine::*;
use hbs_plan::{ImageFact, ImageState};
use hbs_record::{
    ActionOutcome, EndState, EventBody, ExitCode, NotRunReason, RunEndEvent, RunResult, StreamRef,
    exit_code,
};
use hbs_schema::fixtures::{digest, name};
use hbs_schema::{
    AddressRange, ClockName, InconclusiveReason, Nanos, Origin, ScopeSeg, TimeInterval, TimeSpan,
    Value, Verdict,
};

use super::arming::{arm_with_readback, description, engine_for, send};
use super::fx_eng1::{Drive, Driven, control};
use super::fx_eng4::{At, ended_in, folded, reports_of, session, unstored_release_plan};
use crate::harness::{Hooked, Twin};
use crate::stage_two::{Case, MS};

/// One test, so that an end in it cuts the last selected test: it sets, powers and checks (line
/// 6), waits a second (line 7, where most ends come), checks again, and its cleanup powers off
/// (line 10).
const ONE: &str = "uses supply main\n\ntest Only\n  main.set voltage=12V limit=2A\n  main.on\n  expect main.output == on\n  wait 1 s\n  expect main.output == on\n  teardown\n    main.off\n";

/// The path the header names [`ONE`] by.
const PATH: &str = "tests/one.hbt";

/// An input put to the run at its time then.
type Put = Box<dyn Fn(Nanos) -> Input>;

/// The line of the test, its title, and the lines where the ends come.
const TEST: (u32, &str) = (3, "Only");
const POWER: u32 = 5;
const WAIT: u32 = 7;
const CLEANUP: u32 = 10;

/// The `run_end` lines of a run.
fn ends(lines: &[EventBody]) -> Vec<RunEndEvent> {
    lines
        .iter()
        .filter_map(|line| match line {
            EventBody::RunEnd(end) => Some(end.clone()),
            _ => None,
        })
        .collect()
}

/// What every end that cut the last test must show, at `line` of the test's body (or its
/// setup): one `run_end` line with `reason` there (the test's path), before the test is left; no
/// `not_run` line (no test was left); the fold has the end and the test 중단 with `reason`; the
/// exit code 2, or 4 where an end state of a bench-shaped run is not confirmed; the JUnit report
/// an error test case `aborted` with the reason, the `[run]` case naming the end, and the CSV the
/// same row. `text` and `path` are the run's test file.
fn cut_by(
    driven: &Driven,
    rehearsal: bool,
    reason: NotRunReason,
    line: u32,
    (text, path, test): (&str, &str, (u32, &str)),
) -> RunResult {
    let lines = &driven.lines;
    let said = ends(lines);
    let [end] = said.as_slice() else {
        panic!("one run_end line: {lines:#?}");
    };
    assert_eq!(end.reason, reason, "{lines:#?}");
    let step = end.step.as_ref().unwrap_or_else(|| panic!("{lines:#?}"));
    assert_eq!(
        (step.line, step.path.as_slice()),
        (line, [ScopeSeg::File, ScopeSeg::Test(1)].as_slice()),
        "{reason:?}: {lines:#?}"
    );
    let at = lines
        .iter()
        .position(|line| matches!(line, EventBody::RunEnd(_)));
    let left = lines.iter().position(
        |line| matches!(line, EventBody::Leave(leave) if leave.scope == hbs_record::ScopeKind::Test),
    );
    assert!(
        at < left,
        "the end is said before its test is left: {lines:#?}"
    );
    assert!(
        !lines
            .iter()
            .any(|line| matches!(line, EventBody::NotRun(_))),
        "{lines:#?}"
    );
    let result = folded(lines, rehearsal);
    assert_eq!(result.ends, said);
    let [cut] = result.tests.as_slice() else {
        panic!("{:#?}", result.tests);
    };
    assert_eq!(
        (cut.verdict, cut.cut_by, cut.stopped),
        (Verdict::Aborted, Some(reason), None),
        "{reason:?}"
    );
    let unconfirmed = result
        .end_states
        .iter()
        .any(|end| end.state != EndState::Confirmed);
    let code = if rehearsal && unconfirmed {
        ExitCode::Unconfirmed
    } else {
        ExitCode::Errored
    };
    assert_eq!(exit_code(&result), code, "{reason:?}: {result:#?}");
    let (junit, csv) = reports_of(&result, rehearsal, path, text);
    let case = format!(
        "<testcase classname=\"{path}\" name=\"{}\" line=\"{}\" checks=\"{}\">\n    <error type=\"aborted\" message=\"{}\"/>",
        test.1,
        test.0,
        cut.checks,
        reason.as_str()
    );
    assert!(junit.contains(&case), "{junit}");
    let run_row = junit
        .split_once("<testcase classname=\"hbs.run\" name=\"[run]\">")
        .map(|(_, row)| row)
        .unwrap_or_else(|| panic!("no [run] test case: {junit}"));
    assert!(
        run_row
            .split_once("message=\"")
            .and_then(|(_, rest)| rest.split_once('"'))
            .is_some_and(|(message, _)| message.split("; ").any(|said| said == reason.as_str())),
        "{junit}"
    );
    let row = format!(
        ",{path},{},,{},aborted,{},{},",
        test.0,
        test.1,
        reason.as_str(),
        cut.checks
    );
    assert!(csv.contains(&row), "{csv}");
    result
}

fn one(reason: NotRunReason, line: u32, driven: &Driven, rehearsal: bool) -> RunResult {
    cut_by(driven, rehearsal, reason, line, (ONE, PATH, TEST))
}

/// "Make safe" and a suspend during the wait of the last test, on the simulator and in a
/// rehearsal session: the end's line at the wait, the test 중단(that end), exit 2. Before FX-END
/// the record held no line of the end: the test left `stopped_on_error` with its first check
/// passed and folded 통과, and the simulator's run exited 0.
#[test]
fn a_make_safe_and_a_suspend_that_cut_the_last_test_are_said_and_are_its_reason() {
    for rehearsal in [false, true] {
        let cases: [(&str, Put, NotRunReason); 2] = [
            (
                "make safe",
                Box::new(|now| control(SessionControl::Safety, now)),
                NotRunReason::SafetyRequested,
            ),
            (
                "suspend",
                Box::new(|now| session("suspend", now)),
                NotRunReason::Suspended,
            ),
        ];
        for (what, put, reason) in cases {
            let driven = ended_in(ONE, rehearsal, At::Wait, put);
            assert_eq!(
                driven.end,
                Some(RunEnd::Interrupted),
                "{what} rehearsal={rehearsal}"
            );
            let result = one(reason, WAIT, &driven, rehearsal);
            // The check before the wait ran and passed; the end, not it, is the test's verdict.
            assert_eq!(result.tests[0].checks, 1, "{what}");
            // The end was accepted at the wait's start, on the run's clock.
            let [end] = result.ends.as_slice() else {
                panic!();
            };
            let clock = if rehearsal {
                ClockName::Engine
            } else {
                ClockName::Virtual
            };
            assert_eq!(end.clock, clock, "{what}");
        }
    }
}

/// The pause limit of a rehearsal session expires while the run is paused in the wait of the
/// last test (a simulator's pause has no limit): the end's line at the wait, at the limit, the
/// test 중단(일시 정지 한계 만료). Before FX-END the run folded 통과 with no line of the end
/// but the session's `arm disarmed`, which the fold reads as no cut.
#[test]
fn an_expired_pause_that_cut_the_last_test_is_said_and_is_its_reason() {
    let driven = ended_in(ONE, true, At::Wait, |now| {
        control(SessionControl::Pause, now)
    });
    assert_eq!(driven.end, Some(RunEnd::Interrupted));
    let result = one(NotRunReason::PauseExpired, WAIT, &driven, true);
    let paused = driven
        .lines
        .iter()
        .find_map(|line| match line {
            EventBody::Pause(pause) => pause.until,
            _ => None,
        })
        .unwrap_or_else(|| panic!("{:#?}", driven.lines));
    // Accepted when the limit came, not when the pause began.
    assert_eq!(result.ends[0].at, paused);
}

/// A release plan the simulator does not store before the last test's `main.on` (`main.on`
/// released by `main.off`, no safe state): the end's line at `main.on`, which is not sent; the
/// test 중단(안전 계획 저장 안 됨). Before FX-END the test folded 판정 없음 and the run exited 0:
/// nothing said the plan was the end. (A rehearsal of the std supply stores no plan after the
/// session opened: its safe plan does not change while the run powers.)
#[test]
fn an_unstored_safe_plan_that_cut_the_last_test_is_said_and_is_its_reason() {
    let simulated = unstored_release_plan(ONE);
    assert_eq!(simulated.end, Some(RunEnd::Interrupted));
    assert!(!simulated.calls.iter().any(|call| call.member == name("on")));
    one(NotRunReason::SafePlanUnstored, POWER, &simulated, false);
}

/// The energize journal cannot be written before the last test's `main.on` (a rehearsal
/// session): the run ends with its safety sequence on that error, said `run_error` at
/// `main.on`, and the test is 중단(실행 오류). Before FX-END the test was 오류 of the unsent call
/// and the record named no end.
#[test]
fn an_error_that_ended_the_run_in_the_last_test_is_said_and_is_its_reason() {
    let (mut drive, started) = Drive::rehearsal(ONE);
    let mut writes = 0;
    drive.journal = Box::new(move |_| {
        writes += 1;
        if writes > 1 {
            return Ok(());
        }
        Err(hbs_schema::Detail {
            kind: "journal_write_failed".to_owned(),
            text: Some("disk full".to_owned()),
        })
    });
    let driven = drive.run(started);
    assert_eq!(driven.end, Some(RunEnd::Interrupted));
    assert!(!driven.calls.iter().any(|call| call.member == name("on")));
    one(NotRunReason::RunError, POWER, &driven, true);
}

/// The last test's `destructive` call on `ecu_a`'s twins, whose `[identify]` the read answers
/// otherwise: the call is refused, the fault written, and the mismatch is the run's end, said at
/// the call (the load in the body, line 9), before the scopes are left. The test is
/// 중단(신원 불일치). Before FX-END the test was 오류 of the refused call: the record had the
/// fault, but nothing said the run ended there.
#[test]
fn an_identity_mismatch_that_cut_the_last_test_is_said_and_is_its_reason() {
    let ran = Case::ecu(&[FLASH])
        .images(vec![ImageFact {
            name: name("app"),
            state: ImageState::Present {
                digest: digest('a'),
                segments: vec![AddressRange {
                    first: 0x0800_0000,
                    last: 0x0800_0fff,
                }],
            },
        }])
        .hook(|call, now| {
            if call.member.as_str() != "read32" {
                return Hooked::Twin;
            }
            Hooked::Instead(Input::Reply {
                serial: call.serial,
                reply: CallReply::Done {
                    values: vec![crate::harness::observed(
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
        .run();
    let driven = Driven {
        lines: ran.lines,
        end: Some(ran.end),
        calls: ran.calls,
    };
    assert!(
        driven.lines.iter().any(|line| matches!(line, EventBody::Action(action)
            if matches!(action.outcome, ActionOutcome::Refused(hbs_record::RefusalError::IdentityMismatch(_))))),
        "{:#?}",
        driven.lines
    );
    cut_by(
        &driven,
        false,
        NotRunReason::IdentityMismatch,
        9,
        (FLASH, "tests/flash.hbt", (4, "Flash")),
    );
}

/// `ecu_a`'s flash test of `stage_two::guard`: the load (line 9) is the first `destructive`
/// call, read for the identity first.
const FLASH: &str = "\
uses supply main
uses debugger probe

test Flash
  setup
    main.set voltage=12V limit=2A
    main.on
    probe.connect
  probe.load image=$dut.image.app
  teardown
    probe.halt
    main.off
";

/// The idle limit of an armed rehearsal session expired before the run started: no test is
/// entered, so the end cuts none. Its line has no place (outside the walk), and the test is
/// unrun for it. The idle limit is cleared when a run starts, so this is the one place it ends a
/// run. Before FX-END the record said the end only by the `not_run` line.
#[test]
fn an_expired_idle_limit_is_said_without_a_place() {
    let (drive, started) = Drive::rehearsal(ONE);
    let Input::Started { opened, .. } = started else {
        panic!("no start");
    };
    let late = Nanos(IDLE_LIMIT_MS * MS + 1);
    let driven = drive.run(Input::Started { now: late, opened });
    assert_eq!(driven.end, Some(RunEnd::Interrupted));
    assert_eq!(
        ends(&driven.lines),
        [RunEndEvent {
            reason: NotRunReason::IdleExpired,
            step: None,
            at: late,
            clock: ClockName::Engine,
        }],
        "{:#?}",
        driven.lines
    );
    let result = folded(&driven.lines, true);
    assert!(result.tests.is_empty());
    assert_eq!(
        result
            .not_run
            .iter()
            .map(|test| (test.step.line, test.reason))
            .collect::<Vec<_>>(),
        [(TEST.0, NotRunReason::IdleExpired)]
    );
    assert_eq!(exit_code(&result), ExitCode::Errored);
}

/// "Make safe" while the last test's cleanup powers off, on the simulator and in a rehearsal
/// session: the body ran to its end (both checks passed), so the test keeps 통과; the end skipped
/// the rest of the cleanup, a failed cleanup of the end's spelling; the end's line is in the
/// teardown and the run exits 2. Before FX-END nothing said the end: the run folded 통과 and 0 on
/// the simulator.
#[test]
fn a_make_safe_in_the_cleanup_fails_the_cleanup_and_keeps_the_verdict() {
    for rehearsal in [false, true] {
        let driven = ended_in(ONE, rehearsal, At::Cleanup, |now| {
            control(SessionControl::Safety, now)
        });
        let said = ends(&driven.lines);
        let [end] = said.as_slice() else {
            panic!("{:#?}", driven.lines);
        };
        assert_eq!(end.reason, NotRunReason::SafetyRequested);
        assert_eq!(
            end.step.as_ref().map(|step| (step.line, step.path.clone())),
            Some((
                CLEANUP,
                vec![ScopeSeg::File, ScopeSeg::Test(1), ScopeSeg::Teardown]
            ))
        );
        let result = folded(&driven.lines, rehearsal);
        let [test] = result.tests.as_slice() else {
            panic!("{:#?}", result.tests);
        };
        assert_eq!(
            (test.verdict, test.cut_by, test.cleanup_failed),
            (Verdict::Pass, None, true),
            "rehearsal={rehearsal}"
        );
        assert!(
            result
                .cleanup_failures
                .iter()
                .any(|failure| failure.kind == "safety_requested"),
            "{:#?}",
            result.cleanup_failures
        );
        let unconfirmed = result
            .end_states
            .iter()
            .any(|end| end.state != EndState::Confirmed);
        let code = if rehearsal && unconfirmed {
            ExitCode::Unconfirmed
        } else {
            ExitCode::Errored
        };
        assert_eq!(exit_code(&result), code, "rehearsal={rehearsal}");
    }
}

// ----- a bench's stream messages -----

/// A window of `main.on` whose `expect` waits for a CAN frame.
const FRAME: &str = "uses supply main\nuses can bus\n\ntest Frame\n  main.set voltage=12V limit=2A\n  main.on\n    within 1 s\n      expect bus.frame id=0x123\n";

/// A rehearsal of [`FRAME`] ([`bus_drive`]); `put` gives the stream messages at each effect.
fn bus_run(put: impl FnMut(&Effect, Nanos) -> Vec<Input> + 'static) -> Driven {
    let (mut drive, started) = bus_drive(FRAME);
    let mut put = put;
    drive.before = Box::new(move |effect, now, _| put(effect, now));
    drive.run(started)
}

/// A rehearsal of `text` in a session of the std supply `main` (`arming::description`) and a
/// CAN device with the role `bus` on the same connection, whose common counter is not verified
/// (a bench's: the times the adapter reports are no evidence, `hbs_engine.md` 16.4's named
/// exception), armed; the precondition read before `main.on` takes 5 ms, so that the action is
/// sent after its barrier. The drive and its first input.
pub(super) fn bus_drive(text: &str) -> (Drive, Input) {
    let mut engine = engine_for(text);
    let mut session = description();
    session.connections[0].common_counter = false;
    let mut bus = session.devices[0].clone();
    bus.name = name("can_device");
    bus.roles = vec![OpenedRole {
        endpoint: "out".into(),
        role: name("bus"),
        channels: vec!["1".to_owned()],
        ratings: Vec::new(),
        groups: Vec::new(),
    }];
    bus.declared_groups.clear();
    session.devices.push(bus);
    let opened: Vec<OpenedRole> = session
        .devices
        .iter()
        .flat_map(|device| device.roles.clone())
        .collect();
    let mut asked = send(
        &mut engine,
        SafetyInput::SessionOpened {
            now: Nanos(0),
            session,
        },
    );
    while let Some(effect) = asked.pop() {
        if let Effect::Safety(SafetyEffect::StorePlan {
            device, revision, ..
        }) = effect
        {
            asked.extend(send(
                &mut engine,
                SafetyInput::PlanStored {
                    now: Nanos(0),
                    device,
                    revision,
                    outcome: ExchangeOutcome::Done,
                },
            ));
        }
    }
    arm_with_readback(&mut engine, Nanos(0));
    let port = Twin::new(&std_registry_declared(), &dut_ecu_a(), Some(&sim_ecu_a())).on_call(
        |call, now| {
            if call.cause == CallCause::Precondition {
                Hooked::Late(now.0 + 5 * MS)
            } else {
                Hooked::Twin
            }
        },
    );
    (
        Drive::with(engine, port),
        Input::Started {
            now: Nanos(0),
            opened,
        },
    )
}

/// A frame `id=0x123` as the bench hands it over at `at`: no earlier bound, the adapter's clock.
pub(super) fn frame(seq: u64, at: Nanos) -> Input {
    Input::Stream {
        stream: StreamRef(1),
        at,
        batch: StreamBatch {
            unknown_fields: Vec::new(),
            seq,
            through: None,
            items: vec![ItemIn::Understood(StreamItem {
                values: vec![
                    (name("id"), Value::Int(0x123)),
                    (name("data"), Value::Bytes(vec![1])),
                    (name("dlc"), Value::Int(1)),
                ],
                origin: Origin::Measured,
                t: TimeInterval {
                    earliest: None,
                    latest: at,
                },
                clock: ClockName::Adapter,
            })],
        },
    }
}

/// The verdict lines of a run, with the evidence of each.
fn verdicts(lines: &[EventBody]) -> Vec<(Verdict, Option<TimeInterval>)> {
    lines
        .iter()
        .filter_map(|line| match line {
            EventBody::Verdict(verdict) => Some((verdict.verdict, verdict.evidence)),
            _ => None,
        })
        .collect()
}

/// The FX-BENCH fix round's request 1: a frame comes while `main.on` waits for its energize
/// journal (nothing is outstanding with the device: the engine has sent the action and the host
/// holds it until the journal is written). The engine takes it: its `event` line is written,
/// the run goes on and ends, and the line judges it by its rules: it came after the send, so it
/// is evidence from the send and the `expect` passes on it. The old engine answered the message
/// with an engine error (a lost place), and the bench run ended there without its safety
/// sequence's record.
#[test]
fn a_message_while_no_exchange_is_outstanding_is_written_and_judged() {
    let given = Rc::new(Cell::new(false));
    let seen = given.clone();
    let driven = bus_run(move |effect, now| {
        if !seen.get() && matches!(effect, Effect::Safety(SafetyEffect::Journal { .. })) {
            seen.set(true);
            vec![frame(1, now)]
        } else {
            Vec::new()
        }
    });
    assert!(given.get(), "no journal was written: {:#?}", driven.lines);
    assert_eq!(driven.end, Some(RunEnd::Completed), "{:#?}", driven.lines);
    let event = driven
        .lines
        .iter()
        .position(|line| matches!(line, EventBody::Stream(_)));
    let on = driven
        .lines
        .iter()
        .position(|line| matches!(line, EventBody::Action(action) if action.verb == name("on")));
    assert!(
        event.is_some() && event < on,
        "the message is written as it came, before the answer of the action: {:#?}",
        driven.lines
    );
    assert_eq!(
        verdicts(&driven.lines)
            .into_iter()
            .map(|(verdict, _)| verdict)
            .collect::<Vec<_>>(),
        [Verdict::Pass],
        "{:#?}",
        driven.lines
    );
}

/// The FX-BENCH judgment 3, its other half: a frame received before `main.on` was sent (while
/// its precondition read is outstanding, after the window's barrier) is handled as before: it
/// came before the window, decides nothing, and with nothing after it the `expect` ends at the
/// window's end without a pass (on a bench the adapter's watermark is no coverage:
/// `판정 불가(관측 공백)`). A rule that took every item after the barrier from the send would
/// pass this line on a frame the action could not have caused.
#[test]
fn an_event_received_before_the_send_is_no_evidence_of_its_window() {
    let mut given = false;
    let driven = bus_run(move |effect, now| match effect {
        Effect::Call { call, .. } if !given && call.parts().cause == CallCause::Precondition => {
            given = true;
            vec![frame(1, now)]
        }
        _ => Vec::new(),
    });
    assert_eq!(driven.end, Some(RunEnd::Completed), "{:#?}", driven.lines);
    assert_eq!(
        verdicts(&driven.lines)
            .into_iter()
            .map(|(verdict, _)| verdict)
            .collect::<Vec<_>>(),
        [Verdict::Inconclusive(InconclusiveReason::ObservationGap)],
        "{:#?}",
        driven.lines
    );
}

/// The FX-BENCH judgment 3: on a bench without the common counter, a frame received after
/// `main.on` was sent decides the window's `expect` from the send instant: its evidence is
/// `[send, received]`, inside the window, and the line passes. The old engine started the
/// evidence at the barrier's end, before the send (here 5 ms before, the precondition read), so
/// it lay across the window's start and the line was `판정 불가(가장자리에 걸침)`: an event
/// `expect` could not pass on such a bench.
#[test]
fn an_event_received_after_the_send_is_evidence_from_the_send() {
    // Whether `main.on` was sent, and the frame given (once, at the first wait after it).
    let mut sent = false;
    let mut given = false;
    let driven = bus_run(move |effect, now| match effect {
        Effect::Call { call, .. } if call.parts().member == name("on") => {
            sent = true;
            Vec::new()
        }
        Effect::WaitUntil { .. } if sent && !given => {
            given = true;
            vec![frame(1, Nanos(now.0 + 100 * MS))]
        }
        _ => Vec::new(),
    });
    assert_eq!(driven.end, Some(RunEnd::Completed), "{:#?}", driven.lines);
    let send = driven
        .lines
        .iter()
        .find_map(|line| match line {
            EventBody::Action(action) if action.verb == name("on") => action.t,
            _ => None,
        })
        .unwrap_or_else(|| panic!("{:#?}", driven.lines));
    let verdicts = verdicts(&driven.lines);
    let [(verdict, Some(evidence))] = verdicts.as_slice() else {
        panic!("{:#?}", driven.lines);
    };
    assert_eq!(*verdict, Verdict::Pass, "{:#?}", driven.lines);
    assert_eq!(evidence.earliest, Some(send.start), "{evidence:?} {send:?}");
}
