//! Hand inputs at the notification and restart boundaries of an armed endpoint.
use super::arming::{arm_with_readback, description, field, send};
use hbs_engine::*;
use hbs_record::{ConnectionAction, ControlLoss, EndState, EventBody};
use hbs_schema::{Detail, Nanos, TimeSpan, Value, fixtures::name};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Boundary {
    Cancel,
    Reopen,
    Store,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Fault {
    Refuse,
    Deadline,
    Closed,
    ControlEof,
    Restored,
}

#[test]
fn cancel_reopen_and_restoring_the_plan_fail_on_the_affected_connection_only() {
    for position in [Boundary::Cancel, Boundary::Reopen, Boundary::Store] {
        for fault in [
            Fault::Refuse,
            Fault::Deadline,
            Fault::Closed,
            Fault::ControlEof,
            Fault::Restored,
        ] {
            if position == Boundary::Cancel && matches!(fault, Fault::Deadline | Fault::ControlEof)
            {
                continue; // A notification has no answer. Its send refusal and pipe loss are observable.
            }
            if fault == Fault::Restored && position != Boundary::Store {
                continue;
            }
            let (opened, roles) = super::interruption::opened_with(
                true,
                true,
                "uses supply main\nuses can bus\n\ntest Power\n  main.set voltage=12V limit=2A\n  main.on\n",
            );
            let mut engine = opened;
            arm_with_readback(&mut engine, Nanos(0));
            let zero = Nanos(0);
            let start = engine
                .handle(Input::Started {
                    now: zero,
                    opened: roles,
                })
                .unwrap();
            assert!(start.iter().any(|e| matches!(e, Effect::Call { .. })));
            let effect = send(
                &mut engine,
                SafetyInput::Control {
                    now: zero,
                    control: SessionControl::Safety,
                },
            );
            assert!(
                effect
                    .iter()
                    .any(|e| matches!(e, Effect::Safety(SafetyEffect::Cancel { .. })))
            );
            let why = || Detail {
                kind: "gate_ladder_fault".to_owned(),
                text: None,
            };
            let loss = |now, outstanding| SafetyInput::ConnectionFailed {
                now,
                connection: name("c1"),
                failure: if fault == Fault::Closed {
                    ConnectionFailure::Closed
                } else {
                    ConnectionFailure::Unresponsive
                },
                outstanding,
                detail: why(),
            };
            let outcome = || match fault {
                Fault::Refuse => ExchangeOutcome::AdapterRejected { detail: why() },
                Fault::Deadline => ExchangeOutcome::Unknown {
                    cause: UnknownCause::Deadline,
                    detail: why(),
                },
                _ => ExchangeOutcome::Done,
            };
            assert_eq!(effect.iter().filter(|e|matches!(e,Effect::Safety(SafetyEffect::Safe{device,..}) if *device==name("can_device"))).count(),1);
            let mut observed = effect;
            if position == Boundary::Cancel {
                observed.extend(send(
                    &mut engine,
                    loss(zero, Outstanding::Written(UnknownCause::ReplyLost)),
                ));
                assert!(observed.iter().any(|e| matches!(e,Effect::Record(EventBody::Connection(c)) if c.connection=="c1" && c.action==if fault==Fault::Closed{ConnectionAction::Lost}else{ConnectionAction::Unresponsive})));
            }
            let now = Nanos(1_000_000_000);
            observed.extend(send(&mut engine, SafetyInput::Wake { now }));
            assert!(
                observed
                    .iter()
                    .any(|e| matches!(e, Effect::Safety(SafetyEffect::EndAdapter { .. })))
            );
            observed.extend(send(
                &mut engine,
                SafetyInput::AdapterEnded {
                    now,
                    connection: name("c1"),
                    outcome: ExchangeOutcome::Done,
                },
            ));
            assert_eq!(
                observed
                    .iter()
                    .filter(|e| matches!(e, Effect::Safety(SafetyEffect::RestartSafeOnly { .. })))
                    .count(),
                1
            );
            if position == Boundary::Reopen && fault == Fault::Closed {
                observed.extend(send(&mut engine, loss(now, Outstanding::None)));
                // ENG-LATE: the loss closed the channel unknown while the restart was owed. Its
                // one answer still comes and is a late result: recorded, never a restart.
                assert!(!engine.is_finished());
                observed.extend(send(
                    &mut engine,
                    SafetyInput::Restarted {
                        now,
                        connection: name("c1"),
                        outcome: ExchangeOutcome::NotSent { detail: why() },
                        devices: vec![],
                    },
                ));
                assert!(observed.iter().any(|e| matches!(e, Effect::Record(EventBody::Connection(c)) if c.connection == "c1" && c.action == ConnectionAction::RestartFailedLate)));
            } else if position == Boundary::Cancel
                || position == Boundary::Reopen && matches!(fault, Fault::Refuse | Fault::Deadline)
            {
                observed.extend(send(
                    &mut engine,
                    SafetyInput::Restarted {
                        now,
                        connection: name("c1"),
                        outcome: if position == Boundary::Cancel {
                            ExchangeOutcome::NotSent { detail: why() }
                        } else {
                            outcome()
                        },
                        devices: vec![],
                    },
                ));
            } else {
                if position == Boundary::Reopen {
                    observed.extend(send(
                        &mut engine,
                        SafetyInput::ControlLost {
                            now,
                            reason: ControlLoss::Eof,
                        },
                    ));
                }
                observed.extend(send(
                    &mut engine,
                    SafetyInput::Restarted {
                        now,
                        connection: name("c1"),
                        outcome: ExchangeOutcome::Done,
                        devices: description().devices,
                    },
                ));
                assert!(observed.iter().any(|e| matches!(
                    e,
                    Effect::Safety(SafetyEffect::StorePlan { revision: 1, .. })
                )));
                if fault == Fault::Closed {
                    observed.extend(send(
                        &mut engine,
                        loss(now, Outstanding::Written(UnknownCause::ReplyLost)),
                    ));
                } else {
                    if position == Boundary::Store && fault == Fault::ControlEof {
                        observed.extend(send(
                            &mut engine,
                            SafetyInput::ControlLost {
                                now,
                                reason: ControlLoss::Eof,
                            },
                        ));
                    }
                    let store_outcome = if fault == Fault::ControlEof {
                        ExchangeOutcome::NotSent { detail: why() }
                    } else {
                        outcome()
                    };
                    observed.extend(send(
                        &mut engine,
                        SafetyInput::PlanStored {
                            now,
                            device: name("psu"),
                            revision: 1,
                            outcome: store_outcome,
                        },
                    ));
                    if fault == Fault::Restored {
                        assert!(observed.iter().any(|e|matches!(e,Effect::Safety(SafetyEffect::Safe{device,..}) if device==&name("psu"))));
                        observed.extend(confirm_channel(
                            &mut engine,
                            "psu",
                            "main",
                            "1",
                            "output",
                            now,
                        ));
                    }
                    for now in [Nanos(2_000_000_000), Nanos(7_000_000_000)] {
                        if !engine.is_finished() {
                            observed.extend(send(&mut engine, SafetyInput::Wake { now }));
                        }
                    }
                }
            }
            let expected = if fault == Fault::Restored {
                EndState::Confirmed
            } else {
                EndState::Unknown
            };
            assert!(observed.iter().any(|e|matches!(e,Effect::Record(EventBody::EndState(end)) if end.role==name("main") && end.channel=="1" && end.state==expected)), "{position:?} {fault:?}: {observed:?}");
            assert!(!engine.is_finished());
            assert!(!observed.iter().any(
                |e| matches!(e,Effect::Record(EventBody::EndState(end)) if end.role==name("bus"))
            ));
            observed.extend(confirm_channel(
                &mut engine,
                "can_device",
                "bus",
                "2",
                "state",
                Nanos(11_100_000_000),
            ));
            let bus_end_states = observed
                .iter()
                .filter_map(|effect| match effect {
                    Effect::Record(EventBody::EndState(end)) if end.role == name("bus") => {
                        Some((end.channel.as_str(), end.state))
                    }
                    _ => None,
                })
                .collect::<Vec<_>>();
            assert_eq!(bus_end_states, [("2", EndState::Confirmed)]);
            assert!(!observed.iter().any(|effect| matches!(
                effect,
                Effect::Safety(SafetyEffect::RestartSafeOnly { connection } | SafetyEffect::EndAdapter { connection })
                    if *connection == name("c2")
            )));
            assert_eq!(observed.iter().filter(|e|matches!(e,Effect::Safety(SafetyEffect::Safe{device,..}) if *device==name("can_device"))).count(),1);
            assert!(
                observed
                    .iter()
                    .any(|e| matches!(e, Effect::Finished(RunEnd::Interrupted)))
            );
            assert_eq!(
                observed
                    .iter()
                    .filter(|e| matches!(e, Effect::Safety(SafetyEffect::RestartSafeOnly { .. })))
                    .count(),
                1
            );
            if fault == Fault::ControlEof {
                assert!(
                    observed
                        .iter()
                        .any(|e| matches!(e, Effect::Record(EventBody::ControlLost(_))))
                );
            }
        }
    }
}

fn confirm_channel(
    engine: &mut Engine,
    device: &str,
    role: &str,
    channel: &str,
    reading: &str,
    now: Nanos,
) -> Vec<Effect> {
    let at = TimeSpan {
        start: now,
        end: now,
    };
    let safed = send(
        engine,
        SafetyInput::Safed {
            device: name(device),
            outcome: ExchangeOutcome::Done,
            channels: vec![SessionSafeResult {
                endpoint: "out".into(),
                channel: channel.into(),
                commanded: Some(true),
                reason: None,
            }],
            at,
        },
    );
    let mut effects = Vec::new();
    let mut read = None;
    for effect in safed {
        match effect {
            Effect::Call { call, .. } => {
                assert!(
                    read.replace(call.into_parts()).is_none(),
                    "extra call on {device}"
                );
            }
            other => effects.push(other),
        }
    }
    let read = read.unwrap_or_else(|| panic!("missing confirmation on {device}"));
    assert_eq!(
        (read.role, read.member, read.cause),
        (name(role), name(reading), CallCause::SafeConfirm)
    );
    let reply = Input::Reply {
        serial: read.serial,
        reply: CallReply::Done {
            values: vec![field(reading, Value::Word(name("off")))],
        },
        at,
    };
    effects.extend(
        engine
            .handle(reply)
            .unwrap_or_else(|e| panic!("{device} confirmation: {e:?}")),
    );
    let mut i = 0;
    while i < effects.len() {
        if let Effect::Safety(SafetyEffect::Journal { serial, .. }) = &effects[i] {
            effects.extend(send(
                engine,
                SafetyInput::JournalResult {
                    now,
                    serial: *serial,
                    result: Ok(()),
                },
            ));
        }
        i += 1;
    }
    effects
}
