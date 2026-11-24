use super::*;
use hbs_record::ControlLoss;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Fault {
    Reject,
    Deadline,
    Exit,
    ControlEof,
    Record,
}
const PATH: [&str; 10] = [
    "health",
    "protection_state",
    "set_ovp",
    "protection_state",
    "protection_state",
    "set_ocp",
    "protection_state",
    "watchdog_state",
    "arm",
    "watchdog_state",
];
fn why() -> hbs_schema::Detail {
    hbs_schema::Detail {
        kind: "injected".into(),
        text: Some("arming fault".into()),
    }
}
fn sample(i: usize) -> Vec<Observed> {
    match i {
        1 => protection(30, 5),
        3 | 4 => protection(16, 5),
        6 => protection(16, 3),
        7 => watchdog(0),
        9 => watchdog(2),
        _ => vec![],
    }
}
fn respond(
    engine: &mut Engine,
    serial: Option<CallSerial>,
    i: usize,
    fault: Option<Fault>,
) -> Vec<Effect> {
    let now = Nanos(0);
    let at = TimeSpan {
        start: now,
        end: now,
    };
    let signal = match fault {
        Some(Fault::Exit) => Some(SafetyInput::ConnectionFailed {
            now,
            connection: name("c1"),
            failure: ConnectionFailure::Closed,
            outstanding: Outstanding::Written(UnknownCause::ReplyLost),
            detail: why(),
        }),
        Some(Fault::ControlEof) => Some(SafetyInput::ControlLost {
            now,
            reason: ControlLoss::Eof,
        }),
        Some(Fault::Record) => Some(SafetyInput::RecordFailed { now, detail: why() }),
        _ => None,
    };
    if let Some(signal) = signal {
        return send(engine, signal);
    }
    if let Some(serial) = serial {
        let reply = match fault {
            Some(Fault::Reject) => CallReply::DeviceRejected { detail: why() },
            Some(Fault::Deadline) => CallReply::Unknown {
                cause: UnknownCause::Deadline,
                detail: why(),
            },
            None => CallReply::Done {
                values: match i {
                    1 => protection(12, 2),
                    3 | 4 => protection(16, 2),
                    _ => sample(i),
                },
            },
            _ => unreachable!(),
        };
        engine
            .handle(Input::Reply { serial, reply, at })
            .unwrap_or_else(|e| panic!("arming reply at {i}: {e:?}"))
    } else {
        let outcome = match fault {
            None => ExchangeOutcome::Done,
            Some(Fault::Reject) => ExchangeOutcome::AdapterRejected { detail: why() },
            Some(Fault::Deadline) => ExchangeOutcome::Unknown {
                cause: UnknownCause::Deadline,
                detail: why(),
            },
            _ => unreachable!(),
        };
        send(
            engine,
            SafetyInput::HealthResult {
                device: name("psu"),
                outcome,
                healthy: fault.is_none().then_some(true),
                detail: fault.map(|_| why()),
                at,
            },
        )
    }
}

// Count device operations by their arguments and order; serials only deliver replies.
fn restoration(engine: &mut Engine, effects: Vec<Effect>, target: usize) -> Vec<Effect> {
    let mut effects = effects;
    for (minimum, write, field, setting, reading, values) in [
        (
            8,
            "arm",
            "period",
            seconds(2, 0),
            "watchdog_state",
            watchdog(2),
        ),
        (
            5,
            "set_ocp",
            "current",
            amps(2, 0),
            "protection_state",
            protection(16, 2),
        ),
        (
            2,
            "set_ovp",
            "voltage",
            volts(12, 0),
            "protection_state",
            protection(12, 2),
        ),
    ] {
        if target < minimum {
            continue;
        }
        for (member, args, values) in [
            (
                write,
                vec![(name(field), Value::Quantity(setting))],
                Vec::new(),
            ),
            (reading, Vec::new(), values),
        ] {
            let calls: Vec<_> = effects
                .iter()
                .filter_map(|e| match e {
                    Effect::Call { call, .. } => Some(call),
                    _ => None,
                })
                .collect();
            let [call] = calls.as_slice() else {
                panic!("{member}: {effects:?}")
            };
            assert_eq!(call.cause(), CallCause::Arming);
            assert_eq!(
                (call.parts().member.as_str(), &call.parts().args),
                (member, &args)
            );
            effects = engine
                .handle(Input::Reply {
                    serial: call.serial(),
                    reply: CallReply::Done { values },
                    at: TimeSpan {
                        start: Nanos(0),
                        end: Nanos(0),
                    },
                })
                .unwrap_or_else(|e| panic!("restoring {member}: {e:?}"));
        }
    }
    assert!(!effects.iter().any(|e| matches!(
        e,
        Effect::Call { .. }
            | Effect::Safety(SafetyEffect::Health { .. } | SafetyEffect::Kick { .. })
    )));
    effects
}

#[test]
fn every_arming_health_protection_and_watchdog_position_refuses_authority_after_faults() {
    for (target, written) in PATH.iter().enumerate() {
        for fault in [
            Fault::Reject,
            Fault::Deadline,
            Fault::Exit,
            Fault::ControlEof,
            Fault::Record,
        ] {
            let (engine, plan) = interactive_wait();
            let mut description = description();
            description.devices[0].health_declared = true;
            let mut engine = opened_in(engine, description);
            let mut effects = arm(&mut engine, request());
            for (i, expected) in PATH.iter().enumerate().take(target + 1) {
                let launched: Vec<_> = effects
                    .iter()
                    .filter_map(|e| match e {
                        Effect::Safety(SafetyEffect::Health { device }) => {
                            assert_eq!(device, &name("psu"));
                            Some(("health", None))
                        }
                        Effect::Call { call, .. } => {
                            assert_eq!(call.cause(), CallCause::Arming);
                            Some((call.parts().member.as_str(), Some(call.serial())))
                        }
                        _ => None,
                    })
                    .collect();
                assert_eq!(launched.len(), 1, "{i} {expected}");
                assert_eq!(launched[0].0, *expected);
                effects = respond(
                    &mut engine,
                    launched[0].1,
                    i,
                    (i == target).then_some(fault),
                );
            }
            assert!(!armed(&effects), "{written} {fault:?}");
            assert!(engine.select_bench_run(plan).is_err());
            assert!(engine.bench_idle_deadline().is_none());
            assert!(start_test_rejected(&mut engine));
            assert!(
                !effects
                    .iter()
                    .any(|e| matches!(e, Effect::Safety(SafetyEffect::Kick { .. })))
            );
            if fault == Fault::ControlEof {
                assert!(effects.iter().any(|e| matches!(e,Effect::Record(EventBody::ControlLost(l)) if l.reason==ControlLoss::Eof)));
            }
            if fault == Fault::Exit {
                assert!(effects.iter().any(|e|matches!(e,Effect::Record(EventBody::Connection(c)) if c.action == hbs_record::ConnectionAction::Lost)));
            }
            if matches!(fault, Fault::Reject | Fault::Deadline) {
                let final_effects = restoration(&mut engine, effects, target);
                assert_eq!(
                    refusal(&final_effects),
                    Some(if target == 0 {
                        "health_unconfirmed"
                    } else {
                        "protection_unconfirmed"
                    }),
                    "{written} {fault:?}: {final_effects:?}"
                );
            } else if fault == Fault::Record {
                assert!(!effects.iter().any(|e| matches!(e, Effect::Record(_))));
            } else {
                assert!(effects.iter().any(|e|matches!(e,Effect::Record(EventBody::Arm(a)) if a.state==ArmState::Refused)), "{written} {fault:?}: {effects:?}");
            }
        }
    }
}
fn start_test_rejected(engine: &mut Engine) -> bool {
    engine
        .handle(Input::Started {
            now: Nanos(0),
            opened: description().devices.remove(0).roles,
        })
        .is_err()
}

#[test]
fn out_of_range_ovp_ocp_or_watchdog_readback_restores_before_refusing_the_next_run() {
    for (target, bad) in [
        (3, protection(17, 5)),
        (6, protection(16, 4)),
        (9, watchdog(60)),
    ] {
        let (engine, plan) = interactive_wait();
        let mut desc = description();
        desc.devices[0].health_declared = true;
        let mut engine = opened_in(engine, desc);
        let mut effects = arm(&mut engine, request());
        for (i, member) in PATH.iter().enumerate().take(target + 1) {
            if i == 0 {
                assert!(
                    effects
                        .iter()
                        .any(|e| matches!(e, Effect::Safety(SafetyEffect::Health { .. })))
                );
                effects = respond(&mut engine, None, 0, None);
            } else {
                effects = answer(
                    &mut engine,
                    effects,
                    member,
                    if i == target { bad.clone() } else { sample(i) },
                );
            }
        }
        // Restore in reverse order, using a permitted value when the previous limit
        // lay outside the guard. The watchdog's previous zero period is not usable.
        let writes = match target {
            3 => vec![("set_ovp", "protection_state")],
            6 => vec![
                ("set_ocp", "protection_state"),
                ("set_ovp", "protection_state"),
            ],
            _ => vec![
                ("arm", "watchdog_state"),
                ("set_ocp", "protection_state"),
                ("set_ovp", "protection_state"),
            ],
        };
        for (write, reading) in writes {
            assert!(!armed(&effects));
            effects = answer(&mut engine, effects, write, vec![]);
            effects = answer(
                &mut engine,
                effects,
                reading,
                if reading == "watchdog_state" {
                    watchdog(2)
                } else {
                    protection(16, 3)
                },
            );
        }
        assert_eq!(
            refusal(&effects),
            Some("protection_unconfirmed"),
            "{effects:?}"
        );
        assert!(engine.bench_idle_deadline().is_none() && engine.select_bench_run(plan).is_err());
    }
}
