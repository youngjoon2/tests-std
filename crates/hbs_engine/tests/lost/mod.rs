//! The port is lost (description document, section 5.8): `port_lost` in a window three ways,
//! `port_lost_confirming` two ways, and the port lost at each other kind of outstanding exchange.
//! The lines are: the outstanding exchange's line, the fault, the judging lines of the setup or
//! the body the loss cut, `not_evaluated(port_lost)` (FX-PORT), the `leave` of the test under way,
//! a `not_run` line for each selected test not entered yet (FX-ENG4), an end state for every
//! channel that has none yet, and `Finished(PortLost)`. Nothing after: no teardown, no safe
//! request.

use hbs_bench::fixtures::{dut_board_a, dut_two_roles, sim_board_a};
use hbs_catalog::fixtures::registry_std;
use hbs_engine::{
    CallCause, CallParts, ExchangeOutcome, Input, Outstanding, RunEnd, SafeChannelResult,
    UnknownCause,
};
use hbs_plan::RunnablePlan;
use hbs_plan::fixtures::{runnable_no_verdict, runnable_pass};
use hbs_record::fixtures::fault_event;
use hbs_record::{EndState, EventBody, Flow, LineOutcome, Mode, ReadCause};
use hbs_schema::{Detail, Name, Nanos, NotEvaluatedReason, ScopeSeg, StepRef, Verdict};

use crate::harness::{Asked, Hooked, Ran, Twin, detail as port_detail, drive, started};
use crate::lines::{
    In, P, at, detail, end_state, fault, issued, kinds, leave, not_evaluated, read, runnable_of,
    safe, safe_plan, span, verdicts,
};

fn pass_step(line: u32) -> StepRef {
    StepRef {
        input: hbs_script::fixtures::digest_pass(),
        line,
        path: vec![ScopeSeg::File, ScopeSeg::Test(1)],
    }
}

fn lost(detail: Detail, now: Nanos, outstanding: Outstanding) -> Input {
    Input::PortLost {
        detail,
        now,
        outstanding,
    }
}

/// `pass` on the twin with `hook` on every call.
fn pass_with(plan: RunnablePlan, hook: impl FnMut(&CallParts, Nanos) -> Hooked + 'static) -> Ran {
    let registry = registry_std();
    let dut = dut_board_a();
    let mut engine = crate::harness::engine(plan, &registry, &dut);
    let model = sim_board_a();
    let mut twin = Twin::new(&registry, &dut, Some(&model)).on_call(hook);
    drive(&mut engine, started(&["main"]), &mut twin)
}

/// The lines from the first one that is not of the run before the loss.
fn from_line(ran: &Ran, n: usize) -> &[EventBody] {
    &ran.lines[n..]
}

/// `port_lost` (three): in the middle of the window, the sample request of `current` at P is
/// written and the connection ends, written and its deadline passes, or not written. The read
/// is `unknown` (`reply_lost`, `deadline`) over [sent, lost] or `not_sent` without a time and
/// with the port's detail; then the fault, the judging lines the loss cut (the window's two
/// undecided lines 9 and 10, the check of line 12 after it) `not_evaluated(port_lost)` (FX-PORT),
/// `leave` with `port_lost`, the end state unknown. Before FX-PORT the three lines were missing
/// from the record.
#[test]
fn port_lost_in_a_window() {
    let cases = [
        (
            Outstanding::Written(UnknownCause::ReplyLost),
            Some(span(P, P + 7)),
            LineOutcome::Unknown,
            detail("reply_lost", None),
        ),
        (
            Outstanding::Written(UnknownCause::Deadline),
            Some(span(P, P + 7)),
            LineOutcome::Unknown,
            detail("deadline", None),
        ),
        (
            Outstanding::NotWritten,
            None,
            LineOutcome::NotSent,
            detail("pipe_write_failed", None),
        ),
    ];
    for (outstanding, t, outcome, read_detail) in cases {
        let ran = pass_with(runnable_pass(), move |call, now| {
            if call.member.as_str() == "current" && now == Nanos(P) {
                let why = if outstanding == Outstanding::NotWritten {
                    "pipe_write_failed"
                } else {
                    "stdout_closed"
                };
                return Hooked::Instead(lost(port_detail(why, None), Nanos(P + 7), outstanding));
            }
            Hooked::Twin
        });
        let why = if outstanding == Outstanding::NotWritten {
            "pipe_write_failed"
        } else {
            "stdout_closed"
        };
        let cut = Verdict::NotEvaluated(NotEvaluatedReason::PortLost);
        let expected = vec![
            read(
                Some(pass_step(9)),
                "current",
                ReadCause::Window,
                t,
                outcome,
                Vec::new(),
                read_detail,
            ),
            fault(why, P + 7),
            not_evaluated(pass_step(9), Mode::Expect, cut),
            not_evaluated(pass_step(10), Mode::Always, cut),
            not_evaluated(pass_step(12), Mode::Expect, cut),
            leave(pass_step(3), Flow::PortLost, P + 7),
            end_state("main", EndState::Unknown),
        ];
        // Before the loss: the safe plan, enter, set, the setpoint read, on and the samples at 0.
        assert_eq!(from_line(&ran, 7), expected.as_slice(), "{outstanding:?}");
        assert_eq!(ran.end, RunEnd::PortLost);
        assert!(
            !ran.asked
                .iter()
                .any(|asked| matches!(asked, Asked::Safe(_)))
        );
        // No line is judged: the only verdict lines are the three the loss cut.
        assert!(
            verdicts(&ran.lines).iter().all(|line| line.verdict == cut),
            "{outstanding:?}"
        );
        // The record folds: the test is an error (its scope left `port_lost`), the cut lines
        // are its lines and count no check.
        let result = crate::lines::folded(&ran.lines);
        let [test] = result.tests.as_slice() else {
            panic!("{:#?}", result.tests);
        };
        assert_eq!((test.verdict, test.checks), (Verdict::Error, 0));
        assert_eq!(
            test.lines
                .iter()
                .map(|line| (line.step.line, line.verdict))
                .collect::<Vec<_>>(),
            [(9, cut), (10, cut), (12, cut)]
        );
    }
}

/// `port_lost_confirming` (two): the safe request ended `done` and the adapter said the channel
/// was commanded (and then that it was not); the confirm read is written and the connection
/// ends. The lost read cannot be used, so the channel is commanded (unconfirmed), or unknown.
#[test]
fn port_lost_while_confirming() {
    for commanded in [true, false] {
        let registry = registry_std();
        let dut = dut_board_a();
        let plan = runnable_of(
            "uses supply main\n\ntest Off\n  main.off\n",
            &registry,
            &dut,
        );
        let mut engine = crate::harness::engine(plan, &registry, &dut);
        let mut twin = Twin::new(&registry, &dut, None)
            .on_safe(move |role: &Name, now: Nanos| {
                Some(Input::SafeResult {
                    sessions: Vec::new(),
                    role: role.clone(),
                    outcome: ExchangeOutcome::Done,
                    channels: vec![SafeChannelResult {
                        channel: "1".to_owned(),
                        commanded: Some(commanded),
                    }],
                    at: span(now.0, now.0),
                })
            })
            .on_call(|call: &CallParts, now: Nanos| {
                if call.cause != CallCause::SafeConfirm {
                    return Hooked::Twin;
                }
                Hooked::Instead(lost(
                    port_detail("stdout_closed", None),
                    now,
                    Outstanding::Written(UnknownCause::ReplyLost),
                ))
            });
        let ran = drive(&mut engine, started(&["main"]), &mut twin);
        let state = if commanded {
            EndState::Commanded
        } else {
            EndState::Unknown
        };
        let expected = vec![
            safe(
                "main",
                Some(span(0, 0)),
                LineOutcome::Done,
                vec![("1", Some(commanded))],
                None,
            ),
            read(
                None,
                "output",
                ReadCause::SafeConfirm,
                Some(span(0, 0)),
                LineOutcome::Unknown,
                Vec::new(),
                detail("reply_lost", None),
            ),
            fault("stdout_closed", 0),
            end_state("main", state),
        ];
        assert_eq!(
            from_line(&ran, 4),
            expected.as_slice(),
            "commanded {commanded}"
        );
        assert_eq!(ran.end, RunEnd::PortLost);
    }
}

/// Lost during a wait: whether the time was reached is not known, so there is no wait line.
#[test]
fn port_lost_during_a_wait_writes_no_wait_line() {
    let registry = registry_std();
    let dut = dut_board_a();
    let mut engine = crate::harness::engine(runnable_no_verdict(), &registry, &dut);
    let model = sim_board_a();
    let mut twin = Twin::new(&registry, &dut, Some(&model)).on_wait(|_, now| {
        Some(lost(
            port_detail("not_understood", Some("{\"x\":1}")),
            now,
            Outstanding::None,
        ))
    });
    let ran = drive(&mut engine, started(&["main"]), &mut twin);
    let step = StepRef {
        input: hbs_script::fixtures::digest_no_verdict(),
        line: 3,
        path: vec![ScopeSeg::File, ScopeSeg::Test(1)],
    };
    let tail = vec![
        EventBody::Fault(hbs_record::FaultEvent {
            detail: detail("not_understood", Some("{\"x\":1}")),
            at: Some(Nanos(0)),
            clock: Some(hbs_schema::ClockName::Virtual),
            ..fault_event(hbs_record::FaultKind::PortLost)
        }),
        leave(step, Flow::PortLost, 0),
        end_state("main", EndState::Unknown),
    ];
    assert_eq!(from_line(&ran, 5), tail.as_slice());
    assert!(!kinds(&ran.lines).contains(&"wait"));
}

/// Lost while the safe plan is stored (three ways), or while an action or the safe request is
/// outstanding: the exchange's line, the fault, and the end states; a `leave` only inside a
/// test.
#[test]
fn port_lost_at_every_other_exchange() {
    let registry = registry_std();
    let dut = dut_board_a();
    let text = "uses supply main\n\ntest Off\n  main.off\n";

    // The safe plan: written and its connection ends, written and its deadline passes, or not
    // written. The line is `unknown` with the cause, or `not_sent` with the port's detail.
    for (outstanding, outcome, store_detail) in [
        (
            Outstanding::Written(UnknownCause::ReplyLost),
            LineOutcome::Unknown,
            detail("reply_lost", None),
        ),
        (
            Outstanding::Written(UnknownCause::Deadline),
            LineOutcome::Unknown,
            detail("deadline", None),
        ),
        (
            Outstanding::NotWritten,
            LineOutcome::NotSent,
            detail("transport", Some("queue full")),
        ),
    ] {
        let plan = runnable_of(text, &registry, &dut);
        let mut engine = crate::harness::engine(plan, &registry, &dut);
        let mut twin = Twin::new(&registry, &dut, None).on_store(move |_, now| {
            Some(lost(
                port_detail("transport", Some("queue full")),
                now,
                outstanding,
            ))
        });
        let ran = drive(&mut engine, started(&["main"]), &mut twin);
        let expected = vec![
            safe_plan("main", outcome, store_detail),
            EventBody::Fault(hbs_record::FaultEvent {
                detail: detail("transport", Some("queue full")),
                at: Some(Nanos(0)),
                clock: Some(hbs_schema::ClockName::Virtual),
                ..fault_event(hbs_record::FaultKind::PortLost)
            }),
            // The selected test the lost port left before the walk began (FX-ENG4): before,
            // the record held nothing of it.
            EventBody::NotRun(hbs_record::NotRunEvent {
                step: at(3, In::Body(1)),
                title: "Off".to_owned(),
                reason: hbs_record::NotRunReason::PortLost,
            }),
            end_state("main", EndState::Unknown),
        ];
        assert_eq!(ran.lines, expected, "{outstanding:?}");
        assert_eq!(ran.end, RunEnd::PortLost, "{outstanding:?}");
    }

    let plan = runnable_of(text, &registry, &dut);
    let mut engine = crate::harness::engine(plan, &registry, &dut);
    let mut twin = Twin::new(&registry, &dut, None).on_call(|call: &CallParts, _| {
        if call.member.as_str() == "off" {
            return Hooked::Instead(lost(
                port_detail("deadline", None),
                Nanos(10_000_000_000),
                Outstanding::Written(UnknownCause::Deadline),
            ));
        }
        Hooked::Twin
    });
    let ran = drive(&mut engine, started(&["main"]), &mut twin);
    let expected = vec![
        issued(
            at(4, In::Body(1)),
            "off",
            Vec::new(),
            Some(span(0, 10_000_000_000)),
            LineOutcome::Unknown,
            detail("deadline", None),
        ),
        fault("deadline", 10_000_000_000),
        leave(at(3, In::Body(1)), Flow::PortLost, 10_000_000_000),
        end_state("main", EndState::Unknown),
    ];
    assert_eq!(from_line(&ran, 2), expected.as_slice());

    for (outstanding, t, outcome, safe_detail) in [
        (
            Outstanding::Written(UnknownCause::ReplyLost),
            Some(span(0, 3)),
            LineOutcome::Unknown,
            detail("reply_lost", None),
        ),
        (
            Outstanding::NotWritten,
            None,
            LineOutcome::NotSent,
            detail("stdout_closed", None),
        ),
    ] {
        let plan = runnable_of(text, &registry, &dut);
        let mut engine = crate::harness::engine(plan, &registry, &dut);
        let mut twin = Twin::new(&registry, &dut, None).on_safe(move |_, _| {
            Some(lost(
                port_detail("stdout_closed", None),
                Nanos(3),
                outstanding,
            ))
        });
        let ran = drive(&mut engine, started(&["main"]), &mut twin);
        let expected = vec![
            safe("main", t, outcome, Vec::new(), safe_detail),
            fault("stdout_closed", 3),
            end_state("main", EndState::Unknown),
        ];
        assert_eq!(from_line(&ran, 4), expected.as_slice(), "{outstanding:?}");
    }
}

/// Lost while the second role is made safe: the first role keeps the end state it was given,
/// the second is unknown; no safe request follows.
#[test]
fn port_lost_keeps_the_end_states_already_written() {
    let registry = registry_std();
    let dut = dut_two_roles();
    let text = "uses supply main\nuses supply aux\n\ntest Off\n  main.off\n";
    let plan = runnable_of(text, &registry, &dut);
    let mut engine = crate::harness::engine(plan, &registry, &dut);
    let mut safes = 0;
    let mut twin = Twin::new(&registry, &dut, None).on_safe(move |_, now| {
        safes += 1;
        (safes == 2).then(|| {
            lost(
                port_detail("stdout_closed", None),
                now,
                Outstanding::NotWritten,
            )
        })
    });
    let ran = drive(&mut engine, started(&["main", "aux"]), &mut twin);
    let ends: Vec<(&str, EndState)> = ran
        .lines
        .iter()
        .filter_map(|line| match line {
            EventBody::EndState(end) => Some((end.role.as_str(), end.state)),
            _ => None,
        })
        .collect();
    assert_eq!(
        ends,
        [("main", EndState::Confirmed), ("aux", EndState::Unknown)]
    );
    let asked_safes = ran
        .asked
        .iter()
        .filter(|asked| matches!(asked, Asked::Safe(_)))
        .count();
    assert_eq!(asked_safes, 2);
}
