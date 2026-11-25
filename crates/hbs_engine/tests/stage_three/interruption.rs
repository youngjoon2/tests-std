//! Stream exchanges, loss and independent safety lanes with hand supplied host facts.
mod late;

use super::arming::{arm_with_readback, description, field, ready, send};
use hbs_bench::fixtures::dut_ecu_a;
use hbs_catalog::fixtures::std_registry_declared;
use hbs_engine::*;
use hbs_record::{ControlLoss, EndState, EventBody, LineOutcome, StreamRef};
use hbs_schema::fixtures::name;
use hbs_schema::{Nanos, TimeSpan, Value};
use std::sync::Arc;

fn input(engine: &mut Engine, input: Input) -> Vec<Effect> {
    match engine.handle(input) {
        Ok(out) => out,
        Err(error) => panic!("input: {error:?}"),
    }
}

fn point(ms: u64) -> TimeSpan {
    TimeSpan {
        start: Nanos(ms * 1_000_000),
        end: Nanos(ms * 1_000_000),
    }
}

fn opened() -> (Engine, Vec<OpenedRole>) {
    opened_with(
        false,
        true,
        "uses supply main\nuses can bus\n\ntest Stream\n  main.off\n    within 1s\n      expect bus.frame id=0x123\n",
    )
}

pub(super) fn opened_with(
    independent: bool,
    common_counter: bool,
    text: &str,
) -> (Engine, Vec<OpenedRole>) {
    opened_for(
        fixtures::rehearsal_config(1000),
        independent,
        common_counter,
        text,
    )
}

fn opened_for(
    config: RunConfig,
    independent: bool,
    common_counter: bool,
    text: &str,
) -> (Engine, Vec<OpenedRole>) {
    let (mut engine, roles, initial) = pending_for(config, independent, common_counter, text);
    let out = send(
        &mut engine,
        SafetyInput::PlanStored {
            now: Nanos(0),
            device: name("psu"),
            revision: 1,
            outcome: ExchangeOutcome::Done,
        },
    );
    let plans = if independent { &initial } else { &out };
    assert!(plans.iter().any(|e| matches!(e, Effect::Safety(SafetyEffect::StorePlan { device, entries, .. }) if *device == name("can_device") && entries.len() == 1 && entries[0].target == name("bus_off") && entries[0].delay_ms == 11100)), "{plans:?}");
    let out = send(
        &mut engine,
        SafetyInput::PlanStored {
            now: Nanos(0),
            device: name("can_device"),
            revision: 1,
            outcome: ExchangeOutcome::Done,
        },
    );
    assert!(out.iter().any(|e| matches!(e, Effect::Record(EventBody::SafePlan(p)) if p.role == name("bus") && p.nothing.is_none())));
    (engine, roles)
}

fn pending_plans(
    independent: bool,
    common_counter: bool,
    text: &str,
) -> (Engine, Vec<OpenedRole>, Vec<Effect>) {
    pending_for(
        fixtures::rehearsal_config(1000),
        independent,
        common_counter,
        text,
    )
}

fn pending_for(
    config: RunConfig,
    independent: bool,
    common_counter: bool,
    text: &str,
) -> (Engine, Vec<OpenedRole>, Vec<Effect>) {
    let registry = std_registry_declared();
    let dut = dut_ecu_a();
    let plan = crate::stage_two::runnable(&[text], &registry, &dut);
    let mut engine = match Engine::new(plan, Arc::new(registry), Arc::new(dut), config) {
        Ok(engine) => engine,
        Err(error) => panic!("engine: {error:?}"),
    };
    let mut session = description();
    session.connections[0].common_counter = common_counter;
    let mut bus = session.devices[0].clone();
    bus.name = name("can_device");
    bus.roles = vec![OpenedRole {
        endpoint: "out".into(),
        role: name("bus"),
        channels: vec!["2".to_owned()],
        ratings: Vec::new(),
        groups: Vec::new(),
    }];
    bus.declared_groups.clear();
    if independent {
        let mut connection = session.connections[0].clone();
        connection.name = name("c2");
        connection.job.connection = "c2".to_owned();
        session.connections.push(connection);
        bus.connection = name("c2");
    }
    session.devices.push(bus);
    let roles = session
        .devices
        .iter()
        .flat_map(|d| d.roles.clone())
        .collect();
    let initial = send(
        &mut engine,
        SafetyInput::SessionOpened {
            now: Nanos(0),
            session,
        },
    );
    (engine, roles, initial)
}

/// I6/L1: catches losing the store result or accepting a late ACK that sends a second store.
#[test]
fn failed_storage_is_recorded_and_late_ack_cannot_restart_the_connection_queue() {
    for loss in [
        None,
        Some(Outstanding::NotWritten),
        Some(Outstanding::Written(UnknownCause::ReplyLost)),
    ] {
        let (mut engine, _, initial) = pending_plans(
            false,
            true,
            "uses supply main\nuses can bus\n\ntest Loss\n  main.off\n",
        );
        assert_eq!(
            initial
                .iter()
                .filter(|e| matches!(e, Effect::Safety(SafetyEffect::StorePlan { .. })))
                .count(),
            1
        );
        let now = Nanos(1_000_000_000);
        let out = send(
            &mut engine,
            match loss {
                None => SafetyInput::Wake { now },
                Some(outstanding) => SafetyInput::ConnectionFailed {
                    now,
                    connection: name("c1"),
                    failure: ConnectionFailure::Closed,
                    outstanding,
                    detail: hbs_schema::Detail {
                        kind: "fixture_loss".to_owned(),
                        text: None,
                    },
                },
            },
        );
        let expected = if loss == Some(Outstanding::NotWritten) {
            LineOutcome::NotSent
        } else {
            LineOutcome::Unknown
        };
        assert!(out.iter().any(|e| matches!(e, Effect::Record(EventBody::SafePlan(p))
            if p.role == name("main") && p.revision == 1 && p.outcome == expected && p.detail.is_some())), "{out:?}");
        assert!(
            !out.iter()
                .any(|e| matches!(e, Effect::Safety(SafetyEffect::StorePlan { .. })))
        );
        assert!(
            engine
                .handle(Input::Safety(Box::new(SafetyInput::PlanStored {
                    now,
                    device: name("psu"),
                    revision: 1,
                    outcome: ExchangeOutcome::Done,
                })))
                .is_err()
        );
        let out = send(
            &mut engine,
            SafetyInput::Control {
                now,
                control: SessionControl::Safety,
            },
        );
        assert!(!out.iter().any(|e| matches!(
            e,
            Effect::Safety(SafetyEffect::StorePlan { .. } | SafetyEffect::Safe { .. })
        )));
    }
}

/// L1: catches an unanswered safe request vanishing into an end-state without its exchange.
#[test]
fn a_lost_safe_exchange_preserves_written_status_time_and_cause() {
    for loss in [
        None,
        Some(Outstanding::NotWritten),
        Some(Outstanding::Written(UnknownCause::ReplyLost)),
    ] {
        let mut engine = ready();
        let start = Nanos(100_000_000);
        let out = send(
            &mut engine,
            SafetyInput::Control {
                now: start,
                control: SessionControl::Safety,
            },
        );
        let deadline = out
            .iter()
            .find_map(|e| match e {
                Effect::Safety(SafetyEffect::Safe { deadline_ms, .. }) => Some(*deadline_ms),
                _ => None,
            })
            .expect("safe request");
        let now = Nanos(start.0 + deadline * 1_000_000);
        if loss.is_some() {
            assert!(
                engine
                    .handle(Input::Safety(Box::new(SafetyInput::ConnectionFailed {
                        now,
                        connection: name("c1"),
                        failure: ConnectionFailure::Closed,
                        outstanding: Outstanding::None,
                        detail: hbs_schema::Detail {
                            kind: "fixture_loss".to_owned(),
                            text: None
                        },
                    })))
                    .is_err()
            );
        }
        let out = send(
            &mut engine,
            match loss {
                None => SafetyInput::Wake { now },
                Some(outstanding) => SafetyInput::ConnectionFailed {
                    now,
                    connection: name("c1"),
                    failure: ConnectionFailure::Closed,
                    outstanding,
                    detail: hbs_schema::Detail {
                        kind: "fixture_loss".to_owned(),
                        text: None,
                    },
                },
            },
        );
        let written = loss != Some(Outstanding::NotWritten);
        let expected = if written {
            LineOutcome::Unknown
        } else {
            LineOutcome::NotSent
        };
        let safe = out
            .iter()
            .find_map(|e| match e {
                Effect::Record(EventBody::Safe(safe)) => Some(safe),
                _ => None,
            })
            .expect("lost safe record");
        assert_eq!(safe.outcome, expected);
        assert_eq!(safe.t, written.then_some(TimeSpan { start, end: now }));
        assert_eq!(safe.clock.is_some(), written);
        assert_eq!(
            safe.detail.as_ref().map(|d| d.kind.as_str()),
            Some(if loss.is_none() {
                "deadline"
            } else {
                "fixture_loss"
            })
        );
        assert!(safe.channels.is_empty());
        assert!(
            engine
                .handle(Input::Safety(Box::new(SafetyInput::Safed {
                    device: name("psu"),
                    outcome: ExchangeOutcome::Done,
                    channels: Vec::new(),
                    at: TimeSpan { start, end: now },
                })))
                .is_err()
        );
    }
}

/// O3/B11: a timer event inside a stream exchange must not move that exchange's start.
#[test]
fn stream_reply_interval_can_begin_before_an_intervening_wake() {
    let (mut engine, opened) = opened();
    let out = input(
        &mut engine,
        Input::Started {
            now: Nanos(0),
            opened,
        },
    );
    assert!(out.iter().any(|e| matches!(e, Effect::Subscribe { .. })));
    send(
        &mut engine,
        SafetyInput::Wake {
            now: Nanos(100_000_000),
        },
    );
    let out = input(
        &mut engine,
        Input::Subscribed {
            stream: StreamRef(1),
            outcome: ExchangeOutcome::Done,
            at: TimeSpan {
                start: Nanos(0),
                end: Nanos(200_000_000),
            },
        },
    );
    assert!(out.iter().any(|e| matches!(e, Effect::Record(EventBody::Subscribe(s))
        if s.outcome == LineOutcome::Done && s.t == Some(TimeSpan { start: Nanos(0), end: Nanos(200_000_000) }))));
}

/// L3: a silent first lane cannot hold back a second lane's safe result or confirmation.
#[test]
fn one_unresponsive_connection_does_not_block_another_connections_confirmation() {
    let (mut engine, _) = opened_with(
        true,
        true,
        "uses supply main\nuses can bus\n\ntest Stream\n  main.off\n    within 1s\n      expect bus.frame id=0x123\n",
    );
    let out = send(
        &mut engine,
        SafetyInput::Control {
            now: Nanos(0),
            control: SessionControl::Safety,
        },
    );
    assert_eq!(
        out.iter()
            .filter(|e| matches!(e, Effect::Safety(SafetyEffect::Safe { .. })))
            .count(),
        2
    );
    let out = send(
        &mut engine,
        SafetyInput::Safed {
            device: name("can_device"),
            outcome: ExchangeOutcome::Done,
            channels: vec![SessionSafeResult {
                endpoint: "out".into(),
                channel: "2".to_owned(),
                commanded: Some(true),
                reason: None,
            }],
            at: point(11100),
        },
    );
    assert!(out.iter().any(|e| matches!(e, Effect::Safety(SafetyEffect::EndAdapter { connection }) if *connection == name("c1"))));
    let call = match out.into_iter().find_map(|e| match e {
        Effect::Call { call, .. } => Some(call.into_parts()),
        _ => None,
    }) {
        Some(call) => call,
        None => panic!("healthy lane did not confirm"),
    };
    assert_eq!(call.role, name("bus"));
    let out = input(
        &mut engine,
        Input::Reply {
            serial: call.serial,
            reply: CallReply::Done {
                values: vec![field("state", Value::Word(name("off")))],
            },
            at: point(11100),
        },
    );
    assert!(out.iter().any(|e| matches!(e, Effect::Record(EventBody::EndState(end)) if end.role == name("bus") && end.state == EndState::Confirmed)));
    assert!(!out.iter().any(|e| matches!(e, Effect::Finished(_))));
}

/// O2: catches trusting a peer's clock label without the host's common-counter fact.
#[test]
fn only_a_verified_common_counter_can_narrow_event_evidence() {
    use hbs_schema::{ClockName, Origin, TimeInterval, Verdict};
    for (target, common) in [
        (RunTarget::Simulated, false),
        (RunTarget::Simulated, true),
        (RunTarget::Bench, false),
    ] {
        for clock in [ClockName::Engine, ClockName::Adapter] {
            let (mut engine, opened) = opened_for(
                RunConfig {
                    target,
                    ..fixtures::rehearsal_config(1000)
                },
                false,
                common,
                "uses supply main\nuses can bus\n\ntest Clock\n  main.off\n    within 200ms .. 1s\n      expect bus.frame id=0x123\n",
            );
            input(
                &mut engine,
                Input::Started {
                    now: Nanos(0),
                    opened,
                },
            );
            input(
                &mut engine,
                Input::Subscribed {
                    stream: StreamRef(1),
                    outcome: ExchangeOutcome::Done,
                    at: point(0),
                },
            );
            let out = input(
                &mut engine,
                Input::Marked {
                    stream: StreamRef(1),
                    outcome: ExchangeOutcome::Done,
                    mark_seq: Some(1),
                    at: point(0),
                },
            );
            let call = match out.into_iter().find_map(|e| match e {
                Effect::Call { call, .. } => Some(call.into_parts()),
                _ => None,
            }) {
                Some(call) => call,
                None => panic!("no opening command"),
            };
            input(
                &mut engine,
                Input::Reply {
                    serial: call.serial,
                    reply: CallReply::Done { values: Vec::new() },
                    at: point(0),
                },
            );
            let send_item = |engine: &mut Engine, seq, ms| {
                input(
                    engine,
                    Input::Stream {
                        stream: StreamRef(1),
                        at: Nanos(ms),
                        batch: StreamBatch {
                            unknown_fields: Vec::new(),
                            seq,
                            through: Some(hbs_record::LineThrough::Understood {
                                ns: Nanos(300_000_000),
                                clock,
                            }),
                            items: vec![ItemIn::Understood(StreamItem {
                                values: vec![
                                    (name("id"), Value::Int(0x123)),
                                    (name("data"), Value::Bytes(vec![1])),
                                    (name("dlc"), Value::Int(1)),
                                ],
                                origin: Origin::Measured,
                                t: TimeInterval {
                                    earliest: Some(Nanos(300_000_000)),
                                    latest: Nanos(300_000_000),
                                },
                                clock,
                            })],
                        },
                    },
                )
            };
            let late = send_item(&mut engine, 1, 250_000_000);
            assert!(late.iter().any(|e| matches!(e, Effect::Record(EventBody::Stream(s)) if s.seq == 1 && s.at == Nanos(250_000_000) && s.clock == hbs_schema::ClockName::Engine && matches!(s.items.as_slice(), [hbs_record::StreamItemLine::Understood {clock: stamp_clock, t, ..}] if *stamp_clock == clock && t.latest == Nanos(300_000_000)))));
            assert!(
                !late
                    .iter()
                    .any(|e| matches!(e, Effect::Record(EventBody::Verdict(_)))),
                "late pre-barrier item: {late:?}"
            );
            let out = send_item(&mut engine, 2, 300_000_000);
            let trusted = common && clock == ClockName::Engine;
            assert!(
                out.iter()
                    .any(|e| matches!(e, Effect::Record(EventBody::Stream(_))))
            );
            assert!(out.iter().any(|e| matches!(e, Effect::Record(EventBody::Verdict(v)) if v.verdict == if trusted { Verdict::Pass } else { Verdict::Inconclusive(hbs_schema::InconclusiveReason::EdgeStraddle) })), "common={common} clock={clock:?} {out:?}");
        }
    }
}

/// C1/L2: catches dropping subscription/barrier results or overlapping safety on their lane.
#[test]
fn loss_during_subscription_and_barrier_keeps_one_exchange_and_records_its_result() {
    for marked in [false, true] {
        for loss in [
            ControlLoss::Eof,
            ControlLoss::HeartbeatExpired,
            ControlLoss::OutputFailed,
        ] {
            for timeout in [false, true] {
                let (mut engine, opened) = opened();
                let out = input(
                    &mut engine,
                    Input::Started {
                        now: Nanos(0),
                        opened,
                    },
                );
                assert!(
                    out.iter().any(|e| matches!(
                        e,
                        Effect::Subscribe {
                            stream: StreamRef(1),
                            ..
                        }
                    )),
                    "{out:?}"
                );
                if marked {
                    let out = input(
                        &mut engine,
                        Input::Subscribed {
                            stream: StreamRef(1),
                            outcome: ExchangeOutcome::Done,
                            at: point(0),
                        },
                    );
                    assert!(
                        out.iter().any(|e| matches!(
                            e,
                            Effect::Mark {
                                stream: StreamRef(1),
                                ..
                            }
                        )),
                        "{out:?}"
                    );
                }
                let out = send(
                    &mut engine,
                    SafetyInput::ControlLost {
                        now: Nanos(0),
                        reason: loss,
                    },
                );
                assert!(out.iter().any(
                    |e| matches!(e, Effect::Record(EventBody::ControlLost(e)) if e.reason == loss)
                ));
                assert!(!out.iter().any(|e| matches!(
                    e,
                    Effect::Call { .. } | Effect::Safety(SafetyEffect::Safe { .. })
                )));
                let out = if timeout {
                    let before = send(
                        &mut engine,
                        SafetyInput::Wake {
                            now: Nanos(999_999_999),
                        },
                    );
                    assert!(
                        !before
                            .iter()
                            .any(|e| matches!(e, Effect::Safety(SafetyEffect::EndAdapter { .. })))
                    );
                    send(
                        &mut engine,
                        SafetyInput::Wake {
                            now: Nanos(1_000_000_000),
                        },
                    )
                } else if marked {
                    input(
                        &mut engine,
                        Input::Marked {
                            stream: StreamRef(1),
                            outcome: ExchangeOutcome::Done,
                            mark_seq: Some(7),
                            at: point(0),
                        },
                    )
                } else {
                    input(
                        &mut engine,
                        Input::Subscribed {
                            stream: StreamRef(1),
                            outcome: ExchangeOutcome::Done,
                            at: point(0),
                        },
                    )
                };
                let expected = if timeout {
                    LineOutcome::Unknown
                } else {
                    LineOutcome::Done
                };
                assert!(
                    out.iter().any(|e| match e {
                        Effect::Record(EventBody::Subscribe(s)) => !marked && s.outcome == expected,
                        Effect::Record(EventBody::Mark(m)) =>
                            marked
                                && m.outcome == expected
                                && m.mark_seq == if timeout { None } else { Some(7) },
                        _ => false,
                    }),
                    "{out:?}"
                );
                assert!(!out.iter().any(|e| matches!(
                    e,
                    Effect::Call { .. } | Effect::Finished(RunEnd::Completed)
                )));
                assert!(out.iter().any(|e| if timeout { matches!(e, Effect::Safety(SafetyEffect::EndAdapter { .. })) } else { matches!(e, Effect::Safety(SafetyEffect::Safe { device, .. }) if *device == name("psu")) }));
            }
        }
    }
}

/// L4 / decision 32: catches resetting the second device's delay and reading between safes.
#[test]
fn consecutive_devices_share_the_round_origin_before_any_confirmation_read() {
    let (mut engine, _) = opened();
    let out = send(
        &mut engine,
        SafetyInput::Control {
            now: Nanos(100_000_000),
            control: SessionControl::Safety,
        },
    );
    assert!(out.iter().any(|e| matches!(e, Effect::Safety(SafetyEffect::Safe { device, deadline_ms: 1000 }) if *device == name("psu"))));
    let out = send(
        &mut engine,
        SafetyInput::Safed {
            device: name("psu"),
            outcome: ExchangeOutcome::Done,
            channels: vec![SessionSafeResult {
                endpoint: "out".into(),
                channel: "1".to_owned(),
                commanded: Some(true),
                reason: None,
            }],
            at: point(400),
        },
    );
    assert!(!out.iter().any(|e| matches!(e, Effect::Call { .. })));
    // origin 100 + delay 11100 + T1 1000 - receive 400 = 11800, not 12100.
    assert!(out.iter().any(|e| matches!(e, Effect::Safety(SafetyEffect::Safe { device, deadline_ms: 11800 }) if *device == name("can_device"))), "{out:?}");
    let out = send(
        &mut engine,
        SafetyInput::Safed {
            device: name("can_device"),
            outcome: ExchangeOutcome::Done,
            channels: vec![SessionSafeResult {
                endpoint: "out".into(),
                channel: "2".to_owned(),
                commanded: Some(true),
                reason: None,
            }],
            at: point(11200),
        },
    );
    let call = match out.into_iter().find_map(|e| match e {
        Effect::Call { call, .. } => Some(call.into_parts()),
        _ => None,
    }) {
        Some(call) => call,
        None => panic!("no confirmation after both safes"),
    };
    assert_eq!(call.member, name("output"));
}

/// C1/L2: catches substituting not_sent for a lost written stream exchange or dropping it.
#[test]
fn a_connection_loss_preserves_written_and_not_written_stream_outcomes() {
    for marked in [false, true] {
        for written in [false, true] {
            let (mut engine, opened) = opened();
            input(
                &mut engine,
                Input::Started {
                    now: Nanos(0),
                    opened,
                },
            );
            if marked {
                input(
                    &mut engine,
                    Input::Subscribed {
                        stream: StreamRef(1),
                        outcome: ExchangeOutcome::Done,
                        at: point(0),
                    },
                );
            }
            let out = send(
                &mut engine,
                SafetyInput::ConnectionFailed {
                    now: Nanos(0),
                    connection: name("c1"),
                    failure: ConnectionFailure::Closed,
                    outstanding: if written {
                        Outstanding::Written(UnknownCause::ReplyLost)
                    } else {
                        Outstanding::NotWritten
                    },
                    detail: hbs_schema::Detail {
                        kind: "fixture_closed".to_owned(),
                        text: None,
                    },
                },
            );
            let expected = if written {
                LineOutcome::Unknown
            } else {
                LineOutcome::NotSent
            };
            assert!(
                out.iter().any(|e| match e {
                    Effect::Record(EventBody::Subscribe(s)) =>
                        !marked && s.outcome == expected && s.t.is_some() == written,
                    Effect::Record(EventBody::Mark(m)) =>
                        marked && m.outcome == expected && m.t.is_some() == written,
                    _ => false,
                }),
                "{out:?}"
            );
            assert!(
                !out.iter()
                    .any(|e| matches!(e, Effect::Safety(SafetyEffect::Safe { .. })))
            );
        }
    }
}

/// C3: catches reusing a replaced USB route or retaining a known-safe channel verdict.
#[test]
fn usb_reattachment_names_unknown_channels_and_never_sends_to_the_old_route() {
    let mut engine = ready();
    let out = send(
        &mut engine,
        SafetyInput::Invalidated {
            now: Nanos(0),
            device: name("psu"),
            reason: Invalidation::UsbReattached,
        },
    );
    assert!(out.iter().any(|e| matches!(e, Effect::Record(EventBody::EndState(end)) if end.role == name("main") && end.state == EndState::Unknown && end.reason.as_ref().is_some_and(|r| r.kind == "usb_reattached"))));
    assert!(
        out.iter()
            .any(|e| matches!(e, Effect::Record(EventBody::Fault(_))))
    );
    assert!(
        out.iter()
            .any(|e| matches!(e, Effect::Finished(RunEnd::Interrupted)))
    );
    assert!(!out.iter().any(|e| matches!(
        e,
        Effect::Call { .. }
            | Effect::Safety(SafetyEffect::Safe { .. } | SafetyEffect::RestartSafeOnly { .. })
    )));
}

/// J2: catches clearing an energize intention on a safe command before its best confirmation.
#[test]
fn a_confirmed_end_waits_for_the_journal_settlement_and_failure_keeps_the_intention() {
    for fail in [false, true] {
        let mut engine = ready();
        send(
            &mut engine,
            SafetyInput::Control {
                now: Nanos(0),
                control: SessionControl::Safety,
            },
        );
        let out = send(
            &mut engine,
            SafetyInput::Safed {
                device: name("psu"),
                outcome: ExchangeOutcome::Done,
                channels: vec![SessionSafeResult {
                    endpoint: "out".into(),
                    channel: "1".to_owned(),
                    commanded: Some(true),
                    reason: None,
                }],
                at: point(0),
            },
        );
        assert!(
            !out.iter()
                .any(|e| matches!(e, Effect::Safety(SafetyEffect::Journal { .. })))
        );
        let call = match out.into_iter().find_map(|e| match e {
            Effect::Call { call, .. } => Some(call.into_parts()),
            _ => None,
        }) {
            Some(call) => call,
            None => panic!("no safe confirmation"),
        };
        assert_eq!(call.member, name("output"));
        let out = input(
            &mut engine,
            Input::Reply {
                serial: call.serial,
                reply: CallReply::Done {
                    values: vec![field("output", Value::Word(name("off")))],
                },
                at: point(0),
            },
        );
        assert!(out.iter().any(|e| matches!(e, Effect::Record(EventBody::EndState(end)) if end.state == EndState::Confirmed)));
        assert!(!out.iter().any(|e| matches!(e, Effect::Finished(_))));
        let serial = match out.iter().find_map(|e| match e {
            Effect::Safety(SafetyEffect::Journal {
                serial,
                change: JournalChange::Settle(JournalSettlement::Confirmed),
                ..
            }) => Some(*serial),
            _ => None,
        }) {
            Some(serial) => serial,
            None => panic!("no confirmed settlement: {out:?}"),
        };
        let out = send(
            &mut engine,
            SafetyInput::JournalResult {
                now: Nanos(0),
                serial,
                result: if fail {
                    Err(hbs_schema::Detail {
                        kind: "fixture_failure".to_owned(),
                        text: None,
                    })
                } else {
                    Ok(())
                },
            },
        );
        assert!(
            out.iter()
                .any(|e| matches!(e, Effect::Finished(RunEnd::Interrupted))),
            "{out:?}"
        );
        assert_eq!(
            out.iter()
                .any(|e| matches!(e, Effect::Record(EventBody::JournalFailure(_)))),
            fail
        );
        assert!(
            !out.iter()
                .any(|e| matches!(e, Effect::Safety(SafetyEffect::Journal { .. })))
        );
    }
}

/// K7/N1: a notification can be rejected after the host has delivered a newer input.
#[test]
fn delayed_kick_refusal_preserves_current_time_and_escalates_only_its_connection() {
    use hbs_record::LadderStep;
    let (mut engine, roles) = opened_with(
        true,
        true,
        "uses supply main\nuses can bus\n\ntest Long\n  wait 600s\n  main.off\n    within 1s\n      expect bus.frame id=0x123\n",
    );
    arm_with_readback(&mut engine, Nanos(0));
    let effects = input(
        &mut engine,
        Input::Started {
            now: Nanos(0),
            opened: roles,
        },
    );
    assert!(
        effects
            .iter()
            .any(|e| matches!(e, Effect::WaitUntil { .. }))
    );
    let sent = Nanos(250_000_000);
    let effects = send(&mut engine, SafetyInput::Wake { now: sent });
    assert!(effects.iter().any(
        |e| matches!(e, Effect::Safety(SafetyEffect::Kick { device }) if *device == name("psu"))
    ));
    let current = Nanos(251_000_000);
    send(&mut engine, SafetyInput::Wake { now: current });
    let cause = hbs_schema::Detail {
        kind: "kick_io".to_owned(),
        text: Some("EXAMPLE0001".to_owned()),
    };
    let effects = send(
        &mut engine,
        SafetyInput::KickRejected {
            now: sent,
            device: name("psu"),
            detail: cause.clone(),
        },
    );
    for (connection, detail) in [("c1", Some(&cause)), ("c2", None)] {
        assert!(effects.iter().any(|e| matches!(e, Effect::Record(EventBody::Ladder(l)) if l.connection == connection && l.step == LadderStep::Safe && l.at == current && l.detail.as_ref() == detail)), "{effects:?}");
    }
    let effects = send(
        &mut engine,
        SafetyInput::ConnectionFailed {
            now: current,
            connection: name("c1"),
            failure: ConnectionFailure::Closed,
            outstanding: Outstanding::NotWritten,
            detail: cause,
        },
    );
    assert!(effects.iter().any(|e| matches!(e, Effect::Record(EventBody::Ladder(l)) if l.step == LadderStep::WaitT1 && l.connection == "c1")));
    assert!(
        !effects
            .iter()
            .any(|e| matches!(e, Effect::Record(EventBody::Ladder(l)) if l.connection == "c2"))
    );
    let effects = send(
        &mut engine,
        SafetyInput::Wake {
            now: Nanos(1_251_000_000),
        },
    );
    let ended: Vec<_> = effects
        .iter()
        .filter_map(|e| match e {
            Effect::Safety(SafetyEffect::EndAdapter { connection }) => Some(connection.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(ended, ["c1"]);
}
