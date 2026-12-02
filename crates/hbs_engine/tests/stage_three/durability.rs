//! Deliberately separate acknowledgments: an RPC reply cannot authorize a journal write.

use super::arming::{description, field, ready, send};
use hbs_engine::*;
use hbs_record::{EndState, EventBody, FaultKind, LadderStep};
use hbs_schema::fixtures::{amps, name, volts};
use hbs_schema::{Detail, Nanos, TimeSpan, Value};

fn point(ms: u64) -> TimeSpan {
    TimeSpan {
        start: Nanos(ms * 1_000_000),
        end: Nanos(ms * 1_000_000),
    }
}
fn failure() -> Detail {
    Detail {
        kind: "fixture_write_failed".to_owned(),
        text: None,
    }
}

fn call(effects: Vec<Effect>) -> CallParts {
    let mut calls = effects.into_iter().filter_map(|e| match e {
        Effect::Call { call, .. } => Some(call.into_parts()),
        _ => None,
    });
    let call = match calls.next() {
        Some(call) => call,
        None => panic!("no call"),
    };
    assert!(calls.next().is_none());
    call
}

fn before_energize(engine: &mut Engine) -> Vec<Effect> {
    let started = engine.handle(Input::Started {
        now: Nanos(0),
        opened: description().devices.remove(0).roles,
    });
    let set = call(match started {
        Ok(out) => out,
        Err(e) => panic!("start: {e:?}"),
    });
    assert_eq!(set.member, name("set"));
    let out = engine.handle(Input::Reply {
        serial: set.serial,
        reply: CallReply::Done { values: Vec::new() },
        at: point(0),
    });
    let read = call(match out {
        Ok(out) => out,
        Err(e) => panic!("set reply: {e:?}"),
    });
    assert_eq!(read.member, name("setpoint"));
    match engine.handle(Input::Reply {
        serial: read.serial,
        reply: CallReply::Done {
            values: vec![
                field("voltage", Value::Quantity(volts(12, 0))),
                field("limit", Value::Quantity(amps(2, 0))),
            ],
        },
        at: point(0),
    }) {
        Ok(out) => out,
        Err(e) => panic!("fresh reply: {e:?}"),
    }
}

fn not_sent(effects: &[Effect], cause: &str) -> bool {
    effects
        .iter()
        .filter(|e| {
            matches!(e, Effect::Record(EventBody::Action(a)) if a.role == name("main")
        && a.verb == name("on") && a.t.is_none() && a.clock.is_none()
        && a.outcome == hbs_record::ActionOutcome::Issued(hbs_record::LineOutcome::NotSent)
        && a.detail.as_ref().is_some_and(|detail| detail.kind == cause))
        })
        .count()
        == 1
}

fn intention(effects: &[Effect]) -> JournalSerial {
    assert!(!effects.iter().any(|e| matches!(e, Effect::Call { .. })));
    match effects.iter().find_map(|e| match e {
        Effect::Safety(SafetyEffect::Journal {
            serial,
            change: JournalChange::Intend(JournalIntent::Energize(_)),
            channel,
        }) if channel.role == name("main") => Some(*serial),
        _ => None,
    }) {
        Some(serial) => serial,
        None => panic!("no energize intention: {effects:?}"),
    }
}

/// J1: catches sending energize before durability, or accepting another journal serial.
#[test]
fn journal_success_is_required_and_the_wrong_serial_cannot_change_state() {
    let mut engine = ready();
    let effects = before_energize(&mut engine);
    let serial = intention(&effects);
    assert!(matches!(
        engine.handle(Input::Safety(Box::new(SafetyInput::JournalResult {
            serial: JournalSerial(serial.0 + 1),
            now: Nanos(0),
            result: Ok(())
        }))),
        Err(EngineError::UnexpectedInput { .. })
    ));
    let effects = send(
        &mut engine,
        SafetyInput::JournalResult {
            serial,
            now: Nanos(0),
            result: Ok(()),
        },
    );
    assert_eq!(call(effects).member, name("on"));
}

/// F1: an invalidation ordered after sending a read defeats it even at the same nanosecond.
#[test]
fn on_and_clear_trip_reread_after_same_time_device_invalidations() {
    for verb in ["on", "clear_trip"] {
        for reason in [Invalidation::RemoteLocalChanged, Invalidation::Tripped] {
            let text = format!("uses supply main\n\ntest Fresh\n  main.{verb}\n");
            let mut engine = super::arming::ready_for(&text);
            let out = engine
                .handle(Input::Started {
                    now: Nanos(0),
                    opened: description().devices.remove(0).roles,
                })
                .unwrap();
            let first = call(out);
            assert_eq!(first.member, name("setpoint"));
            send(
                &mut engine,
                SafetyInput::Invalidated {
                    now: Nanos(0),
                    device: name("psu"),
                    reason,
                },
            );
            let values = vec![
                field("voltage", Value::Quantity(volts(12, 0))),
                field("limit", Value::Quantity(amps(2, 0))),
            ];
            let out = engine
                .handle(Input::Reply {
                    serial: first.serial,
                    reply: CallReply::Done {
                        values: values.clone(),
                    },
                    at: point(0),
                })
                .unwrap();
            assert!(
                !out.iter()
                    .any(|e| matches!(e, Effect::Safety(SafetyEffect::Journal { .. })))
            );
            let second = call(out);
            assert_eq!(second.member, name("setpoint"));
            assert_eq!(second.serial.0, first.serial.0 + 1);
            let out = engine
                .handle(Input::Reply {
                    serial: second.serial,
                    reply: CallReply::Done { values },
                    at: point(0),
                })
                .unwrap();
            let serial = intention(&out);
            let out = send(
                &mut engine,
                SafetyInput::JournalResult {
                    serial,
                    now: Nanos(0),
                    result: Ok(()),
                },
            );
            assert_eq!(call(out).member, name(verb));
        }
    }
}

/// J1/J3: catches energizing on a failed intention and dropping safety when recording fails.
#[test]
fn failed_intention_starts_safety_and_record_failure_suppresses_only_recording() {
    for record_failure in [false, true] {
        let mut engine = ready();
        let effects = before_energize(&mut engine);
        let serial = intention(&effects);
        if record_failure {
            let effects = send(
                &mut engine,
                SafetyInput::RecordFailed {
                    now: Nanos(0),
                    detail: failure(),
                },
            );
            assert!(
                effects
                    .iter()
                    .any(|e| matches!(e, Effect::Safety(SafetyEffect::Safe { .. })))
            );
            assert!(
                !effects
                    .iter()
                    .any(|e| matches!(e, Effect::Record(_) | Effect::Capture { .. }))
            );
        }
        let effects = send(
            &mut engine,
            SafetyInput::JournalResult {
                serial,
                now: Nanos(0),
                result: Err(failure()),
            },
        );
        assert!(!effects.iter().any(|e| matches!(e, Effect::Call { .. })));
        if record_failure {
            assert!(
                !effects
                    .iter()
                    .any(|e| matches!(e, Effect::Record(_) | Effect::Capture { .. }))
            );
        } else {
            assert!(not_sent(&effects, "fixture_write_failed"), "{effects:?}");
            assert!(effects.iter().any(|e| matches!(e, Effect::Record(EventBody::Fault(f)) if f.kind == FaultKind::JournalWriteFailed)));
            assert!(
                effects
                    .iter()
                    .any(|e| matches!(e, Effect::Safety(SafetyEffect::Safe { .. })))
            );
        }
    }
}

/// L2: catches opening a second process when the first adapter's end is unknown.
#[test]
fn unknown_adapter_termination_never_restarts_and_closes_channels_as_unknown() {
    let mut engine = ready();
    let effects = send(
        &mut engine,
        SafetyInput::Control {
            now: Nanos(0),
            control: SessionControl::Safety,
        },
    );
    assert!(
        effects
            .iter()
            .any(|e| matches!(e, Effect::Safety(SafetyEffect::Safe { .. })))
    );
    let effects = send(
        &mut engine,
        SafetyInput::Safed {
            device: name("psu"),
            outcome: ExchangeOutcome::NotSent { detail: failure() },
            channels: Vec::new(),
            at: point(0),
        },
    );
    assert!(
        !effects
            .iter()
            .any(|e| matches!(e, Effect::Safety(SafetyEffect::EndAdapter { .. })))
    );
    let effects = send(
        &mut engine,
        SafetyInput::Wake {
            now: Nanos(1_000_000_000),
        },
    );
    assert!(
        effects
            .iter()
            .any(|e| matches!(e, Effect::Safety(SafetyEffect::EndAdapter { .. })))
    );
    let effects = send(
        &mut engine,
        SafetyInput::AdapterEnded {
            now: Nanos(1_000_000_000),
            connection: name("c1"),
            outcome: ExchangeOutcome::Unknown {
                cause: UnknownCause::Deadline,
                detail: failure(),
            },
        },
    );
    assert!(
        !effects
            .iter()
            .any(|e| matches!(e, Effect::Safety(SafetyEffect::RestartSafeOnly { .. })))
    );
    assert!(effects.iter().any(
        |e| matches!(e, Effect::Record(EventBody::EndState(end)) if end.state == EndState::Unknown)
    ));
    assert!(effects.iter().any(
        |e| matches!(e, Effect::Record(EventBody::Ladder(l)) if l.step == LadderStep::Unknown)
    ));
    assert!(
        effects
            .iter()
            .any(|e| matches!(e, Effect::Finished(RunEnd::Interrupted)))
    );
}

/// L1/L2: a restarted adapter runs the declared confirmation after its saved plan.
/// Every failure cut uses the injected engine clock and permits only one restart.
#[test]
fn cancellation_restart_and_second_attempt_have_one_bounded_path() {
    for failure_step in ["end", "restart", "store", "safe", "confirmed"] {
        let mut engine = ready();
        let out = engine
            .handle(Input::Started {
                now: Nanos(0),
                opened: description().devices.remove(0).roles,
            })
            .unwrap();
        let pending = call(out);
        let out = send(
            &mut engine,
            SafetyInput::Control {
                now: Nanos(0),
                control: SessionControl::Safety,
            },
        );
        assert!(out.iter().any(|e| matches!(e, Effect::Safety(SafetyEffect::Cancel { serial, .. }) if *serial == pending.serial)));
        let out = send(
            &mut engine,
            SafetyInput::Wake {
                now: Nanos(999_999_999),
            },
        );
        assert!(
            !out.iter()
                .any(|e| matches!(e, Effect::Safety(SafetyEffect::EndAdapter { .. })))
        );
        let out = send(
            &mut engine,
            SafetyInput::Wake {
                now: Nanos(1_000_000_000),
            },
        );
        assert!(
            out.iter()
                .any(|e| matches!(e, Effect::Safety(SafetyEffect::EndAdapter { .. })))
        );
        assert!(out.iter().any(|e| matches!(e, Effect::Record(EventBody::Action(action)) if action.outcome == hbs_record::ActionOutcome::Issued(hbs_record::LineOutcome::Unknown))));
        if failure_step == "end" {
            let out = send(
                &mut engine,
                SafetyInput::Wake {
                    now: Nanos(2_000_000_000),
                },
            );
            // The deadline closes the channel unknown; the end's answer is still owed and the
            // run ends with it, never with a restart (ENG-LATE).
            assert!(out.iter().any(|e| matches!(e, Effect::Record(EventBody::EndState(end)) if end.state == EndState::Unknown)));
            assert!(!out.iter().any(|e| matches!(e, Effect::Finished(_))));
            let out = send(
                &mut engine,
                SafetyInput::AdapterEnded {
                    now: Nanos(2_000_000_000),
                    connection: name("c1"),
                    outcome: ExchangeOutcome::Done,
                },
            );
            assert!(
                out.iter()
                    .any(|e| matches!(e, Effect::Finished(RunEnd::Interrupted)))
            );
            assert!(
                !out.iter()
                    .any(|e| matches!(e, Effect::Safety(SafetyEffect::RestartSafeOnly { .. })))
            );
            continue;
        }
        let out = send(
            &mut engine,
            SafetyInput::AdapterEnded {
                now: Nanos(1_000_000_000),
                connection: name("c1"),
                outcome: ExchangeOutcome::Done,
            },
        );
        assert!(
            out.iter()
                .any(|e| matches!(e, Effect::Safety(SafetyEffect::RestartSafeOnly { .. })))
        );
        if failure_step == "restart" {
            let out = send(
                &mut engine,
                SafetyInput::Wake {
                    now: Nanos(2_000_000_000),
                },
            );
            assert!(out.iter().any(|e| matches!(e, Effect::Record(EventBody::EndState(end)) if end.state == EndState::Unknown)));
            // The restart's answer is still owed; the run ends with it (ENG-LATE).
            assert!(!out.iter().any(|e| matches!(e, Effect::Finished(_))));
            let out = send(
                &mut engine,
                SafetyInput::Restarted {
                    now: Nanos(2_000_000_000),
                    connection: name("c1"),
                    outcome: ExchangeOutcome::NotSent { detail: failure() },
                    devices: Vec::new(),
                },
            );
            assert!(
                out.iter()
                    .any(|e| matches!(e, Effect::Finished(RunEnd::Interrupted)))
            );
            continue;
        }
        let out = send(
            &mut engine,
            SafetyInput::Restarted {
                now: Nanos(1_000_000_000),
                connection: name("c1"),
                outcome: ExchangeOutcome::Done,
                devices: description().devices,
            },
        );
        assert!(out.iter().any(|e| matches!(
            e,
            Effect::Safety(SafetyEffect::StorePlan { revision: 1, .. })
        )));
        assert!(!out.iter().any(|e| matches!(
            e,
            Effect::Call { .. } | Effect::Safety(SafetyEffect::Safe { .. })
        )));
        if failure_step == "store" {
            let out = send(
                &mut engine,
                SafetyInput::Wake {
                    now: Nanos(2_000_000_000),
                },
            );
            assert!(!out.iter().any(|e| matches!(
                e,
                Effect::Safety(
                    SafetyEffect::EndAdapter { .. } | SafetyEffect::RestartSafeOnly { .. }
                )
            )));
            let out = send(
                &mut engine,
                SafetyInput::Wake {
                    now: Nanos(7_000_000_000),
                },
            );
            assert!(
                out.iter()
                    .any(|e| matches!(e, Effect::Finished(RunEnd::Interrupted)))
            );
            continue;
        }
        let out = send(
            &mut engine,
            SafetyInput::PlanStored {
                now: Nanos(1_000_000_000),
                device: name("psu"),
                revision: 1,
                outcome: ExchangeOutcome::Done,
            },
        );
        assert!(out.iter().any(|e| matches!(
            e,
            Effect::Safety(SafetyEffect::Safe {
                deadline_ms: 5000,
                ..
            })
        )));
        if failure_step == "confirmed" {
            let out = send(
                &mut engine,
                SafetyInput::Safed {
                    device: name("psu"),
                    outcome: ExchangeOutcome::Done,
                    channels: vec![SessionSafeResult {
                        endpoint: "out".into(),
                        channel: "1".into(),
                        commanded: Some(true),
                        reason: None,
                    }],
                    at: point(1000),
                },
            );
            let read = call(out);
            assert_eq!(read.member, name("output"));
            assert_eq!(read.cause, CallCause::SafeConfirm);
            let out = engine
                .handle(Input::Reply {
                    serial: read.serial,
                    reply: CallReply::Done {
                        values: vec![field("output", Value::Word(name("off")))],
                    },
                    at: point(1000),
                })
                .unwrap();
            assert!(out.iter().any(|e| matches!(e, Effect::Record(EventBody::EndState(end)) if end.state == EndState::Confirmed)));
            assert!(out.iter().any(|e| matches!(
                e,
                Effect::Safety(SafetyEffect::Journal {
                    change: JournalChange::Settle(JournalSettlement::Confirmed),
                    ..
                })
            )));
            continue;
        }
        let out = send(
            &mut engine,
            SafetyInput::Safed {
                device: name("psu"),
                outcome: ExchangeOutcome::NotSent { detail: failure() },
                channels: Vec::new(),
                at: point(1000),
            },
        );
        assert!(
            !out.iter()
                .any(|e| matches!(e, Effect::Call { .. } | Effect::Finished(_)))
        );
        let out = send(
            &mut engine,
            SafetyInput::Wake {
                now: Nanos(5_999_999_999),
            },
        );
        assert!(!out.iter().any(|e| matches!(e, Effect::Finished(_))));
        let out = send(
            &mut engine,
            SafetyInput::Wake {
                now: Nanos(6_000_000_000),
            },
        );
        assert!(out.iter().any(|e| matches!(e, Effect::Record(EventBody::EndState(end)) if end.state == EndState::Unknown && end.reason.as_ref().is_some_and(|r| r.kind == "fixture_write_failed"))));
        assert!(
            out.iter()
                .any(|e| matches!(e, Effect::Finished(RunEnd::Interrupted)))
        );
        assert!(!out.iter().any(|e| matches!(
            e,
            Effect::Call { .. }
                | Effect::Safety(
                    SafetyEffect::EndAdapter { .. } | SafetyEffect::RestartSafeOnly { .. }
                )
        )));
    }
}

/// F2: catches using a fresh-read result after a trip while its journal acknowledgment waits.
#[test]
fn invalidation_during_journal_wait_cannot_release_the_checked_call() {
    let mut engine = ready();
    let effects = before_energize(&mut engine);
    let serial = intention(&effects);
    let invalidated = send(
        &mut engine,
        SafetyInput::Invalidated {
            now: Nanos(0),
            device: name("psu"),
            reason: Invalidation::Tripped,
        },
    );
    assert!(
        not_sent(&invalidated, "authorization_invalidated"),
        "{invalidated:?}"
    );
    let effects = send(
        &mut engine,
        SafetyInput::JournalResult {
            serial,
            now: Nanos(0),
            result: Ok(()),
        },
    );
    assert!(!effects.iter().any(|e| matches!(e, Effect::Call { .. })));
}

/// A1 F4: safety before the intent ack records the original guarded line exactly once.
#[test]
fn explicit_safety_records_the_unsent_authorization() {
    let mut engine = ready();
    let effects = before_energize(&mut engine);
    intention(&effects);
    let out = send(
        &mut engine,
        SafetyInput::Control {
            now: Nanos(0),
            control: SessionControl::Safety,
        },
    );
    assert!(not_sent(&out, "safety_requested"), "{out:?}");
    assert!(!out.iter().any(|e| matches!(e, Effect::Call { .. })));
}

#[test]
fn a_record_write_failure_on_the_first_stored_plan_finishes_safety_without_arming() {
    let mut engine = super::arming::engine_for("uses supply main\n\ntest Record\n  main.off\n");
    let now = Nanos(0);
    let opened = send(
        &mut engine,
        SafetyInput::SessionOpened {
            now,
            session: description(),
        },
    );
    assert!(opened.iter().any(|e|matches!(e,Effect::Safety(SafetyEffect::StorePlan{device,revision:1,..}) if *device==name("psu"))));
    let saved = send(
        &mut engine,
        SafetyInput::PlanStored {
            now,
            device: name("psu"),
            revision: 1,
            outcome: ExchangeOutcome::Done,
        },
    );
    assert!(saved.iter().any(|e|matches!(e,Effect::Record(EventBody::SafePlan(plan)) if plan.revision==1 && plan.outcome==hbs_record::LineOutcome::Done)));
    // The host cannot append that very SafePlan event. No later write may appear.
    let mut effects = send(
        &mut engine,
        SafetyInput::RecordFailed {
            now,
            detail: failure(),
        },
    );
    let mut commanded = false;
    let mut confirmed = false;
    for _ in 0..12 {
        assert!(
            !effects
                .iter()
                .any(|e| matches!(e, Effect::Record(_) | Effect::Capture { .. }))
        );
        if effects
            .iter()
            .any(|e| matches!(e, Effect::Finished(RunEnd::Interrupted)))
        {
            assert!(commanded && confirmed);
            assert!(engine.is_finished());
            return;
        }
        let mut replies = Vec::new();
        for effect in effects {
            match effect {
                Effect::Safety(SafetyEffect::Safe { device, .. }) => {
                    assert_eq!(device, name("psu"));
                    assert!(!commanded);
                    commanded = true;
                    replies.extend(send(
                        &mut engine,
                        SafetyInput::Safed {
                            device,
                            outcome: ExchangeOutcome::Done,
                            channels: vec![SessionSafeResult {
                                endpoint: "out".into(),
                                channel: "1".into(),
                                commanded: Some(true),
                                reason: None,
                            }],
                            at: point(0),
                        },
                    ));
                }
                Effect::Call { call, .. } => {
                    let call = call.into_parts();
                    assert_eq!(
                        (call.role, call.member, call.cause),
                        (name("main"), name("output"), CallCause::SafeConfirm)
                    );
                    assert!(commanded && !confirmed);
                    confirmed = true;
                    replies.extend(
                        engine
                            .handle(Input::Reply {
                                serial: call.serial,
                                reply: CallReply::Done {
                                    values: vec![field("output", Value::Word(name("off")))],
                                },
                                at: point(0),
                            })
                            .unwrap(),
                    );
                }
                Effect::Safety(SafetyEffect::Journal { serial, .. }) => replies.extend(send(
                    &mut engine,
                    SafetyInput::JournalResult {
                        now,
                        serial,
                        result: Ok(()),
                    },
                )),
                Effect::Safety(SafetyEffect::WakeAt { .. }) => {}
                other => panic!("unexpected effect after first plan record failure: {other:?}"),
            }
        }
        effects = replies;
    }
    panic!("first stored plan record failure never completed safety")
}
