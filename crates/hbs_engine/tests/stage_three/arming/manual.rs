use super::*;
use hbs_record::{ManualMember, ManualOutcome, RefusalError};
fn set(voltage: i128, now: Nanos) -> hbs_engine::manual::Request {
    hbs_engine::manual::Request {
        session: 4,
        revision: 2,
        halted_token: None,
        role: name("main"),
        member: ManualMember::Verb(name("set")),
        args: vec![
            (name("voltage"), Value::Quantity(volts(voltage, 0))),
            (name("limit"), Value::Quantity(amps(2, 0))),
        ],
        now,
    }
}
#[test]
fn manual_guards_refuse_stale_positions_disarmed_writes_and_above_max_without_a_device_call() {
    let (engine, _) = interactive_wait();
    let mut engine = opened_in(engine, description());
    let stale = hbs_engine::manual::Request {
        halted_token: Some(9),
        ..set(12, Nanos(0))
    };
    assert!(engine.handle(Input::Manual(Box::new(stale))).is_err());
    assert!(!engine.manual_pending());
    let refused = engine
        .handle(Input::Manual(Box::new(set(12, Nanos(0)))))
        .unwrap();
    assert!(
        matches!(&refused[..],[Effect::Record(EventBody::Manual(e))] if matches!(e.outcome,ManualOutcome::Refused(RefusalError::EffectRefused{..})))
    );
    arm_with_readback(&mut engine, Nanos(50));
    let out = engine
        .handle(Input::Manual(Box::new(set(47, Nanos(51)))))
        .unwrap();
    assert!(
        matches!(&out[..],[Effect::Record(EventBody::Manual(e))] if matches!(e.outcome,ManualOutcome::Refused(RefusalError::LimitRefused(_))))
    );
    assert!(!engine.manual_pending());
    let deadline = Nanos(300_000_000_050);
    let expired = engine
        .handle(Input::Manual(Box::new(set(12, deadline))))
        .unwrap();
    assert_idle_expiry(&expired, deadline);
}

fn only_call(effects: &[Effect], member: &str) -> CallSerial {
    let mut calls = effects.iter().filter_map(|e| {
        if let Effect::Call { call, .. } = e {
            Some(call.parts())
        } else {
            None
        }
    });
    let call = calls
        .next()
        .unwrap_or_else(|| panic!("no {member} in {effects:?}"));
    assert!(calls.next().is_none());
    assert_eq!((call.member.as_str(), call.step.as_ref()), (member, None));
    call.serial
}
#[test]
fn manual_power_waits_for_live_readback_and_journal_and_never_replays_a_lost_write() {
    let (engine, _) = interactive_wait();
    let mut engine = opened_in(engine, description());
    arm_with_readback(&mut engine, Nanos(0));
    let req = hbs_engine::manual::Request {
        member: ManualMember::Verb(name("on")),
        args: vec![],
        ..set(12, Nanos(0))
    };
    let initial = engine.handle(Input::Manual(Box::new(req.clone()))).unwrap();
    let serial = only_call(&initial, "setpoint");
    assert!(engine.handle(Input::Manual(Box::new(req.clone()))).is_err());
    let out = engine
        .handle(Input::Reply {
            serial,
            reply: CallReply::Done {
                values: vec![
                    field("voltage", Value::Quantity(volts(12, 0))),
                    field("limit", Value::Quantity(amps(2, 0))),
                ],
            },
            at: TimeSpan {
                start: Nanos(0),
                end: Nanos(0),
            },
        })
        .unwrap();
    assert!(out.iter().any(|e|matches!(e,Effect::Record(EventBody::Read(r)) if r.cause==hbs_record::ReadCause::Manual && r.step.is_none() && r.values.len()==2)));
    assert!(!out.iter().any(|e| matches!(e, Effect::Call { .. })));
    let ix = out
        .iter()
        .position(|e| matches!(e,Effect::Record(EventBody::Manual(m)) if m.is_intervention()))
        .unwrap();
    let (place, serial) = out
        .iter()
        .enumerate()
        .find_map(|(i, e)| match e {
            Effect::Safety(SafetyEffect::Journal {
                serial,
                channel,
                change: JournalChange::Intend(JournalIntent::Energize(plan)),
            }) if channel.role == name("main") && !plan.entries.is_empty() => Some((i, *serial)),
            _ => None,
        })
        .unwrap();
    assert!(ix < place);
    let written = send(
        &mut engine,
        SafetyInput::JournalResult {
            serial,
            now: Nanos(1),
            result: Ok(()),
        },
    );
    let serial = only_call(&written, "on");
    let lost = engine
        .handle(Input::Reply {
            serial,
            reply: CallReply::Unknown {
                cause: UnknownCause::ReplyLost,
                detail: hbs_schema::Detail {
                    kind: "reply_lost".into(),
                    text: None,
                },
            },
            at: TimeSpan {
                start: Nanos(1),
                end: Nanos(2),
            },
        })
        .unwrap();
    assert_eq!(lost.iter().filter(|e|matches!(e,Effect::Record(EventBody::Manual(m)) if matches!(m.outcome,ManualOutcome::Issued{outcome:hbs_record::LineOutcome::Unknown,..}) && m.at==Nanos(2))).count(),1);
    assert!(
        !lost
            .iter()
            .any(|e| matches!(e,Effect::Call{call,..} if call.parts().member==name("on")))
    );
    assert!(lost.iter().any(
        |e| matches!(e,Effect::Safety(SafetyEffect::Safe{device,..}) if device==&name("psu"))
    ));
    assert!(
        lost.iter()
            .any(|e| matches!(e,Effect::Record(EventBody::Arm(a)) if a.state==ArmState::Disarmed))
    );
    assert!(!engine.manual_pending());
}

#[test]
fn manual_at_a_breakpoint_reads_live_without_executing_or_advancing_the_authored_line() {
    use hbs_schema::{ScopeSeg, StepRef};
    let (engine, plan) = interactive_wait();
    let mut engine = opened_in(engine, description());
    arm_with_readback(&mut engine, Nanos(0));
    engine.select_bench_run(plan).unwrap();
    let step = StepRef {
        input: crate::stage_two::file(0),
        line: 4,
        path: vec![ScopeSeg::File, ScopeSeg::Test(1)],
    };
    engine.configure_debug(vec![step.clone()], false).unwrap();
    start_test(&mut engine, Nanos(2));
    let held = engine.debug_position().unwrap();
    let req = hbs_engine::manual::Request {
        halted_token: Some(held.token),
        member: ManualMember::Read(name("voltage")),
        args: vec![],
        ..set(12, Nanos(3))
    };
    assert!(
        engine
            .handle(Input::Manual(Box::new(hbs_engine::manual::Request {
                halted_token: Some(held.token + 1),
                ..req.clone()
            })))
            .is_err()
    );
    let sent = engine.handle(Input::Manual(Box::new(req))).unwrap();
    let serial = only_call(&sent, "voltage");
    assert!(
        engine
            .handle(Input::Debug {
                token: held.token,
                now: Nanos(4),
                action: Box::new(DebugAction::Continue)
            })
            .is_err()
    );
    let received = engine
        .handle(Input::Reply {
            serial,
            reply: CallReply::Done { values: vec![] },
            at: TimeSpan {
                start: Nanos(3),
                end: Nanos(5),
            },
        })
        .unwrap();
    assert!(received.iter().any(|e|matches!(e,Effect::Record(EventBody::Manual(m)) if m.halted_token==Some(held.token) && !m.is_intervention())));
    assert!(!received.iter().any(|e| matches!(
        e,
        Effect::WaitUntil { .. } | Effect::Record(EventBody::Wait(_))
    )));
    assert_eq!(engine.debug_position().as_ref(), Some(&held));
    let next = engine
        .handle(Input::Debug {
            token: held.token,
            now: Nanos(6),
            action: Box::new(DebugAction::Continue),
        })
        .unwrap();
    assert!(next.iter().any(|e| matches!(e, Effect::WaitUntil { .. })));
}

#[test]
fn manual_loss_before_and_after_a_write_records_one_result_at_the_reported_time() {
    for (outstanding, expected) in [
        (Outstanding::NotWritten, hbs_record::LineOutcome::NotSent),
        (
            Outstanding::Written(UnknownCause::ReplyLost),
            hbs_record::LineOutcome::Unknown,
        ),
    ] {
        let (engine, _) = interactive_wait();
        let mut engine = opened_in(engine, description());
        arm_with_readback(&mut engine, Nanos(0));
        let begun = engine
            .handle(Input::Manual(Box::new(set(12, Nanos(1)))))
            .unwrap();
        only_call(&begun, "set");
        let lost = send(
            &mut engine,
            SafetyInput::ConnectionFailed {
                now: Nanos(19),
                connection: name("c1"),
                failure: ConnectionFailure::Closed,
                outstanding,
                detail: hbs_schema::Detail {
                    kind: "closed".into(),
                    text: None,
                },
            },
        );
        let ended: Vec<_> = lost
            .iter()
            .filter_map(|e| match e {
                Effect::Record(EventBody::Manual(m)) => Some(m),
                _ => None,
            })
            .collect();
        assert_eq!(ended.len(), 1);
        assert!(
            matches!(&ended[0].outcome,ManualOutcome::Issued{outcome,..} if *outcome==expected)
        );
        assert_eq!(
            (ended[0].at, ended[0].clock),
            (Nanos(19), ClockName::Engine)
        );
        assert!(
            !engine.manual_pending()
                && !lost
                    .iter()
                    .any(|e| matches!(e,Effect::Call{call,..} if call.parts().member==name("set")))
        );
        assert!(lost.iter().any(|e|matches!(e,Effect::Record(EventBody::Connection(c)) if c.connection=="c1" && c.action==hbs_record::ConnectionAction::Lost)));
    }
}
#[test]
fn manual_eof_cancels_the_actual_inflight_call_then_uses_the_saved_safe_plan() {
    let (engine, _) = interactive_wait();
    let mut engine = opened_in(engine, description());
    arm_with_readback(&mut engine, Nanos(0));
    let request = engine
        .handle(Input::Manual(Box::new(set(12, Nanos(1)))))
        .unwrap();
    let serial = only_call(&request, "set");
    let eof = send(
        &mut engine,
        SafetyInput::ControlLost {
            now: Nanos(8),
            reason: hbs_record::ControlLoss::Eof,
        },
    );
    assert!(eof.iter().any(|e|matches!(e,Effect::Record(EventBody::ControlLost(l)) if l.reason==hbs_record::ControlLoss::Eof && l.step.is_none() && l.at==Nanos(8))));
    assert!(eof.iter().any(|e|matches!(e,Effect::Safety(SafetyEffect::Cancel{serial:s,connection}) if *s==serial && connection==&name("c1"))));
    let ended = engine
        .handle(Input::Reply {
            serial,
            reply: CallReply::Unknown {
                cause: UnknownCause::ReplyLost,
                detail: hbs_schema::Detail {
                    kind: "reply_lost".into(),
                    text: None,
                },
            },
            at: TimeSpan {
                start: Nanos(1),
                end: Nanos(9),
            },
        })
        .unwrap();
    assert_eq!(ended.iter().filter(|e|matches!(e,Effect::Record(EventBody::Manual(m)) if matches!(m.outcome,ManualOutcome::Issued{outcome:hbs_record::LineOutcome::Unknown,..}) && m.at==Nanos(9))).count(),1);
    assert!(ended.iter().any(
        |e| matches!(e,Effect::Safety(SafetyEffect::Safe{device,..}) if device==&name("psu"))
    ));
    assert!(!engine.manual_pending());
}

#[test]
fn manual_device_and_adapter_refusals_preserve_the_distinct_result_and_release_the_request() {
    use hbs_record::LineOutcome;
    let detail = hbs_schema::Detail {
        kind: "injected".into(),
        text: Some("EXAMPLE_REFUSAL".into()),
    };
    for (reply, expected) in [
        (
            CallReply::DeviceRejected {
                detail: detail.clone(),
            },
            LineOutcome::DeviceRejected,
        ),
        (
            CallReply::AdapterRejected {
                detail: detail.clone(),
            },
            LineOutcome::AdapterRejected,
        ),
        (
            CallReply::Failed {
                detail: detail.clone(),
            },
            LineOutcome::Failed,
        ),
    ] {
        let (engine, _) = interactive_wait();
        let mut engine = opened_in(engine, description());
        arm_with_readback(&mut engine, Nanos(0));
        let sent = engine
            .handle(Input::Manual(Box::new(set(12, Nanos(1)))))
            .unwrap();
        let serial = only_call(&sent, "set");
        let effects = engine
            .handle(Input::Reply {
                serial,
                reply,
                at: TimeSpan {
                    start: Nanos(1),
                    end: Nanos(2),
                },
            })
            .unwrap();
        let rows: Vec<_> = effects
            .iter()
            .filter_map(|e| {
                if let Effect::Record(EventBody::Manual(m)) = e {
                    Some(m)
                } else {
                    None
                }
            })
            .collect();
        let [row] = rows.as_slice() else {
            panic!("{effects:?}")
        };
        assert!(
            matches!(&row.outcome,ManualOutcome::Issued{outcome,detail:Some(d)} if *outcome == expected && d == &detail)
        );
        assert!(!engine.manual_pending());
        assert!(!effects.iter().any(|e| matches!(e, Effect::Call { .. })));
        assert_eq!(
            effects
                .iter()
                .any(|e| matches!(e, Effect::Safety(SafetyEffect::Safe { .. }))),
            expected == LineOutcome::Failed
        );
    }
}

#[test]
fn manual_energize_journal_failure_never_dispatches_the_intended_call() {
    let (engine, _) = interactive_wait();
    let mut engine = opened_in(engine, description());
    arm_with_readback(&mut engine, Nanos(0));
    let req = hbs_engine::manual::Request {
        member: ManualMember::Verb(name("on")),
        args: vec![],
        ..set(12, Nanos(1))
    };
    let effects = engine.handle(Input::Manual(Box::new(req))).unwrap();
    let serial = only_call(&effects, "setpoint");
    let pending = engine
        .handle(Input::Reply {
            serial,
            reply: CallReply::Done {
                values: vec![
                    field("voltage", Value::Quantity(volts(12, 0))),
                    field("limit", Value::Quantity(amps(2, 0))),
                ],
            },
            at: TimeSpan {
                start: Nanos(1),
                end: Nanos(2),
            },
        })
        .unwrap();
    assert!(!pending.iter().any(|e| matches!(e, Effect::Call { .. })));
    let serial = pending
        .iter()
        .find_map(|e| match e {
            Effect::Safety(SafetyEffect::Journal {
                change: JournalChange::Intend(_),
                serial,
                ..
            }) => Some(*serial),
            _ => None,
        })
        .unwrap();
    let detail = hbs_schema::Detail {
        kind: "io".into(),
        text: Some("EXAMPLE_WRITE".into()),
    };
    let safety = send(
        &mut engine,
        SafetyInput::JournalResult {
            serial,
            now: Nanos(3),
            result: Err(detail.clone()),
        },
    );
    assert!(!safety.iter().any(|e| matches!(e, Effect::Call { .. })));
    assert!(
        safety.iter().any(
            |e| matches!(e,Effect::Record(EventBody::JournalFailure(f)) if f.detail == detail)
        )
    );
    assert!(safety.iter().any(|e| matches!(e,Effect::Record(EventBody::Manual(m)) if matches!(m.outcome,ManualOutcome::Issued{outcome:hbs_record::LineOutcome::NotSent,..}))));
    assert!(safety.iter().any(
        |e| matches!(e,Effect::Safety(SafetyEffect::Safe{device,..}) if device==&name("psu"))
    ));
    assert!(!engine.manual_pending());
}

#[test]
fn manual_mutations_in_a_running_body_or_during_end_safety_cannot_reach_a_device() {
    let (engine, plan) = interactive_wait();
    let mut engine = opened_in(engine, description());
    arm_with_readback(&mut engine, Nanos(0));
    engine.select_bench_run(plan).unwrap();
    let running = start_test(&mut engine, Nanos(1));
    assert!(
        running
            .iter()
            .any(|e| matches!(e, Effect::WaitUntil { .. }))
    );
    assert!(
        engine
            .handle(Input::Manual(Box::new(set(12, Nanos(2)))))
            .is_err()
    );
    assert!(!engine.manual_pending());
    let safing = send(
        &mut engine,
        SafetyInput::Control {
            control: SessionControl::Safety,
            now: Nanos(3),
        },
    );
    assert!(
        safing
            .iter()
            .any(|e| matches!(e, Effect::Safety(SafetyEffect::Safe { .. })))
    );
    assert!(
        engine
            .handle(Input::Manual(Box::new(set(12, Nanos(4)))))
            .is_err()
    );
    assert!(!engine.manual_pending());
}

/// Each pass starts from a fresh interactive station. The manual read is the only
/// authorized data exchange. A duplicate may neither settle a new call nor move a breakpoint.
#[test]
fn manual_reads_at_disarmed_armed_and_held_positions_preserve_each_delivery_outcome() {
    use hbs_record::LineOutcome;
    for position in ["disarmed", "armed", "held"] {
        for fault in [
            "rejected", "deadline", "late", "exit", "eof", "record", "limit",
        ] {
            let (engine, plan) = interactive_wait();
            let mut engine = opened_in(engine, description());
            if position != "disarmed" {
                arm_with_readback(&mut engine, Nanos(0));
            }
            let held = if position == "held" {
                engine.select_bench_run(plan).unwrap();
                let step = hbs_schema::StepRef {
                    input: crate::stage_two::file(0),
                    line: 4,
                    path: vec![hbs_schema::ScopeSeg::File, hbs_schema::ScopeSeg::Test(1)],
                };
                engine.configure_debug(vec![step], false).unwrap();
                start_test(&mut engine, Nanos(1));
                Some(engine.debug_position().unwrap())
            } else {
                None
            };
            let token = held.as_ref().map(|d| d.token);
            if fault == "limit" {
                let out = engine
                    .handle(Input::Manual(Box::new(hbs_engine::manual::Request {
                        halted_token: token,
                        ..set(50, Nanos(2))
                    })))
                    .unwrap();
                assert!(!out.iter().any(|e| matches!(e, Effect::Call { .. })));
                assert!(out.iter().any(|e| matches!(e,Effect::Record(EventBody::Manual(m)) if m.halted_token==token && matches!(m.outcome,ManualOutcome::Refused(RefusalError::EffectRefused{..}|RefusalError::LimitRefused(_))))));
                continue;
            }
            let request = hbs_engine::manual::Request {
                halted_token: token,
                member: ManualMember::Read(name("voltage")),
                args: vec![],
                ..set(12, Nanos(2))
            };
            let begun = engine.handle(Input::Manual(Box::new(request))).unwrap();
            let serial = only_call(&begun, "voltage");
            let at = TimeSpan {
                start: Nanos(2),
                end: Nanos(3),
            };
            let reason = hbs_schema::Detail {
                kind: "fixture".into(),
                text: Some("EXAMPLE_RESPONSE".into()),
            };
            let answer = |reply| Input::Reply { serial, reply, at };
            let mut effects = match fault {
                "rejected" => engine
                    .handle(answer(CallReply::DeviceRejected { detail: reason }))
                    .unwrap(),
                "deadline" | "late" => engine
                    .handle(answer(CallReply::Unknown {
                        cause: UnknownCause::Deadline,
                        detail: reason,
                    }))
                    .unwrap(),
                "exit" => send(
                    &mut engine,
                    SafetyInput::ConnectionFailed {
                        now: at.end,
                        connection: name("c1"),
                        failure: ConnectionFailure::Closed,
                        outstanding: Outstanding::Written(UnknownCause::ReplyLost),
                        detail: reason,
                    },
                ),
                "eof" | "record" => {
                    let signal = if fault == "eof" {
                        SafetyInput::ControlLost {
                            now: at.end,
                            reason: hbs_record::ControlLoss::Eof,
                        }
                    } else {
                        SafetyInput::RecordFailed {
                            now: at.end,
                            detail: reason.clone(),
                        }
                    };
                    let mut stopped = send(&mut engine, signal);
                    assert!(stopped.iter().any(|e|matches!(e,Effect::Safety(SafetyEffect::Cancel{serial:s,..}) if *s==serial)),"{position} {fault}: {stopped:?}");
                    stopped.extend(
                        engine
                            .handle(answer(CallReply::Unknown {
                                cause: UnknownCause::ReplyLost,
                                detail: reason,
                            }))
                            .unwrap(),
                    );
                    stopped
                }
                _ => unreachable!(),
            };
            if fault == "late" {
                let late = engine.handle(answer(CallReply::Done {
                    values: vec![field("voltage", Value::Quantity(volts(12, 0)))],
                }));
                if let Ok(result) = late {
                    effects.extend(result);
                }
                assert!(!effects.iter().any(
                    |e| matches!(e,Effect::Record(EventBody::Read(r)) if !r.values.is_empty())
                ));
            }
            assert!(!engine.manual_pending());
            assert!(!effects.iter().any(
                |e| matches!(e,Effect::Call{call,..} if call.parts().member==name("voltage"))
            ));
            let finished: Vec<_> = effects
                .iter()
                .filter_map(|e| match e {
                    Effect::Record(EventBody::Manual(m)) => Some(m),
                    _ => None,
                })
                .collect();
            if fault == "record" {
                assert!(
                    finished.is_empty()
                        && effects
                            .iter()
                            .any(|e| matches!(e, Effect::Safety(SafetyEffect::Safe { .. }))),
                    "{position}: {effects:?}"
                );
            } else {
                let expected = if fault == "rejected" {
                    LineOutcome::DeviceRejected
                } else {
                    LineOutcome::Unknown
                };
                assert!(
                    matches!(finished.as_slice(),[m] if m.halted_token==token && matches!(m.outcome,ManualOutcome::Issued{outcome,..} if outcome==expected)),
                    "{position} {fault}: {effects:?}"
                );
            }
        }
    }
}
