//! Control facts are injected between exchanges; no process, clock or physical port.

use super::arming::send;
use hbs_bench::fixtures::dut_ecu_a;
use hbs_catalog::fixtures::std_registry_declared;
use hbs_engine::*;
use hbs_record::{EventBody, PauseAction};
use hbs_schema::fixtures::{amps, name, volts};
use hbs_schema::{
    ClockName, InconclusiveReason, Name, Nanos, Origin, TimeInterval, TimeSpan, Value, Verdict,
};

fn input(engine: &mut Engine, input: Input) -> Vec<Effect> {
    match engine.handle(input) {
        Ok(out) => out,
        Err(error) => panic!("input: {error:?}"),
    }
}

fn started(text: &str) -> (Engine, Vec<Effect>) {
    let registry = std_registry_declared();
    let dut = dut_ecu_a();
    let plan = crate::stage_two::runnable(&[text], &registry, &dut);
    let mut engine = match crate::stage_two::new(plan, registry, dut) {
        Ok(engine) => engine,
        Err(error) => panic!("engine: {error:?}"),
    };
    let out = input(
        &mut engine,
        Input::Started {
            now: Nanos(0),
            opened: vec![OpenedRole {
                endpoint: "out".into(),
                role: name("main"),
                channels: vec!["1".to_owned()],
                ratings: Vec::new(),
                groups: Vec::new(),
            }],
        },
    );
    assert!(
        out.iter()
            .any(|e| matches!(e, Effect::StoreSafePlan { .. }))
    );
    let out = input(
        &mut engine,
        Input::SafePlanResult {
            role: name("main"),
            revision: 1,
            outcome: ExchangeOutcome::Done,
        },
    );
    (engine, out)
}

fn call(out: Vec<Effect>) -> CallParts {
    match out.into_iter().find_map(|e| {
        if let Effect::Call { call, .. } = e {
            Some(call.into_parts())
        } else {
            None
        }
    }) {
        Some(call) => call,
        None => panic!("no call"),
    }
}

fn answer(engine: &mut Engine, call: CallParts, values: Vec<Observed>) -> Vec<Effect> {
    input(
        engine,
        Input::Reply {
            serial: call.serial,
            reply: CallReply::Done { values },
            at: TimeSpan {
                start: Nanos(0),
                end: Nanos(0),
            },
        },
    )
}

const BODY: &str = "uses supply main\n\ntest Stop\n  main.set voltage=12V limit=2A\n  main.set voltage=13V limit=2A\n  teardown\n    main.set voltage=2V limit=1A\n";

/// C1: catches teardown before the current reply, executing the remaining body after Stop,
/// and running teardown after an explicit second Stop.
#[test]
fn first_stop_waits_for_the_call_and_second_stop_cancels_and_skips_cleanup() {
    for second in [false, true] {
        let (mut engine, out) = started(BODY);
        let pending = call(out);
        let out = send(
            &mut engine,
            SafetyInput::Control {
                now: Nanos(0),
                control: SessionControl::Stop,
            },
        );
        assert!(
            !out.iter()
                .any(|e| matches!(e, Effect::Call { .. } | Effect::Safe { .. }))
        );
        if second {
            let out = send(
                &mut engine,
                SafetyInput::Control {
                    now: Nanos(0),
                    control: SessionControl::Stop,
                },
            );
            assert!(out.iter().any(|e| matches!(e, Effect::Safety(SafetyEffect::CancelSimulator { serial }) if *serial == pending.serial)));
        }
        let out = answer(&mut engine, pending, Vec::new());
        if second {
            assert!(!out.iter().any(|e| matches!(e, Effect::Call { .. })));
            assert!(
                out.iter()
                    .any(|e| matches!(e, Effect::Safe { role } if *role == name("main")))
            );
        } else {
            let cleanup = call(out);
            assert_eq!(cleanup.member, name("set"));
            assert_eq!(cleanup.args[0].1, Value::Quantity(volts(2, 0)));
            let out = answer(&mut engine, cleanup, Vec::new());
            assert!(out.iter().any(|e| matches!(e, Effect::Safe { .. })));
        }
    }
}

/// P1: catches pausing before a pending command ends and letting the next node run while paused.
#[test]
fn pause_is_a_command_boundary_and_resume_releases_the_next_node() {
    let (mut engine, out) = started(BODY);
    let pending = call(out);
    let out = send(
        &mut engine,
        SafetyInput::Control {
            now: Nanos(0),
            control: SessionControl::Pause,
        },
    );
    assert!(
        !out.iter()
            .any(|e| matches!(e, Effect::Record(EventBody::Pause(_))))
    );
    let out = answer(&mut engine, pending, Vec::new());
    assert!(out.iter().any(
        |e| matches!(e, Effect::Record(EventBody::Pause(p)) if p.action == PauseAction::Paused)
    ));
    assert!(!out.iter().any(|e| matches!(e, Effect::Call { .. })));
    let out = send(
        &mut engine,
        SafetyInput::Control {
            now: Nanos(0),
            control: SessionControl::Resume,
        },
    );
    assert!(out.iter().any(
        |e| matches!(e, Effect::Record(EventBody::Pause(p)) if p.action == PauseAction::Resumed)
    ));
    assert_eq!(call(out).args[0].1, Value::Quantity(volts(13, 0)));
}

/// P2: catches turning an interrupted observation window into a pass from later samples.
#[test]
fn an_open_window_is_inconclusive_when_the_run_pauses() {
    let text = "uses supply main\n\ntest Pause\n  main.set voltage=12V limit=2A\n    within 1s\n      always main.current in 0A .. 1A\n";
    let (mut engine, out) = started(text);
    let set = call(out);
    let read = call(answer(&mut engine, set, Vec::new()));
    assert_eq!(read.member, name("current"));
    send(
        &mut engine,
        SafetyInput::Control {
            now: Nanos(0),
            control: SessionControl::Pause,
        },
    );
    let out = answer(
        &mut engine,
        read,
        vec![Observed {
            name: name("current"),
            value: Value::Quantity(amps(2, 1)),
            origin: Origin::Measured,
            t: TimeInterval {
                earliest: Some(Nanos(0)),
                latest: Nanos(0),
            },
            clock: ClockName::Virtual,
        }],
    );
    assert!(out.iter().any(|e| matches!(e, Effect::Record(EventBody::Verdict(v)) if v.verdict == Verdict::Inconclusive(InconclusiveReason::PausedInWindow))), "{out:?}");
    assert!(!out.iter().any(|e| matches!(e, Effect::Call { .. })));
}

/// L4 / decision 31 and D-9: catches silently regrouping A/B/A, accepting A/B/A when B is on
/// another connection (one start delay of device A cannot run B between its roles,
/// FR-FNA-27), or rejecting another connection between two different devices.
#[test]
fn safe_order_rejects_a_device_split_by_a_role_of_another_device() {
    let order = vec![name("a1"), name("b"), name("a2")];
    let mut bindings = vec![
        SafeOrderBinding {
            role: name("a1"),
            device: "device_a".to_owned(),
            connection: "c1".to_owned(),
        },
        SafeOrderBinding {
            role: name("b"),
            device: "device_b".to_owned(),
            connection: "c1".to_owned(),
        },
        SafeOrderBinding {
            role: name("a2"),
            device: "device_a".to_owned(),
            connection: "c1".to_owned(),
        },
    ];
    let error = validate_safe_order(&order, &bindings).unwrap_err();
    assert!(
        matches!(error, EngineError::SafeOrderRefused(ref item) if item.kind == "safe_order_interleaved"
            && ["a2", "b", "device_a", "device_b", "c1", "safe_order"].iter().all(|word| item.subject.contains(word)))
    );
    bindings[1].connection = "c2".to_owned();
    let error = validate_safe_order(&order, &bindings).unwrap_err();
    assert!(
        matches!(error, EngineError::SafeOrderRefused(ref item) if item.kind == "safe_order_interleaved"
            && ["a2", "a1", "b", "device_a", "device_b", "c1", "c2", "safe_order"].iter().all(|word| item.subject.contains(word))),
        "{error:?}"
    );
    // Another connection between two devices of c1 keeps the written order by start delays.
    let mut separate = bindings.clone();
    separate[2].device = "device_c".to_owned();
    assert_eq!(validate_safe_order(&order, &separate), Ok(()));
    bindings[1].connection = "c1".to_owned();
    assert_eq!(
        validate_safe_order(&[name("a1"), name("a2"), name("b")], &bindings),
        Ok(())
    );
}

/// L4: the hand reference is independently parsed; the validator never generates its cases.
/// Version 2 (D-9) adds the device a role of another connection splits: the old
/// same-connection check accepted it (FR-FNA-27).
#[test]
fn hand_safe_order_reference_agrees_with_the_public_validator() {
    let reference = include_str!("../../../../fixtures/s3/adapter/safe-order.cases");
    let mut lines = reference.lines();
    assert_eq!(lines.next(), Some("hbs-safe-order 2"));
    let mut order = Vec::new();
    let mut bindings = Vec::new();
    let mut count = 0;
    for line in lines.filter(|line| !line.is_empty() && !line.starts_with('#')) {
        let words: Vec<_> = line.split_whitespace().collect();
        match words.as_slice() {
            ["case", _] => {
                order.clear();
                bindings.clear();
            }
            ["role", role, connection, device] => bindings.push(SafeOrderBinding {
                role: name(role),
                connection: (*connection).to_owned(),
                device: (*device).to_owned(),
            }),
            ["order", roles @ ..] => order = roles.iter().map(|role| name(role)).collect(),
            ["expect", expected] => {
                let result = validate_safe_order(&order, &bindings);
                match *expected {
                    "accepted" => assert_eq!(result, Ok(())),
                    "safe_order_interleaved" => assert!(
                        matches!(result, Err(EngineError::SafeOrderRefused(item)) if item.kind == "safe_order_interleaved")
                    ),
                    _ => panic!("unknown expectation"),
                }
                count += 1;
            }
            _ => panic!("invalid hand case"),
        }
    }
    assert_eq!(count, 4);
}

/// C3: interrupt/break use first-Stop cleanup; close/logoff/shutdown use emergency cancellation.
#[test]
fn console_inputs_select_the_declared_cleanup_or_emergency_path() {
    for event in [
        ConsoleEvent::Interrupt,
        ConsoleEvent::Break,
        ConsoleEvent::Close,
        ConsoleEvent::Logoff,
        ConsoleEvent::Shutdown,
    ] {
        let (mut engine, out) = started(BODY);
        let pending = call(out);
        let emergency = !matches!(event, ConsoleEvent::Interrupt | ConsoleEvent::Break);
        let out = send(
            &mut engine,
            SafetyInput::Console {
                now: Nanos(0),
                event,
            },
        );
        assert_eq!(
            out.iter()
                .any(|e| matches!(e, Effect::Safety(SafetyEffect::CancelSimulator { .. }))),
            emergency
        );
        let out = answer(&mut engine, pending, Vec::new());
        if emergency {
            assert!(out.iter().any(|e| matches!(e, Effect::Safe { .. })));
            assert!(!out.iter().any(|e| matches!(e, Effect::Call { .. })));
        } else {
            assert_eq!(call(out).args[0].1, Value::Quantity(volts(2, 0)));
        }
    }
}

/// T4: repeated successful samples cannot keep teardown alive, and its last call gets only
/// the remaining absolute budget. Catches serving due samples before checking teardown expiry.
#[test]
fn a_teardown_observation_window_cannot_extend_its_absolute_deadline() {
    let (mut engine, out) = started(
        "uses supply main\n\ntest Cleanup\n  main.off\n  teardown\n    main.set voltage=12V limit=2A\n      within 20s\n        always main.current in 0A .. 1A\n",
    );
    let mut pending = std::collections::VecDeque::from(out);
    let mut now = Nanos(0);
    let mut last_deadline = None;
    let mut expiry = false;
    let mut safe = false;
    for _ in 0..1000 {
        let Some(effect) = pending.pop_front() else {
            break;
        };
        let reply = match effect {
            Effect::Call { call, deadline_ms } => {
                let call = call.into_parts();
                assert!(now < Nanos(10_000_000_000));
                last_deadline = Some(deadline_ms);
                let values = if call.member == name("current") {
                    vec![Observed {
                        name: name("current"),
                        value: Value::Quantity(amps(0, 0)),
                        origin: Origin::Measured,
                        t: TimeInterval {
                            earliest: Some(now),
                            latest: now,
                        },
                        clock: ClockName::Virtual,
                    }]
                } else {
                    Vec::new()
                };
                Some(Input::Reply {
                    serial: call.serial,
                    reply: CallReply::Done { values },
                    at: TimeSpan {
                        start: now,
                        end: now,
                    },
                })
            }
            Effect::WaitUntil { at } => {
                now = at;
                Some(Input::TimeReached { now })
            }
            Effect::Record(EventBody::NodeError(error)) => {
                expiry |= error.phase == hbs_record::NodePhase::Teardown
                    && error.cause.kind == "teardown_expired";
                None
            }
            Effect::Record(_) => None,
            Effect::Safe { .. } => {
                safe = true;
                break;
            }
            other => panic!("unexpected teardown effect: {other:?}"),
        };
        if let Some(reply) = reply {
            pending.extend(input(&mut engine, reply));
        }
    }
    assert!(safe && expiry);
    assert_eq!(now, Nanos(10_000_000_000));
    assert_eq!(last_deadline, Some(100));
}

/// A1 K20: the connection owner numbers only validated confirmation reads, across roles.
#[test]
fn recovery_session_owns_numbers_and_only_validated_confirmation_reads() {
    let registry = std_registry_declared();
    let supply = registry
        .types()
        .iter()
        .find(|t| t.id.name.as_str() == "supply")
        .unwrap();
    let off = name("off");
    let on = name("on");
    assert!(
        RecoveryConfirmation::for_plan(&name("main"), supply, None, &[&on], &[], registry.units())
            .is_err()
    );
    struct Connection;
    let mut session = RecoverySession::bind(Connection);
    for (role, number) in [("first", 1), ("second", 2)] {
        let role = name(role);
        let confirm =
            RecoveryConfirmation::for_plan(&role, supply, None, &[&off], &[], registry.units())
                .unwrap()
                .unwrap();
        let call = session
            .with_confirmation(&confirm, |call| call.parts().clone())
            .unwrap();
        assert_eq!(call.serial, CallSerial(number));
        assert_eq!(call.role, role);
        assert_eq!(call.kind, CallKind::Reading);
        assert_eq!(call.member, name("output"));
        assert_eq!(call.cause, CallCause::SafeConfirm);
        assert!(call.args.is_empty());
    }
}

/// N4: an incomplete declaration matters only on a shared connection with a multichannel device.
#[test]
fn incomplete_order_depends_on_the_opened_routing() {
    let roles = ["a1", "a2", "b"].map(name);
    let make = |role: &Name, connection: &str, device: &str| SafeOrderBinding {
        role: role.clone(),
        connection: connection.into(),
        device: device.into(),
    };
    let mut bindings = [
        make(&roles[0], "c1", "A"),
        make(&roles[1], "c1", "A"),
        make(&roles[2], "c1", "B"),
    ];
    assert!(matches!(
        validate_session_order(&roles[..2], &roles, &bindings),
        Err(EngineError::SafeOrderRefused(item))
            if item.kind == "safe_order_incomplete" && item.place.is_none()
                // Record text in English (FX-ENG1's request 2); the command line adds the guide.
                && item.subject == "role b of device B on connection c1 is not in safe_order, which names other roles of that connection"
    ));
    assert!(matches!(
        validate_session_order(&[], &[roles[0].clone(), roles[2].clone(), roles[1].clone()], &bindings),
        Err(EngineError::SafeOrderRefused(item)) if item.kind == "safe_order_incomplete"
    ));
    // The second device is unopened, or has its own connection.
    assert_eq!(
        validate_session_order(&[], &roles[..2], &bindings[..2]),
        Ok(())
    );
    bindings[2].connection = "c2".into();
    assert_eq!(validate_session_order(&[], &roles, &bindings), Ok(()));
    // Three single-role devices on the same connection have no grouping to lose.
    bindings[2].connection = "c1".into();
    bindings[1].device = "C".into();
    assert_eq!(validate_session_order(&[], &roles, &bindings), Ok(()));
    // Missing routing is a host input error, independently of the profile.
    bindings[1].connection.clear();
    assert!(matches!(
        validate_session_order(&[], &roles, &bindings),
        Err(EngineError::UnexpectedInput { .. })
    ));
}
