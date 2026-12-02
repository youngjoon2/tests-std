//! ENG-LATE (judgment J128): the answer the ladder still owes after it gave up at the deadline of
//! its `end_adapter` or `restart_safe_only` step. Hand supplied host facts on the injected
//! engine clock; no transport, OS clock or process.
//!
//! The engine is `ready()`: one connection `c1` with a request deadline of 1 s, armed. "Make
//! safe" at 0 s sends the safe request; its failure waits for T1 (1 s); the ladder ends the
//! adapter then (its answer due by 2 s) and, on its end, restarts it safe-only at 1 s (due by
//! 2 s).

use super::arming::{description, ready, send};
use hbs_engine::*;
use hbs_record::{ConnectionAction, ConnectionEvent, EndState, EventBody, LadderStep};
use hbs_schema::fixtures::name;
use hbs_schema::{Detail, Nanos, TimeSpan};

const SECOND: u64 = 1_000_000_000;

fn at(ms: u64) -> Nanos {
    Nanos(ms * 1_000_000)
}

fn cause(kind: &str) -> Detail {
    Detail {
        kind: kind.to_owned(),
        text: Some("EXAMPLE launch refused".to_owned()),
    }
}

fn not_sent(kind: &str) -> ExchangeOutcome {
    ExchangeOutcome::NotSent {
        detail: cause(kind),
    }
}

fn input(engine: &mut Engine, fact: SafetyInput) -> Result<Vec<Effect>, EngineError> {
    engine.handle(Input::Safety(Box::new(fact)))
}

/// The engine with its ladder at the end step: the adapter end is asked at 1 s, due by 2 s.
fn ending() -> Engine {
    ending_of(ready())
}

/// `engine` (armed or idle, its plan stored) made safe at 0 s, its ladder at the end step.
fn ending_of(mut engine: Engine) -> Engine {
    let safing = send(
        &mut engine,
        SafetyInput::Control {
            now: Nanos(0),
            control: SessionControl::Safety,
        },
    );
    assert!(
        safing
            .iter()
            .any(|e| matches!(e, Effect::Safety(SafetyEffect::Safe { .. })))
    );
    send(
        &mut engine,
        SafetyInput::Safed {
            device: name("psu"),
            outcome: not_sent("io"),
            channels: Vec::new(),
            at: TimeSpan {
                start: Nanos(0),
                end: Nanos(0),
            },
        },
    );
    let ended = send(&mut engine, SafetyInput::Wake { now: at(1000) });
    assert!(ended.iter().any(|e| matches!(e, Effect::Safety(SafetyEffect::EndAdapter { connection }) if *connection == name("c1"))), "{ended:?}");
    engine
}

/// The engine with its ladder at the restart step: the safe-only restart is asked at 1 s, due
/// by 2 s.
fn restarting() -> Engine {
    restarting_of(ready())
}

fn restarting_of(engine: Engine) -> Engine {
    let mut engine = ending_of(engine);
    let restart = send(
        &mut engine,
        SafetyInput::AdapterEnded {
            now: at(1000),
            connection: name("c1"),
            outcome: ExchangeOutcome::Done,
        },
    );
    assert!(restart.iter().any(|e| matches!(e, Effect::Safety(SafetyEffect::RestartSafeOnly { connection }) if *connection == name("c1"))), "{restart:?}");
    engine
}

fn ends(effects: &[Effect]) -> Vec<EndState> {
    effects
        .iter()
        .filter_map(|e| match e {
            Effect::Record(EventBody::EndState(end)) => Some(end.state),
            _ => None,
        })
        .collect()
}

fn connection_lines(effects: &[Effect]) -> Vec<&ConnectionEvent> {
    effects
        .iter()
        .filter_map(|e| match e {
            Effect::Record(EventBody::Connection(line)) => Some(line),
            _ => None,
        })
        .collect()
}

fn finished(effects: &[Effect]) -> bool {
    effects
        .iter()
        .any(|e| matches!(e, Effect::Finished(RunEnd::Interrupted)))
}

/// Nothing goes to a device: no call, no plan, no safe request, no second end or restart.
fn sends_nothing_to_a_device(effects: &[Effect]) -> bool {
    !effects.iter().any(|e| {
        matches!(
            e,
            Effect::Call { .. }
                | Effect::Safety(
                    SafetyEffect::StorePlan { .. }
                        | SafetyEffect::Safe { .. }
                        | SafetyEffect::Health { .. }
                        | SafetyEffect::Kick { .. }
                        | SafetyEffect::RestartSafeOnly { .. }
                )
        )
    })
}

/// The deadline of the restart step closes the channel unknown and the run does not end: the
/// restart's answer is still owed. A failure that comes late is recorded as it is (its cause
/// kept), the end state is not written again, nothing goes to a device, and the run ends with it.
/// The slips: a run that ends at the deadline (the late answer then has nowhere to go, the
/// internal error of J128), a late failure taken as the ladder's own `restart_failed`, an end
/// state written twice.
#[test]
fn a_late_failed_restart_is_recorded_after_the_unknown_end_and_the_run_ends_with_it() {
    let mut engine = restarting();
    let expired = send(&mut engine, SafetyInput::Wake { now: at(2000) });
    assert_eq!(ends(&expired), [EndState::Unknown], "{expired:?}");
    assert!(expired.iter().any(
        |e| matches!(e, Effect::Record(EventBody::Ladder(l)) if l.step == LadderStep::Unknown)
    ));
    assert!(!finished(&expired) && !engine.is_finished(), "{expired:?}");
    let late = send(
        &mut engine,
        SafetyInput::Restarted {
            now: at(3000),
            connection: name("c1"),
            outcome: not_sent("restart_failed"),
            devices: Vec::new(),
        },
    );
    let lines = connection_lines(&late);
    assert_eq!(lines.len(), 1, "{late:?}");
    assert_eq!(
        (lines[0].connection.as_str(), lines[0].action, lines[0].at),
        ("c1", ConnectionAction::RestartFailedLate, at(3000))
    );
    assert_eq!(lines[0].detail, Some(cause("restart_failed")));
    assert!(ends(&late).is_empty(), "{late:?}");
    assert!(sends_nothing_to_a_device(&late), "{late:?}");
    assert!(
        !late
            .iter()
            .any(|e| matches!(e, Effect::Safety(SafetyEffect::EndAdapter { .. })))
    );
    assert!(finished(&late) && engine.is_finished(), "{late:?}");
    assert!(
        input(
            &mut engine,
            SafetyInput::Restarted {
                now: at(3000),
                connection: name("c1"),
                outcome: not_sent("restart_failed"),
                devices: Vec::new(),
            }
        )
        .is_err()
    );
}

/// A late restart that opened the connection is not the ladder's success: the engine sends the
/// adapter nothing (no saved plan, no safe request, no read), asks the host to end it at once and
/// waits for that end; the channel stays unknown. The end is recorded as it came, confirmed or
/// not, and the run ends with it. The slips: using the late adapter to store, safe or confirm
/// (turning the abandoned ladder into a success), leaving it running, and a run that ends before
/// its end is known.
#[test]
fn a_late_opened_adapter_gets_nothing_and_is_ended_unused() {
    for (end, action) in [
        (ExchangeOutcome::Done, ConnectionAction::EndedLate),
        (
            ExchangeOutcome::Unknown {
                cause: UnknownCause::Deadline,
                detail: cause("adapter_end_deadline"),
            },
            ConnectionAction::EndFailedLate,
        ),
    ] {
        let mut engine = restarting();
        let mut all = send(&mut engine, SafetyInput::Wake { now: at(2000) });
        let late = send(
            &mut engine,
            SafetyInput::Restarted {
                now: at(3000),
                connection: name("c1"),
                outcome: ExchangeOutcome::Done,
                devices: description().devices,
            },
        );
        let lines = connection_lines(&late);
        assert_eq!(lines.len(), 1, "{late:?}");
        assert_eq!(
            (lines[0].action, lines[0].at, &lines[0].detail),
            (ConnectionAction::RestartedLate, at(3000), &None)
        );
        assert!(sends_nothing_to_a_device(&late), "{late:?}");
        assert_eq!(
            late.iter()
                .filter(|e| matches!(e, Effect::Safety(SafetyEffect::EndAdapter { connection }) if *connection == name("c1")))
                .count(),
            1,
            "{late:?}"
        );
        assert!(ends(&late).is_empty());
        assert!(!finished(&late) && !engine.is_finished(), "{late:?}");
        all.extend(late);
        let ended = send(
            &mut engine,
            SafetyInput::AdapterEnded {
                now: at(4000),
                connection: name("c1"),
                outcome: end.clone(),
            },
        );
        let lines = connection_lines(&ended);
        assert_eq!(lines.len(), 1, "{ended:?}");
        assert_eq!(lines[0].action, action);
        assert_eq!(lines[0].at, at(4000));
        assert_eq!(lines[0].detail, exchange_detail(&end));
        assert!(sends_nothing_to_a_device(&ended), "{ended:?}");
        assert!(finished(&ended) && engine.is_finished(), "{ended:?}");
        all.extend(ended);
        // One end state for the channel, the unknown the deadline wrote, never upgraded.
        assert_eq!(ends(&all), [EndState::Unknown], "{all:?}");
        assert!(!all.iter().any(|e| matches!(e, Effect::Record(EventBody::Arm(a)) if a.state == hbs_record::ArmState::Armed)));
    }
}

fn exchange_detail(outcome: &ExchangeOutcome) -> Option<Detail> {
    match outcome {
        ExchangeOutcome::Done => None,
        ExchangeOutcome::AdapterRejected { detail }
        | ExchangeOutcome::NotSent { detail }
        | ExchangeOutcome::Unknown { detail, .. } => Some(detail.clone()),
    }
}

/// The deadline of the end step closes the channel unknown and the run waits for the end's
/// answer. A late end, confirmed or not, is recorded and never followed by a restart: the ladder
/// gave up on the connection. The slips: restarting after a late end, a run that ends before it.
#[test]
fn a_late_adapter_end_is_recorded_and_never_restarts() {
    for (end, action) in [
        (ExchangeOutcome::Done, ConnectionAction::EndedLate),
        (not_sent("transport"), ConnectionAction::EndFailedLate),
    ] {
        let mut engine = ending();
        let expired = send(&mut engine, SafetyInput::Wake { now: at(2000) });
        assert_eq!(ends(&expired), [EndState::Unknown], "{expired:?}");
        assert!(!finished(&expired) && !engine.is_finished());
        let late = send(
            &mut engine,
            SafetyInput::AdapterEnded {
                now: at(2500),
                connection: name("c1"),
                outcome: end.clone(),
            },
        );
        let lines = connection_lines(&late);
        assert_eq!(lines.len(), 1, "{late:?}");
        assert_eq!((lines[0].action, lines[0].at), (action, at(2500)));
        assert_eq!(lines[0].detail, exchange_detail(&end));
        assert!(sends_nothing_to_a_device(&late), "{late:?}");
        assert!(ends(&late).is_empty());
        assert!(finished(&late) && engine.is_finished(), "{late:?}");
    }
}

/// Lateness is the answer's instant against its step's deadline, not which of the answer and the
/// wake the host passes first: an answer at the deadline is late even before any wake (the
/// channel ends unknown first), one an instant before is the ladder's own. The slip: taking an
/// answer at or after the deadline as on time because no wake came yet (the restart would go on
/// past the deadline the person was told).
#[test]
fn an_answer_at_its_deadline_is_late_whichever_the_host_passes_first() {
    let mut engine = restarting();
    let late = send(
        &mut engine,
        SafetyInput::Restarted {
            now: at(2000),
            connection: name("c1"),
            outcome: ExchangeOutcome::Done,
            devices: description().devices,
        },
    );
    assert_eq!(ends(&late), [EndState::Unknown], "{late:?}");
    assert_eq!(
        connection_lines(&late)
            .iter()
            .map(|l| l.action)
            .collect::<Vec<_>>(),
        [ConnectionAction::RestartedLate]
    );
    assert!(sends_nothing_to_a_device(&late), "{late:?}");
    assert!(
        late.iter()
            .any(|e| matches!(e, Effect::Safety(SafetyEffect::EndAdapter { .. })))
    );
    let mut engine = restarting();
    let on_time = send(
        &mut engine,
        SafetyInput::Restarted {
            now: Nanos(2 * SECOND - 1),
            connection: name("c1"),
            outcome: ExchangeOutcome::Done,
            devices: description().devices,
        },
    );
    assert_eq!(
        connection_lines(&on_time)
            .iter()
            .map(|l| l.action)
            .collect::<Vec<_>>(),
        [ConnectionAction::Restarted]
    );
    assert!(on_time.iter().any(|e| matches!(
        e,
        Effect::Safety(SafetyEffect::StorePlan { revision: 1, .. })
    )));
    assert!(ends(&on_time).is_empty());
    let mut engine = ending();
    let late = send(
        &mut engine,
        SafetyInput::AdapterEnded {
            now: at(2000),
            connection: name("c1"),
            outcome: ExchangeOutcome::Done,
        },
    );
    assert_eq!(ends(&late), [EndState::Unknown], "{late:?}");
    assert_eq!(
        connection_lines(&late)
            .iter()
            .map(|l| l.action)
            .collect::<Vec<_>>(),
        [ConnectionAction::EndedLate]
    );
    assert!(sends_nothing_to_a_device(&late), "{late:?}");
    assert!(finished(&late));
}

/// A late lane takes the one answer it owes and nothing else: an end while a restart is owed, a
/// restart while an end is owed or while the late adapter is being ended, and a late done restart
/// that does not name exactly the connection's devices (none, another one), are refused and leave
/// the engine as it was (the owed answer is still taken after). A connection loss meanwhile
/// writes no second end state and the lane still waits. The slips: a late lane that takes any
/// answer, one that takes a restart of other devices, and one that a loss closes (its owed
/// answer then has nowhere to go).
#[test]
fn a_late_lane_takes_only_the_answer_it_owes() {
    let mut engine = restarting();
    send(&mut engine, SafetyInput::Wake { now: at(2000) });
    let ended = SafetyInput::AdapterEnded {
        now: at(2500),
        connection: name("c1"),
        outcome: ExchangeOutcome::Done,
    };
    assert!(matches!(
        input(&mut engine, ended.clone()),
        Err(EngineError::UnexpectedInput { .. })
    ));
    let lost = send(
        &mut engine,
        SafetyInput::ConnectionFailed {
            now: at(2500),
            connection: name("c1"),
            failure: ConnectionFailure::Closed,
            outstanding: Outstanding::None,
            detail: cause("eof"),
        },
    );
    assert!(ends(&lost).is_empty(), "{lost:?}");
    assert!(sends_nothing_to_a_device(&lost), "{lost:?}");
    assert!(!finished(&lost) && !engine.is_finished());
    // A late done restart must still name exactly the connection's devices (fix round 1, F3).
    let mut other = description().devices;
    other[0].name = name("another");
    for devices in [Vec::new(), other] {
        assert!(matches!(
            input(
                &mut engine,
                SafetyInput::Restarted {
                    now: at(3000),
                    connection: name("c1"),
                    outcome: ExchangeOutcome::Done,
                    devices,
                }
            ),
            Err(EngineError::UnexpectedInput { .. })
        ));
    }
    let reopened = send(
        &mut engine,
        SafetyInput::Restarted {
            now: at(3000),
            connection: name("c1"),
            outcome: ExchangeOutcome::Done,
            devices: description().devices,
        },
    );
    assert!(
        reopened
            .iter()
            .any(|e| matches!(e, Effect::Safety(SafetyEffect::EndAdapter { .. })))
    );
    assert!(matches!(
        input(
            &mut engine,
            SafetyInput::Restarted {
                now: at(3000),
                connection: name("c1"),
                outcome: not_sent("restart_failed"),
                devices: Vec::new(),
            }
        ),
        Err(EngineError::UnexpectedInput { .. })
    ));
    let closed = send(
        &mut engine,
        SafetyInput::AdapterEnded {
            now: at(3000),
            connection: name("c1"),
            outcome: ExchangeOutcome::Done,
        },
    );
    assert!(finished(&closed));
    let mut engine = ending();
    send(&mut engine, SafetyInput::Wake { now: at(2000) });
    assert!(matches!(
        input(
            &mut engine,
            SafetyInput::Restarted {
                now: at(2500),
                connection: name("c1"),
                outcome: ExchangeOutcome::Done,
                devices: description().devices,
            }
        ),
        Err(EngineError::UnexpectedInput { .. })
    ));
    assert!(finished(&send(&mut engine, ended)));
}

/// ENG-LATE fix round 1: a connection whose adapter the ladder ended, with none open since (a late
/// restart failure, or a late restart the engine closed), gets nothing more in its bench
/// session. Back at the idle bench, arming is refused before any call (`safe_plan_unstored`, no
/// adapter holds the saved plan), a manual read is refused, and a later "make safe" closes the
/// channel unknown at once (`adapter_ended`) without a safe request, an end or a restart. Before,
/// each of these sent to the ended adapter, which the host refused: the bench session ended on a
/// link error, or waited for a loss no ended adapter reports. The slips: arming or a manual read
/// that calls the device, and a later round that sends a safe request or climbs the ladder again.
#[test]
fn a_connection_whose_adapter_the_ladder_ended_gets_nothing_more() {
    for close in [false, true] {
        let (engine, _) = super::arming::interactive_wait();
        let mut engine = restarting_of(super::arming::opened_in(engine, description()));
        send(&mut engine, SafetyInput::Wake { now: at(2000) });
        let late = if close {
            send(
                &mut engine,
                SafetyInput::Restarted {
                    now: at(3000),
                    connection: name("c1"),
                    outcome: ExchangeOutcome::Done,
                    devices: description().devices,
                },
            );
            send(
                &mut engine,
                SafetyInput::AdapterEnded {
                    now: at(3000),
                    connection: name("c1"),
                    outcome: ExchangeOutcome::Done,
                },
            )
        } else {
            send(
                &mut engine,
                SafetyInput::Restarted {
                    now: at(3000),
                    connection: name("c1"),
                    outcome: not_sent("restart_failed"),
                    devices: Vec::new(),
                },
            )
        };
        assert!(finished(&late), "{late:?}");
        engine.return_to_bench().unwrap();
        let armed = send(
            &mut engine,
            SafetyInput::Arm {
                now: at(4000),
                request: super::arming::request(),
            },
        );
        assert!(
            armed
                .iter()
                .any(|e| matches!(e, Effect::Record(EventBody::Arm(a))
                if a.state == hbs_record::ArmState::Refused
                    && a.reason.as_ref().is_some_and(|r| r.kind == "safe_plan_unstored"
                        && r.text.as_deref().is_some_and(|t| t.contains("adapter_ended"))))),
            "{armed:?}"
        );
        assert!(sends_nothing_to_a_device(&armed), "{armed:?}");
        let read = hbs_engine::manual::Request {
            session: 4,
            revision: 2,
            halted_token: None,
            role: name("main"),
            member: hbs_record::ManualMember::Read(name("setpoint")),
            args: Vec::new(),
            now: at(4000),
        };
        assert!(matches!(
            engine.handle(Input::Manual(Box::new(read))),
            Err(EngineError::UnexpectedInput { .. })
        ));
        let again = send(
            &mut engine,
            SafetyInput::Control {
                now: at(5000),
                control: SessionControl::Safety,
            },
        );
        assert!(
            again
                .iter()
                .any(|e| matches!(e, Effect::Record(EventBody::EndState(end))
                if end.state == EndState::Unknown
                    && end.reason.as_ref().is_some_and(|r| r.kind == "adapter_ended"))),
            "{again:?}"
        );
        assert!(sends_nothing_to_a_device(&again), "{again:?}");
        assert!(
            !again.iter().any(|e| matches!(
                e,
                Effect::Safety(SafetyEffect::EndAdapter { .. } | SafetyEffect::Cancel { .. })
            )),
            "{again:?}"
        );
        assert!(finished(&again) && engine.is_finished(), "{again:?}");
    }
}

/// ENG-LATE fix round 1: a safe-only restart that reopens the connection in time gives it an
/// adapter again: the restarted round's safe request goes to it as before. The slip: an on-time
/// restart taken for an ended connection (its devices skipped, the channel unknown with nothing
/// sent).
#[test]
fn an_on_time_restart_gives_the_connection_an_adapter_again() {
    let mut engine = restarting();
    send(
        &mut engine,
        SafetyInput::Restarted {
            now: at(1500),
            connection: name("c1"),
            outcome: ExchangeOutcome::Done,
            devices: description().devices,
        },
    );
    let stored = send(
        &mut engine,
        SafetyInput::PlanStored {
            now: at(1500),
            device: name("psu"),
            revision: 1,
            outcome: ExchangeOutcome::Done,
        },
    );
    assert!(
        stored.iter().any(|e| matches!(e, Effect::Safety(SafetyEffect::Safe { device, .. }) if *device == name("psu"))),
        "{stored:?}"
    );
    assert!(ends(&stored).is_empty(), "{stored:?}");
}
