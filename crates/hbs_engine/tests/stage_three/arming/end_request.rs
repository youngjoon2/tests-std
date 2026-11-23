//! An explicit safety request arrives while the selected run's final output read is in flight.
use super::*;
use hbs_record::{ConnectionAction, EndState};
use std::collections::VecDeque;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Recovery {
    ReopenRefused,
    PlanRefused,
    Replaced,
}

fn off_reply(serial: CallSerial, now: Nanos) -> Input {
    let mut off = field("output", Value::Word(name("off")));
    off.t = TimeInterval {
        earliest: Some(now),
        latest: now,
    };
    Input::Reply {
        serial,
        at: TimeSpan {
            start: now,
            end: now,
        },
        reply: CallReply::Done { values: vec![off] },
    }
}

#[test]
fn a_request_during_end_readback_rejects_old_confirmation_and_checks_reopen_and_restored_plan() {
    for recovery in [
        Recovery::ReopenRefused,
        Recovery::PlanRefused,
        Recovery::Replaced,
    ] {
        let (engine, plan) = interactive_wait();
        let mut engine = opened_in(engine, description());
        arm_with_readback(&mut engine, Nanos(0));
        engine
            .select_verified_bench_run(plan.clone(), digest('b'))
            .unwrap();
        let mut queue = VecDeque::from(start_test(&mut engine, Nanos(0)));
        let mut now = Nanos(0);
        let mut wake = None;
        let mut previous = None;
        let mut reopened = 0;
        let mut restored = 0;
        let mut checks = 0;
        let mut disarmed = 0;
        let mut ends = Vec::new();
        let mut connection_events = Vec::new();
        let failure = || ExchangeOutcome::AdapterRejected {
            detail: hbs_schema::Detail {
                kind: "example_refusal".into(),
                text: None,
            },
        };
        for _ in 0..150 {
            let Some(effect) = queue.pop_front() else {
                if engine.is_finished() {
                    break;
                }
                now = wake.take().expect("safety transition requires a wake");
                queue.extend(send(&mut engine, SafetyInput::Wake { now }));
                continue;
            };
            let at = TimeSpan {
                start: now,
                end: now,
            };
            let input = match effect {
                Effect::WaitUntil { at } => {
                    now = at;
                    Input::TimeReached { now }
                }
                Effect::Safety(SafetyEffect::Safe { device, .. }) => {
                    Input::Safety(Box::new(SafetyInput::Safed {
                        device,
                        outcome: ExchangeOutcome::Done,
                        channels: vec![SessionSafeResult {
                            endpoint: "out".into(),
                            channel: "1".into(),
                            commanded: Some(true),
                            reason: None,
                        }],
                        at,
                    }))
                }
                Effect::Call { call, .. } => {
                    assert_eq!(call.cause(), CallCause::SafeConfirm);
                    assert_eq!(call.parts().member, name("output"));
                    checks += 1;
                    if let Some(old) = previous {
                        assert_eq!(recovery, Recovery::Replaced);
                        assert_ne!(old, call.serial());
                        assert!(engine.handle(off_reply(old, now)).is_err());
                        off_reply(call.serial(), now)
                    } else {
                        previous = Some(call.serial());
                        let safety = send(
                            &mut engine,
                            SafetyInput::Control {
                                now,
                                control: SessionControl::Safety,
                            },
                        );
                        assert!(!safety.iter().any(|e| matches!(
                            e,
                            Effect::Safety(SafetyEffect::Safe { .. }) | Effect::Call { .. }
                        )));
                        queue.extend(safety);
                        Input::Safety(Box::new(SafetyInput::ConnectionFailed {
                            now,
                            connection: name("c1"),
                            failure: ConnectionFailure::Closed,
                            outstanding: Outstanding::Written(UnknownCause::ReplyLost),
                            detail: hbs_schema::Detail {
                                kind: "example_exit".into(),
                                text: None,
                            },
                        }))
                    }
                }
                Effect::Safety(SafetyEffect::EndAdapter { connection }) => {
                    Input::Safety(Box::new(SafetyInput::AdapterEnded {
                        now,
                        connection,
                        outcome: ExchangeOutcome::Done,
                    }))
                }
                Effect::Safety(SafetyEffect::RestartSafeOnly { connection }) => {
                    reopened += 1;
                    assert!(
                        engine
                            .handle(off_reply(
                                previous.expect("recovery follows end readback"),
                                now
                            ))
                            .is_err()
                    );
                    let (outcome, devices) = if recovery == Recovery::ReopenRefused {
                        (failure(), vec![])
                    } else {
                        (ExchangeOutcome::Done, description().devices)
                    };
                    Input::Safety(Box::new(SafetyInput::Restarted {
                        now,
                        connection,
                        outcome,
                        devices,
                    }))
                }
                Effect::Safety(SafetyEffect::StorePlan {
                    device,
                    revision,
                    entries,
                }) => {
                    restored += 1;
                    assert_eq!(revision, 1);
                    assert_eq!(entries.len(), 1);
                    assert_eq!(entries[0].target, name("off"));
                    Input::Safety(Box::new(SafetyInput::PlanStored {
                        now,
                        device,
                        revision,
                        outcome: if recovery == Recovery::PlanRefused {
                            failure()
                        } else {
                            ExchangeOutcome::Done
                        },
                    }))
                }
                Effect::Safety(SafetyEffect::WakeAt { at }) => {
                    if at > now {
                        wake = Some(at)
                    }
                    continue;
                }
                Effect::Safety(SafetyEffect::Journal { serial, .. }) => {
                    Input::Safety(Box::new(SafetyInput::JournalResult {
                        now,
                        serial,
                        result: Ok(()),
                    }))
                }
                Effect::Record(EventBody::Connection(c)) => {
                    connection_events.push(c.action);
                    continue;
                }
                Effect::Record(EventBody::EndState(e)) => {
                    ends.push((e.role, e.channel, e.state));
                    continue;
                }
                Effect::Record(EventBody::Arm(a)) if a.state == ArmState::Disarmed => {
                    assert_eq!(
                        a.reason.as_ref().map(|r| r.kind.as_str()),
                        Some("safety_requested")
                    );
                    disarmed += 1;
                    continue;
                }
                Effect::Record(_)
                | Effect::Safety(SafetyEffect::Kick { .. })
                | Effect::Finished(_) => continue,
                other => panic!("unexpected {recovery:?} effect: {other:?}"),
            };
            queue.extend(engine.handle(input).unwrap());
        }
        assert!(engine.is_finished(), "{recovery:?}");
        assert_eq!(
            (disarmed, reopened, restored, checks),
            (
                1,
                1,
                usize::from(recovery != Recovery::ReopenRefused),
                1 + usize::from(recovery == Recovery::Replaced)
            )
        );
        assert!(connection_events.contains(&ConnectionAction::Lost));
        assert_eq!(
            ends,
            [(
                name("main"),
                "1".into(),
                if recovery == Recovery::Replaced {
                    EndState::Confirmed
                } else {
                    EndState::Unknown
                }
            )],
            "{recovery:?}"
        );
        engine.return_to_bench().unwrap();
        assert!(engine.bench_idle_deadline().is_none());
        assert!(engine.select_bench_run(plan).is_err());
    }
}
