#![cfg(test)]

use hbs_engine::*;
use hbs_record::{Event, EventBody, ExitCode, fixtures as r};
use hbs_schema::fixtures::{amps, digest, name, type_id, volts};
use hbs_schema::{ClockName, Detail, Nanos, Origin, Source, TimeInterval, TimeSpan, Value};
use std::{collections::VecDeque, sync::Arc};

#[derive(Clone, Copy, Debug)]
enum Fault {
    Reject,
    NoReply,
    Exit,
    ControlEof,
    ReleaseEof(hbs_record::ReleaseScope),
    OutOfLimit,
    RecordFailed,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Position {
    Setup,
    Body,
    Cleanup,
    Safety,
}
fn detail() -> Detail {
    Detail {
        kind: "gate_fault".into(),
        text: None,
    }
}
fn value(field: &str, value: Value, now: Nanos) -> Observed {
    Observed {
        name: name(field),
        value,
        origin: Origin::SetpointReadback,
        t: TimeInterval {
            earliest: Some(now),
            latest: now,
        },
        clock: ClockName::Virtual,
    }
}
pub(super) fn connection_loss(rehearsal: bool, now: Nanos) -> Input {
    if rehearsal {
        Input::Safety(Box::new(SafetyInput::ConnectionFailed {
            now,
            connection: name("c1"),
            failure: ConnectionFailure::Closed,
            detail: detail(),
            outstanding: Outstanding::Written(UnknownCause::ReplyLost),
        }))
    } else {
        Input::PortLost {
            detail: detail(),
            now,
            outstanding: Outstanding::Written(UnknownCause::ReplyLost),
        }
    }
}

fn exercise(
    text: &str,
    inject: Option<(usize, Fault)>,
    violations: &mut Vec<String>,
) -> (Vec<String>, Vec<Event>, hbs_record::RunResult) {
    exercise_shape(false, text, inject, violations)
}

fn exercise_shape(
    rehearsal: bool,
    text: &str,
    inject: Option<(usize, Fault)>,
    violations: &mut Vec<String>,
) -> (Vec<String>, Vec<Event>, hbs_record::RunResult) {
    exercise_boundary(rehearsal, text, inject, None, violations)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Exchange {
    Store,
    Safe,
    Subscribe,
}

fn exercise_boundary(
    rehearsal: bool,
    text: &str,
    inject: Option<(usize, Fault)>,
    boundary: Option<(Exchange, Fault)>,
    violations: &mut Vec<String>,
) -> (Vec<String>, Vec<Event>, hbs_record::RunResult) {
    exercise_session(rehearsal, false, text, inject, boundary, None, violations)
}

fn exercise_session(
    rehearsal: bool,
    interactive: bool,
    text: &str,
    inject: Option<(usize, Fault)>,
    boundary: Option<(Exchange, Fault)>,
    debug_resume: Option<DebugAction>,
    violations: &mut Vec<String>,
) -> (Vec<String>, Vec<Event>, hbs_record::RunResult) {
    let registry = hbs_catalog::fixtures::std_registry_declared();
    let mut dut = hbs_bench::fixtures::dut_ecu_a();
    if interactive {
        dut.roles.retain(|r| r.name == name("main"));
        dut.safe_order = Some(vec![name("main")]);
        dut.identify.clear();
    }
    let plan = crate::stage_two::runnable(&[text], &registry, &dut);
    let next_plan = interactive.then(|| plan.clone());
    let source = if interactive {
        Source::Bench
    } else {
        Source::Simulated
    };
    let mut engine = if interactive {
        let e = Engine::bench_session(
            Arc::new(registry),
            Arc::new(dut),
            RunConfig {
                target: RunTarget::Bench,
                session: SessionShape::SIMULATOR,
                call_deadline_ms: 1000,
            },
        )
        .unwrap();
        let mut e = super::arming::opened_in(e, super::arming::description());
        super::arming::arm_with_readback(&mut e, Nanos(0));
        e.select_verified_bench_run(plan, digest('b')).unwrap();
        e
    } else if rehearsal {
        super::arming::ready_for(text)
    } else {
        Engine::new(
            plan,
            Arc::new(registry),
            Arc::new(dut),
            RunConfig {
                target: RunTarget::Simulated,
                session: SessionShape::SIMULATOR,
                call_deadline_ms: 1000,
            },
        )
        .unwrap()
    };
    let clock = if rehearsal {
        ClockName::Engine
    } else {
        ClockName::Virtual
    };
    let opened = if rehearsal {
        super::arming::description().devices.remove(0).roles
    } else {
        vec![OpenedRole {
            endpoint: "out".into(),
            role: name("main"),
            channels: vec!["1".into()],
            ratings: Vec::new(),
            groups: Vec::new(),
        }]
    };
    let debug_step = hbs_schema::StepRef {
        input: crate::stage_two::file(0),
        line: 4,
        path: vec![hbs_schema::ScopeSeg::File, hbs_schema::ScopeSeg::Test(1)],
    };
    if debug_resume.is_some() {
        engine
            .configure_debug(vec![debug_step.clone()], false)
            .unwrap();
    }
    let mut resumed = false;
    let mut queue: VecDeque<_> = engine
        .handle(Input::Started {
            now: Nanos(0),
            opened,
        })
        .unwrap()
        .into();
    // The record version the host writes: the engine's lines of an end that leaves tests unrun
    // (`not_run`) stand in version 2 only (FX-ENG4).
    let mut header = r::header(
        hbs_record::RECORD_VERSION,
        1,
        r::tool("gate".into(), "1".into()),
        "EXAMPLE_RUN".into(),
        "20260101T000000Z".into(),
        source,
        clock,
        Vec::new(),
        r::dut_ref(name("ecu_a"), digest('d')),
        digest('a'),
        digest('b'),
        vec![r::input_ref(
            hbs_record::InputKind::Test,
            "gate.hbt".into(),
            digest('c'),
        )],
        vec![r::role_ref(name("main"), type_id("supply", 1), source)],
        Vec::new(),
    );
    if rehearsal {
        header.arming = Some(Box::new(hbs_record::ArmingHeader {
            rehearsal: !interactive,
            permit: None,
            fingerprint: digest('a'),
            jobs: vec![],
        }));
    }
    let mut bodies = vec![EventBody::Header(header)];
    let mut now = Nanos(0);
    let mut calls = Vec::new();
    let mut injected = false;
    let mut boundary_seen = false;
    let mut injected_position = None;
    let mut injected_step = None;
    let mut out_of_range = None;
    let mut finished = false;
    let mut wake = None;
    for _ in 0..1000 {
        let Some(effect) = queue.pop_front() else {
            if let Some(action) = &debug_resume
                && !resumed
            {
                let held = engine.debug_position().unwrap();
                assert_eq!(
                    (held.state, held.step.as_ref()),
                    (DebugPhase::AtBreakpoint, Some(&debug_step))
                );
                assert!(calls.is_empty());
                resumed = true;
                queue.extend(
                    engine
                        .handle(Input::Debug {
                            now,
                            token: held.token,
                            action: Box::new(action.clone()),
                        })
                        .unwrap(),
                );
                continue;
            }
            let Some(at) = wake.take() else { break };
            now = at;
            queue.extend(
                engine
                    .handle(Input::Safety(Box::new(SafetyInput::Wake { now })))
                    .unwrap(),
            );
            continue;
        };
        let at = TimeSpan {
            start: now,
            end: now,
        };
        let exchange = match &effect {
            Effect::Safety(SafetyEffect::Safe { .. }) | Effect::Safe { .. } => Some(Exchange::Safe),
            Effect::StoreSafePlan { .. } | Effect::Safety(SafetyEffect::StorePlan { .. }) => {
                Some(Exchange::Store)
            }
            Effect::Subscribe { .. } => Some(Exchange::Subscribe),
            _ => None,
        };
        let hit = boundary.filter(|(selected, _)| !boundary_seen && exchange == Some(*selected));
        let outcome = match hit {
            None => ExchangeOutcome::Done,
            Some((_, fault)) => {
                boundary_seen = true;
                match fault {
                    Fault::Reject => ExchangeOutcome::AdapterRejected { detail: detail() },
                    Fault::NoReply => ExchangeOutcome::Unknown {
                        detail: detail(),
                        cause: UnknownCause::Deadline,
                    },
                    Fault::ControlEof => {
                        queue.extend(
                            engine
                                .handle(Input::Safety(Box::new(SafetyInput::ControlLost {
                                    now,
                                    reason: hbs_record::ControlLoss::Eof,
                                })))
                                .unwrap(),
                        );
                        ExchangeOutcome::Done
                    }
                    Fault::Exit => {
                        queue.extend(engine.handle(connection_loss(rehearsal, now)).unwrap());
                        continue;
                    }
                    _ => panic!("not a fault of this exchange"),
                }
            }
        };
        let commanded = (outcome == ExchangeOutcome::Done).then_some(true);
        let input = match effect {
            Effect::Record(body) => {
                bodies.push(body);
                continue;
            }
            Effect::Finished(_) => {
                finished = true;
                break;
            }
            Effect::StoreSafePlan { role, revision, .. } => Input::SafePlanResult {
                role,
                revision,
                outcome,
            },
            Effect::Safe { role } => Input::SafeResult {
                sessions: Vec::new(),
                role,
                outcome,
                channels: vec![SafeChannelResult {
                    channel: "1".into(),
                    commanded,
                }],
                at,
            },
            Effect::WaitUntil { at } => {
                now = at;
                Input::TimeReached { now }
            }
            Effect::Safety(SafetyEffect::WakeAt { at }) => {
                if at > now {
                    wake = Some(at);
                }
                continue;
            }
            Effect::Safety(SafetyEffect::CancelSimulator { .. }) => {
                continue;
            }
            Effect::Call { call, .. } => {
                let call = call.into_parts();
                let index = calls.len();
                calls.push(call.member.as_str().to_owned());
                let mut values = match call.member.as_str() {
                    "setpoint" => vec![
                        value("voltage", Value::Quantity(volts(12, 0)), now),
                        value("limit", Value::Quantity(amps(2, 0)), now),
                    ],
                    "voltage" => vec![Observed {
                        origin: Origin::Measured,
                        ..value("voltage", Value::Quantity(volts(12, 0)), now)
                    }],
                    "output" => vec![value("output", Value::Word(name("off")), now)],
                    "set" | "on" | "off" => Vec::new(),
                    member => panic!("unmodeled member {member}"),
                };
                for value in &mut values {
                    value.clock = clock;
                }
                // A timed condition can recover from a single bad sample. Hold this
                // sensor outside its threshold for every poll of the injected line.
                if matches!(inject, Some((selected, Fault::OutOfLimit)) if selected == index) {
                    out_of_range = Some((call.cause, call.step.clone(), call.member.clone()));
                }
                if out_of_range.as_ref().is_some_and(|(cause, step, member)| {
                    *cause == call.cause && step == &call.step && member == &call.member
                }) {
                    values[0].value = if call.member == name("output") {
                        Value::Word(name("on"))
                    } else {
                        Value::Quantity(volts(20, 0))
                    };
                }
                let mut reply = CallReply::Done {
                    values: values.clone(),
                };
                if let Some((selected, fault)) = inject
                    && selected == index
                {
                    injected = true;
                    // An implicit release points at its enclosing test declaration.
                    let scope_release = call.step.as_ref().is_some_and(|step| {
                        step.line
                            .checked_sub(1)
                            .and_then(|n| text.lines().nth(n as usize))
                            .is_some_and(|line| line.trim_start().starts_with("test "))
                    });
                    let position = if matches!(fault, Fault::ReleaseEof(_)) || scope_release {
                        Position::Cleanup
                    } else if call.cause == CallCause::SafeConfirm {
                        Position::Safety
                    } else if call
                        .step
                        .as_ref()
                        .is_some_and(|s| s.path.contains(&hbs_schema::ScopeSeg::Setup))
                    {
                        Position::Setup
                    } else if call
                        .step
                        .as_ref()
                        .is_some_and(|s| s.path.contains(&hbs_schema::ScopeSeg::Teardown))
                    {
                        Position::Cleanup
                    } else {
                        Position::Body
                    };
                    injected_position = Some(position);
                    injected_step = call.step.clone();
                    match fault {
                        Fault::Exit => {
                            queue.extend(engine.handle(connection_loss(rehearsal, now)).unwrap());
                            continue;
                        }
                        Fault::ControlEof | Fault::ReleaseEof(_) => {
                            queue.extend(
                                engine
                                    .handle(Input::Safety(Box::new(SafetyInput::ControlLost {
                                        now,
                                        reason: hbs_record::ControlLoss::Eof,
                                    })))
                                    .unwrap(),
                            );
                        }
                        Fault::RecordFailed => {
                            queue.extend(
                                engine
                                    .handle(Input::Safety(Box::new(SafetyInput::RecordFailed {
                                        now,
                                        detail: detail(),
                                    })))
                                    .unwrap(),
                            );
                        }
                        Fault::Reject => reply = CallReply::DeviceRejected { detail: detail() },
                        Fault::NoReply => {
                            reply = CallReply::Unknown {
                                cause: UnknownCause::Deadline,
                                detail: detail(),
                            }
                        }
                        Fault::OutOfLimit => {
                            assert!(matches!(
                                call.member.as_str(),
                                "setpoint" | "voltage" | "output"
                            ));
                            reply = CallReply::Done { values };
                        }
                    }
                }
                Input::Reply {
                    serial: call.serial,
                    reply,
                    at,
                }
            }
            Effect::Safety(SafetyEffect::Journal { serial, .. }) => {
                Input::Safety(Box::new(SafetyInput::JournalResult {
                    now,
                    serial,
                    result: Ok(()),
                }))
            }
            Effect::Safety(SafetyEffect::Safe { device, .. }) => {
                Input::Safety(Box::new(SafetyInput::Safed {
                    device,
                    outcome,
                    channels: vec![SessionSafeResult {
                        endpoint: "out".into(),
                        channel: "1".into(),
                        commanded,
                        reason: None,
                    }],
                    at,
                }))
            }
            Effect::Safety(SafetyEffect::EndAdapter { connection }) => {
                Input::Safety(Box::new(SafetyInput::AdapterEnded {
                    now,
                    connection,
                    outcome: ExchangeOutcome::Done,
                }))
            }
            Effect::Safety(SafetyEffect::RestartSafeOnly { connection }) => {
                Input::Safety(Box::new(SafetyInput::Restarted {
                    now,
                    connection,
                    outcome: ExchangeOutcome::AdapterRejected { detail: detail() },
                    devices: vec![],
                }))
            }
            Effect::Safety(SafetyEffect::StorePlan {
                device, revision, ..
            }) => Input::Safety(Box::new(SafetyInput::PlanStored {
                now,
                device,
                revision,
                outcome,
            })),
            Effect::Safety(SafetyEffect::Kick { .. } | SafetyEffect::Cancel { .. }) => continue,
            Effect::Subscribe { stream, .. } => Input::Subscribed {
                stream,
                outcome,
                at,
            },
            Effect::Mark { stream } => Input::Marked {
                stream,
                outcome: ExchangeOutcome::Done,
                mark_seq: Some(0),
                at,
            },
            other => panic!("unmodeled effect {other:?}"),
        };
        queue.extend(
            engine
                .handle(input)
                .unwrap_or_else(|error| panic!("{inject:?}, calls {calls:?}: {error:?}")),
        );
    }
    assert_eq!(resumed, debug_resume.is_some());
    assert!(finished, "no finish: {inject:?}, calls {calls:?}");
    assert_eq!(injected, inject.is_some());
    assert_eq!(boundary_seen, boundary.is_some(), "{boundary:?}");
    let recording_lost = matches!(inject, Some((_, Fault::RecordFailed)));
    if !recording_lost {
        bodies.push(EventBody::Tail);
    }
    let events = bodies
        .into_iter()
        .enumerate()
        .map(|(n, body)| Event {
            n: n as u64,
            source,
            body,
            redacted: None,
        })
        .collect::<Vec<_>>();
    let folded = hbs_record::fold(&events)
        .unwrap_or_else(|error| panic!("{inject:?} {calls:?}: {error:?}\n{events:#?}"));
    if recording_lost {
        assert!(!folded.complete);
        let next = next_plan.expect("interactive selection");
        assert!(engine.return_to_bench().is_err());
        assert!(engine.select_bench_run(next).is_err());
        assert!(calls.iter().any(|member| member == "output"), "{calls:?}");
        return (calls, events, folded);
    }
    assert_eq!(folded.end_states.len(), 1, "{inject:?}");
    assert_eq!(folded.end_states[0].role, name("main"));
    assert_eq!(folded.end_states[0].channel, "1");
    if let Some(next) = next_plan {
        assert!(events.iter().all(|e| e.source == Source::Bench));
        engine.return_to_bench().unwrap();
        let revoked = events.iter().any(
            |e| matches!(&e.body, EventBody::Arm(a) if a.state == hbs_record::ArmState::Disarmed),
        );
        let retained = !revoked && folded.end_states[0].state == hbs_record::EndState::Confirmed;
        assert_eq!(engine.bench_idle_deadline().is_some(), retained);
        assert_eq!(engine.select_bench_run(next).is_ok(), retained);
        if matches!(inject, Some((_, Fault::Exit | Fault::ControlEof))) {
            assert!(!retained, "{inject:?}");
        }
        if matches!(inject, Some((_, Fault::Exit))) {
            assert!(events.iter().any(|e| matches!(&e.body, EventBody::Connection(c) if c.action == hbs_record::ConnectionAction::RestartFailed)));
        }
    }
    if let Some((_, fault)) = inject {
        let lost_connection = matches!(fault, Fault::Exit);
        let lost_control = matches!(fault, Fault::ControlEof | Fault::ReleaseEof(_));
        let loss_code = if rehearsal && lost_connection {
            ExitCode::Unconfirmed
        } else {
            ExitCode::Errored
        };
        let readback = events.iter().any(|event| {
            matches!(&event.body, EventBody::Read(read)
            if read.cause == hbs_record::ReadCause::SafeConfirm
            && read.outcome == hbs_record::ActionOutcome::Issued(hbs_record::LineOutcome::Done))
        });
        // This host supplies a successful "off" read while the device is reachable;
        // its safe-only reopen is refused after a connection loss.
        let expected_end = if lost_connection {
            hbs_record::EndState::Unknown
        } else {
            hbs_record::EndState::Confirmed
        };
        let end_is_expected =
            readback == !lost_connection && folded.end_states[0].state == expected_end;
        let code = hbs_record::exit_code(&folded);
        let good = match injected_position.unwrap() {
            Position::Setup => {
                !folded.tests.is_empty()
                    && folded
                        .tests
                        .iter()
                        .all(|test| test.verdict == hbs_schema::Verdict::Error)
                    && code == loss_code
            }
            Position::Body if lost_control => {
                !folded.tests.is_empty()
                    && folded
                        .tests
                        .iter()
                        .all(|test| test.verdict == hbs_schema::Verdict::Aborted)
                    && code
                        == if rehearsal
                            && folded.end_states[0].state != hbs_record::EndState::Confirmed
                        {
                            ExitCode::Unconfirmed
                        } else {
                            ExitCode::Errored
                        }
            }
            Position::Body => {
                !folded.tests.is_empty()
                    && folded
                        .tests
                        .iter()
                        .all(|test| test.verdict != hbs_schema::Verdict::Pass)
                    && end_is_expected
                    && code != ExitCode::Clean
            }
            Position::Cleanup => {
                !folded.tests.is_empty()
                    && folded
                        .tests
                        .iter()
                        .all(|test| test.verdict == hbs_schema::Verdict::Pass)
                    && folded
                        .cleanup_failures
                        .iter()
                        .any(|failure| failure.step == injected_step && !failure.kind.is_empty())
                    && (folded.tests.iter().any(|test| test.cleanup_failed)
                        || folded.files.iter().any(|file| file.cleanup_failed))
                    && code
                        == if lost_connection || lost_control {
                            loss_code
                        } else {
                            ExitCode::Clean
                        }
            }
            Position::Safety if matches!(inject, Some((_, Fault::ControlEof))) => {
                folded
                    .tests
                    .iter()
                    .all(|test| test.verdict == hbs_schema::Verdict::Pass)
                    && folded.control_lost
                    && hbs_record::exit_code(&folded)
                        == if rehearsal
                            && folded.end_states[0].state != hbs_record::EndState::Confirmed
                        {
                            ExitCode::Unconfirmed
                        } else {
                            ExitCode::Errored
                        }
            }
            Position::Safety => {
                folded
                    .tests
                    .iter()
                    .all(|test| test.verdict == hbs_schema::Verdict::Pass)
                    && folded.end_states[0].state != hbs_record::EndState::Confirmed
                    && hbs_record::exit_code(&folded)
                        == if rehearsal {
                            ExitCode::Unconfirmed
                        } else {
                            ExitCode::Errored
                        }
            }
        };
        if !good {
            violations.push(format!(
                "{inject:?} {injected_position:?}; calls={calls:?}; result={folded:?}"
            ));
        }
    } else if boundary.is_none() {
        assert_eq!(hbs_record::exit_code(&folded), ExitCode::Clean);
    }
    if let Some((_, Fault::ReleaseEof(expected))) = inject {
        assert!(events.iter().any(|event| matches!(&event.body, EventBody::ControlLost(loss) if loss.engine_release == Some(expected))));
    }
    (calls, events, folded)
}

#[test]
fn every_generated_call_position_crosses_reply_faults_loss_and_control_eof() {
    for rehearsal in [false, true] {
        let mut violations = Vec::new();
        for layout in 0..6 {
            for repetitions in 1..=3 {
                let body = "main.set voltage=12V limit=2A\nmain.on\nexpect main.voltage == 12V +- 0.1V\nwait 1ms\nmain.off\n";
                let mut text = "uses supply main\n\nsetup\n  main.set voltage=12V limit=2A\nteardown\n  main.off\n  main.off\n\n".to_owned();
                if layout == 2 {
                    text.push_str("group cycle\n  param psu supply\n");
                    for line in body.replace("main.", "psu.").lines() {
                        text.push_str(&format!("  {line}\n"));
                    }
                }
                text.push_str("\ntest Boundaries\n");
                if layout == 5 {
                    text.push_str("  watch always main.voltage in 11V .. 13V\n");
                }
                text.push_str("  setup\n    main.set voltage=12V limit=2A\n");
                if layout == 0 {
                    for _ in 0..repetitions {
                        for line in body.lines() {
                            text.push_str(&format!("  {line}\n"));
                        }
                    }
                } else {
                    text.push_str(&format!("  repeat {repetitions}\n    step Nested\n"));
                    if layout == 2 {
                        text.push_str("      call cycle psu=main\n");
                    } else if layout == 3 {
                        text.push_str("      for each delay in 1ms, 2ms\n        wait $delay\n        main.set voltage=12V limit=2A\n        expect main.voltage == 12V +- 0.1V\n");
                    } else if layout == 4 {
                        text.push_str("      wait until main.voltage in 11V .. 13V timeout 20ms\n      main.set voltage=12V limit=2A\n        within 20ms\n          expect main.voltage in 11V .. 13V\n");
                    } else {
                        for line in body.lines() {
                            text.push_str(&format!("      {line}\n"));
                        }
                    }
                }
                text.push_str("  teardown\n    main.off\n    main.off\n");
                let (calls, _, _) = exercise_shape(rehearsal, &text, None, &mut violations);
                for (index, member) in calls.iter().enumerate() {
                    for fault in [
                        Fault::Reject,
                        Fault::NoReply,
                        Fault::Exit,
                        Fault::ControlEof,
                    ] {
                        exercise_shape(rehearsal, &text, Some((index, fault)), &mut violations);
                    }
                    if matches!(member.as_str(), "setpoint" | "voltage" | "output") {
                        exercise_shape(
                            rehearsal,
                            &text,
                            Some((index, Fault::OutOfLimit)),
                            &mut violations,
                        );
                    }
                }
            }
        }
        assert!(
            violations.is_empty(),
            "rehearsal={rehearsal}, position violations: {violations:#?}"
        );
    }
}

#[test]
fn control_loss_during_implicit_test_and_file_releases_preserves_the_body_and_finishes_safety() {
    use hbs_record::ReleaseScope;
    for (scope, text) in [
        (
            ReleaseScope::Test,
            "uses supply main\n\ntest Held\n  main.set voltage=12V limit=2A\n  main.on\n  expect main.voltage == 12V +- 0.1V\n",
        ),
        (
            ReleaseScope::File,
            "uses supply main\n\nsetup\n  main.set voltage=12V limit=2A\n  main.on\n\ntest Held\n  expect main.voltage == 12V +- 0.1V\n",
        ),
    ] {
        let mut violations = Vec::new();
        let (calls, _, _) = exercise(text, None, &mut violations);
        let index = calls.iter().position(|call| call == "off").unwrap();
        let (_, _, result) = exercise(
            text,
            Some((index, Fault::ReleaseEof(scope))),
            &mut violations,
        );
        assert!(violations.is_empty(), "{violations:?}");
        assert_eq!(result.tests[0].cleanup_failed, scope == ReleaseScope::Test);
        assert_eq!(
            result.files.iter().any(|file| file.cleanup_failed),
            scope == ReleaseScope::File
        );
        assert_eq!(result.tests[0].checks, 1);
        assert_eq!(result.end_states[0].state, hbs_record::EndState::Confirmed);
    }
}

#[test]
fn failed_setup_and_interrupted_setup_keep_distinct_evidence_for_the_same_plan() {
    use hbs_schema::{ScopeSeg, Verdict};
    let text = "uses supply main\n\ngroup cycle\n  param psu supply\n  expect psu.voltage == 12V +- 0.1V\n\ntest Nested\n  setup\n    main.set voltage=12V limit=2A\n  repeat 3\n    step Inside\n      call cycle psu=main\n";
    for fault in [Fault::ControlEof, Fault::Exit, Fault::Reject] {
        let mut violations = Vec::new();
        let (_, events, result) = exercise(text, Some((0, fault)), &mut violations);
        assert!(violations.is_empty(), "{violations:?}");
        assert_eq!(result.tests[0].checks, 0);
        assert_eq!(result.tests[0].verdict, Verdict::Error);
        assert!(events.iter().all(|e| !matches!(&e.body, EventBody::Enter(scope) if scope.scope != hbs_record::ScopeKind::Test)));
        let lines = &result.tests[0].lines;
        if matches!(fault, Fault::Reject) {
            assert_eq!(lines.len(), 1);
            assert_eq!(lines[0].step.line, 5);
            assert_eq!(
                lines[0].step.path,
                [
                    ScopeSeg::File,
                    ScopeSeg::Test(1),
                    ScopeSeg::Step(1),
                    ScopeSeg::Call(12)
                ]
            );
            assert_eq!(lines[0].blocked_by.as_ref().unwrap().line, 9);
        } else {
            // FX-ENG5: the control loss cut the setup, so the group's line it left unrun is not
            // evaluated for it, at its planned place and blocked by no line (no line failed).
            // FX-PORT: a lost port cuts the same way, the line `not_evaluated(port_lost)`
            // (`hbs_engine.md` 17.12.4); before, it wrote no such line.
            let reason = if matches!(fault, Fault::ControlEof) {
                hbs_schema::NotEvaluatedReason::ControlLost
            } else {
                hbs_schema::NotEvaluatedReason::PortLost
            };
            let [line] = lines.as_slice() else {
                panic!("{fault:?}: {lines:#?}");
            };
            assert_eq!(line.verdict, Verdict::NotEvaluated(reason), "{fault:?}");
            assert_eq!(line.step.line, 5);
            assert_eq!(
                line.step.path,
                [
                    ScopeSeg::File,
                    ScopeSeg::Test(1),
                    ScopeSeg::Step(1),
                    ScopeSeg::Call(12)
                ]
            );
            assert!(line.blocked_by.is_none());
            let interruption = events
                .iter()
                .position(|e| match (&e.body, fault) {
                    (EventBody::ControlLost(loss), Fault::ControlEof) => {
                        loss.step.as_ref().is_some_and(|s| s.line == 9)
                    }
                    (EventBody::Fault(f), Fault::Exit) => f.kind == hbs_record::FaultKind::PortLost,
                    _ => false,
                })
                .unwrap();
            assert!(
                events[interruption + 1..]
                    .iter()
                    .any(|e| matches!(&e.body, EventBody::Leave(_)))
            );
        }
    }
}

#[test]
fn cleanup_continues_after_a_failed_or_interrupted_first_action() {
    let text = "uses supply main\n\ntest Cleanup\n  expect main.voltage == 12V +- 0.1V\n  teardown\n    main.off\n    main.off\n";
    let mut violations = Vec::new();
    for rehearsal in [false, true] {
        let (normal, _, _) = exercise_shape(rehearsal, text, None, &mut violations);
        let index = normal.iter().position(|member| member == "off").unwrap();
        for (fault, cause) in [(Fault::ControlEof, "eof"), (Fault::Reject, "gate_fault")] {
            let (_, events, result) =
                exercise_shape(rehearsal, text, Some((index, fault)), &mut violations);
            let failure = result
                .cleanup_failures
                .iter()
                .find(|failure| failure.kind == cause)
                .unwrap();
            assert_eq!(failure.step.as_ref().unwrap().line, 6);
            let next = events
                .iter()
                .find(|e| {
                    matches!(&e.body, EventBody::Action(a) if a.step.line == 7
            && a.outcome == hbs_record::ActionOutcome::Issued(hbs_record::LineOutcome::Done))
                })
                .unwrap();
            assert!(failure.n < next.n);
            assert!(events.iter().any(|e| e.n > next.n && matches!(&e.body, EventBody::EndState(end) if end.state == hbs_record::EndState::Confirmed)));
            assert_eq!(
                hbs_record::exit_code(&result),
                if matches!(fault, Fault::ControlEof) {
                    ExitCode::Errored
                } else {
                    ExitCode::Clean
                }
            );
        }
    }
    assert!(violations.is_empty(), "{violations:?}");
}

#[test]
fn safe_request_faults_preserve_the_body_and_only_readback_can_confirm() {
    use hbs_record::{EndState, LineOutcome};
    let text = "uses supply main\n\ntest Final\n  expect main.voltage == 12V +- 0.1V\n";
    for rehearsal in [false, true] {
        for (fault, expected_line) in [
            (Fault::Reject, LineOutcome::AdapterRejected),
            (Fault::NoReply, LineOutcome::Unknown),
            (Fault::Exit, LineOutcome::Unknown),
            (Fault::ControlEof, LineOutcome::Done),
        ] {
            let (_, events, result) = exercise_boundary(
                rehearsal,
                text,
                None,
                Some((Exchange::Safe, fault)),
                &mut vec![],
            );
            assert_eq!(result.tests.len(), 1);
            assert_eq!(result.tests[0].verdict, hbs_schema::Verdict::Pass);
            assert!(events.iter().any(|e| matches!(&e.body, EventBody::Safe(s) if s.role == name("main") && s.outcome == expected_line)), "{fault:?}");
            let readback = events.iter().any(|e| matches!(&e.body, EventBody::Read(r) if r.cause == hbs_record::ReadCause::SafeConfirm && r.outcome == hbs_record::ActionOutcome::Issued(LineOutcome::Done)));
            if matches!(fault, Fault::Exit) || rehearsal && !matches!(fault, Fault::ControlEof) {
                assert!(!readback);
                assert_eq!(result.end_states[0].state, EndState::Unknown);
                assert_eq!(
                    hbs_record::exit_code(&result),
                    if rehearsal {
                        ExitCode::Unconfirmed
                    } else {
                        ExitCode::Errored
                    }
                );
            } else {
                assert!(readback);
                assert_eq!(result.end_states[0].state, EndState::Confirmed);
                assert_eq!(
                    hbs_record::exit_code(&result),
                    if matches!(fault, Fault::ControlEof) {
                        ExitCode::Errored
                    } else {
                        ExitCode::Clean
                    }
                );
            }
        }
    }
}

#[test]
fn initial_safe_plan_faults_preserve_the_exchange_and_never_arm_an_unstored_device() {
    use hbs_record::{ArmState, LineOutcome};
    let text =
        "uses supply main\n\ntest Stored\n  main.off\n  expect main.voltage == 12V +- 0.1V\n";
    for (fault, expected) in [
        (Fault::Reject, LineOutcome::AdapterRejected),
        (Fault::NoReply, LineOutcome::Unknown),
        (Fault::Exit, LineOutcome::Unknown),
        (Fault::ControlEof, LineOutcome::Done),
    ] {
        let (_, events, result) = exercise_boundary(
            false,
            text,
            None,
            Some((Exchange::Store, fault)),
            &mut vec![],
        );
        assert!(events.iter().any(|event| matches!(&event.body, EventBody::SafePlan(p) if p.role == name("main") && p.outcome == expected)), "{fault:?}");
        if matches!(fault, Fault::ControlEof | Fault::Exit) {
            assert!(result.tests.is_empty());
            assert_eq!(hbs_record::exit_code(&result), ExitCode::Errored);
        } else {
            assert_eq!(result.tests[0].verdict, hbs_schema::Verdict::Pass);
            assert_eq!(result.end_states[0].state, hbs_record::EndState::Confirmed);
        }

        let (interactive, selection) = super::arming::interactive_wait();
        for (mut engine, plan) in [
            (super::arming::engine_for(text), None),
            (interactive, Some(selection)),
        ] {
            let opened = super::arming::send(
                &mut engine,
                SafetyInput::SessionOpened {
                    now: Nanos(0),
                    session: super::arming::description(),
                },
            );
            assert!(opened.iter().any(|e| matches!(
                e,
                Effect::Safety(SafetyEffect::StorePlan { revision: 1, .. })
            )));
            let at = Nanos(0);
            let mut out = match fault {
                Fault::Exit => engine.handle(connection_loss(true, at)).unwrap(),
                Fault::ControlEof => super::arming::send(
                    &mut engine,
                    SafetyInput::ControlLost {
                        now: at,
                        reason: hbs_record::ControlLoss::Eof,
                    },
                ),
                _ => super::arming::send(
                    &mut engine,
                    SafetyInput::PlanStored {
                        now: at,
                        device: name("psu"),
                        revision: 1,
                        outcome: if matches!(fault, Fault::Reject) {
                            ExchangeOutcome::AdapterRejected { detail: detail() }
                        } else {
                            ExchangeOutcome::Unknown {
                                cause: UnknownCause::Deadline,
                                detail: detail(),
                            }
                        },
                    },
                ),
            };
            if matches!(fault, Fault::NoReply | Fault::Reject) {
                assert!(out.iter().any(
                    |e| matches!(e, Effect::Record(EventBody::SafePlan(p)) if p.outcome == expected)
                ));
                out = super::arming::send(
                    &mut engine,
                    SafetyInput::Arm {
                        now: at,
                        request: super::arming::request(),
                    },
                );
                assert!(out.iter().any(|e| matches!(e, Effect::Record(EventBody::Arm(a)) if a.state == ArmState::Refused && a.reason.as_ref().is_some_and(|d| d.kind == "safe_plan_unstored"))));
            } else {
                assert!(out.iter().any(|e| matches!(
                    e,
                    Effect::Record(EventBody::Fault(_) | EventBody::ControlLost(_))
                )));
            }
            assert!(
                !out.iter().any(|e| matches!(
                    e,
                    Effect::Call { .. } | Effect::Record(EventBody::Enter(_))
                ))
            );
            if let Some(plan) = plan {
                assert!(engine.select_bench_run(plan).is_err());
                assert!(engine.bench_idle_deadline().is_none());
            }
        }
    }
}

#[test]
fn interactive_run_faults_at_each_setup_body_cleanup_and_confirmation_check_the_next_arming() {
    let script = "uses supply main\n\nsetup\n  main.set voltage=12V limit=2A\nteardown\n  main.off\n\ntest Run\n  main.set voltage=12V limit=2A\n  main.on\n  expect main.voltage == 12V +- 0.1V\n";
    let mut problems = vec![];
    let (calls, _, _) = exercise_session(true, true, script, None, None, None, &mut problems);
    assert!(calls.len() >= 6);
    for (index, member) in calls.iter().enumerate() {
        if matches!(member.as_str(), "setpoint" | "voltage" | "output") {
            exercise_session(
                true,
                true,
                script,
                Some((index, Fault::OutOfLimit)),
                None,
                None,
                &mut problems,
            );
        }
        for fault in [
            Fault::Reject,
            Fault::NoReply,
            Fault::Exit,
            Fault::ControlEof,
            Fault::RecordFailed,
        ] {
            exercise_session(
                true,
                true,
                script,
                Some((index, fault)),
                None,
                None,
                &mut problems,
            );
        }
    }
    assert!(problems.is_empty(), "{problems:#?}");
}

#[test]
fn resumed_bench_read_crosses_refusal_loss_control_recording_and_out_of_range_without_replay() {
    let script = "uses supply main\n\ntest Debug\n  expect main.voltage == 12V +- 0.1V\n  main.set voltage=12V limit=2A\n";
    let mut problems = Vec::new();
    for resume in [
        DebugAction::Continue,
        DebugAction::StepIn,
        DebugAction::StepOver,
        DebugAction::StepOut,
    ] {
        for fault in [
            Fault::Reject,
            Fault::NoReply,
            Fault::Exit,
            Fault::ControlEof,
            Fault::RecordFailed,
            Fault::OutOfLimit,
        ] {
            let (calls, events, _) = exercise_session(
                true,
                true,
                script,
                Some((0, fault)),
                None,
                Some(resume.clone()),
                &mut problems,
            );
            assert_eq!(
                calls.iter().filter(|v| v.as_str() == "voltage").count(),
                1,
                "{resume:?}: {fault:?} {calls:?}"
            );
            assert!(
                !calls.iter().any(|v| v == "set"),
                "{resume:?}: {fault:?} {calls:?}"
            );
            assert!(events.iter().any(|e|matches!(&e.body,EventBody::Pause(p) if p.action==hbs_record::PauseAction::Resumed)));
        }
    }
    assert!(problems.is_empty(), "{problems:#?}");
}
