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
    LateReply,
    Exit,
    ControlEof,
    ReleaseEof(hbs_record::ReleaseScope),
    OutOfLimit,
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
pub(super) fn plan(
    text: &str,
    registry: &hbs_catalog::Registry,
    dut: &hbs_bench::DutProfile,
) -> hbs_plan::RunnablePlan {
    let document = hbs_text::TextDocument::parse(text.as_bytes()).unwrap();
    let parsed = hbs_script::parse(&document);
    let input = digest('c');
    let source = hbs_plan::SourceFile::new(&document, &parsed, &input);
    hbs_plan::build_run(&[hbs_plan::PlanInput {
        files: &[source],
        pack_groups: &[],
        registry,
        dut: Some(hbs_plan::DutInput {
            profile: dut,
            procedures: None,
        }),
        listed: &[],
    }])
    .into_runnable()
    .unwrap_or_else(|plan| panic!("{:?}", plan.diagnostics()))
}
fn exercise(
    text: &str,
    inject: Option<(usize, Fault)>,
    violations: &mut Vec<String>,
) -> (Vec<String>, Vec<Event>, hbs_record::RunResult) {
    let registry = hbs_catalog::fixtures::std_registry();
    let dut = hbs_bench::fixtures::dut_ecu_a();
    let plan = plan(text, &registry, &dut);
    let mut engine = Engine::new(
        plan,
        Arc::new(registry),
        Arc::new(dut),
        RunConfig {
            target: RunTarget::Simulated,
            session: SessionShape::SIMULATOR,
            call_deadline_ms: 1000,
        },
    )
    .unwrap();
    let opened = vec![OpenedRole {
        role: name("main"),
        channels: vec!["1".into()],
        ratings: Vec::new(),
        groups: Vec::new(),
    }];
    let mut queue: VecDeque<_> = engine
        .handle(Input::Started {
            now: Nanos(0),
            opened,
        })
        .unwrap()
        .into();
    let header = r::header(
        1,
        1,
        r::tool("gate".into(), "1".into()),
        "EXAMPLE_RUN".into(),
        "20260101T000000Z".into(),
        Source::Simulated,
        ClockName::Virtual,
        Vec::new(),
        r::dut_ref(name("ecu_a"), digest('d')),
        digest('a'),
        digest('b'),
        vec![r::input_ref(
            hbs_record::InputKind::Test,
            "gate.hbt".into(),
            digest('c'),
        )],
        vec![r::role_ref(
            name("main"),
            type_id("supply", 1),
            Source::Simulated,
        )],
        Vec::new(),
    );
    let mut bodies = vec![EventBody::Header(header)];
    let mut now = Nanos(0);
    let mut calls = Vec::new();
    let mut injected = false;
    let mut injected_position = None;
    let mut injected_step = None;
    let mut finished = false;
    for _ in 0..1000 {
        let Some(effect) = queue.pop_front() else {
            break;
        };
        let at = TimeSpan {
            start: now,
            end: now,
        };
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
                outcome: ExchangeOutcome::Done,
            },
            Effect::Safe { role } => Input::SafeResult {
                role,
                outcome: ExchangeOutcome::Done,
                channels: vec![SafeChannelResult {
                    channel: "1".into(),
                    commanded: Some(true),
                }],
                at,
            },
            Effect::WaitUntil { at } => {
                now = at;
                Input::TimeReached { now }
            }
            Effect::Safety(SafetyEffect::WakeAt { .. } | SafetyEffect::CancelSimulator { .. }) => {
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
                let mut reply = CallReply::Done {
                    values: values.clone(),
                };
                if let Some((selected, fault)) = inject
                    && selected == index
                {
                    injected = true;
                    let position = if matches!(fault, Fault::ReleaseEof(_)) {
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
                            queue.extend(
                                engine
                                    .handle(Input::PortLost {
                                        detail: detail(),
                                        now,
                                        outstanding: Outstanding::Written(UnknownCause::ReplyLost),
                                    })
                                    .unwrap(),
                            );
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
                        Fault::Reject => reply = CallReply::DeviceRejected { detail: detail() },
                        Fault::NoReply | Fault::LateReply => {
                            reply = CallReply::Unknown {
                                cause: UnknownCause::Deadline,
                                detail: detail(),
                            }
                        }
                        Fault::OutOfLimit => {
                            assert!(matches!(call.member.as_str(), "setpoint" | "voltage"));
                            values[0].value = Value::Quantity(volts(20, 0));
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
            other => panic!("unmodeled effect {other:?}"),
        };
        queue.extend(
            engine
                .handle(input)
                .unwrap_or_else(|error| panic!("{inject:?}, calls {calls:?}: {error:?}")),
        );
    }
    assert!(finished, "no finish: {inject:?}, calls {calls:?}");
    assert_eq!(injected, inject.is_some());
    bodies.push(EventBody::Tail);
    let events = bodies
        .into_iter()
        .enumerate()
        .map(|(n, body)| Event {
            n: n as u64,
            source: Source::Simulated,
            body,
        })
        .collect::<Vec<_>>();
    let folded = hbs_record::fold(&events)
        .unwrap_or_else(|error| panic!("{inject:?} {calls:?}: {error:?}\n{events:#?}"));
    assert_eq!(folded.end_states.len(), 1, "{inject:?}");
    assert_eq!(folded.end_states[0].role, name("main"));
    assert_eq!(folded.end_states[0].channel, "1");
    if inject.is_some() {
        let good = match injected_position.unwrap() {
            Position::Setup => {
                folded
                    .tests
                    .iter()
                    .all(|test| test.verdict == hbs_schema::Verdict::Error)
                    && !folded.tests.is_empty()
                    && matches!(
                        hbs_record::exit_code(&folded),
                        ExitCode::Errored | ExitCode::Unconfirmed
                    )
            }
            Position::Body if matches!(inject, Some((_, Fault::ControlEof))) => {
                folded
                    .tests
                    .iter()
                    .all(|test| test.verdict == hbs_schema::Verdict::Aborted)
                    && hbs_record::exit_code(&folded)
                        == if folded.end_states[0].state == hbs_record::EndState::Confirmed {
                            ExitCode::Errored
                        } else {
                            ExitCode::Unconfirmed
                        }
            }
            Position::Body => {
                folded
                    .tests
                    .iter()
                    .all(|test| test.verdict != hbs_schema::Verdict::Pass)
                    && hbs_record::exit_code(&folded) != ExitCode::Clean
            }
            Position::Cleanup => {
                folded
                    .tests
                    .iter()
                    .all(|test| test.verdict == hbs_schema::Verdict::Pass)
                    && folded
                        .cleanup_failures
                        .iter()
                        .any(|failure| failure.step == injected_step && !failure.kind.is_empty())
                    && (folded.tests.iter().any(|test| test.cleanup_failed)
                        || folded.files.iter().any(|file| file.cleanup_failed))
            }
            Position::Safety if matches!(inject, Some((_, Fault::ControlEof))) => folded
                .tests
                .iter()
                .all(|test| test.verdict == hbs_schema::Verdict::Pass),
            Position::Safety => {
                folded
                    .tests
                    .iter()
                    .all(|test| test.verdict == hbs_schema::Verdict::Pass)
                    && folded.end_states[0].state != hbs_record::EndState::Confirmed
                    && hbs_record::exit_code(&folded) == ExitCode::Unconfirmed
            }
        };
        if !good {
            violations.push(format!(
                "{inject:?} {injected_position:?}; calls={calls:?}; result={folded:?}"
            ));
        }
    } else {
        assert_eq!(hbs_record::exit_code(&folded), ExitCode::Clean);
    }
    if let Some((_, Fault::ReleaseEof(expected))) = inject {
        assert!(events.iter().any(|event| matches!(&event.body, EventBody::ControlLost(loss) if loss.engine_release == Some(expected))));
    }
    (calls, events, folded)
}

#[test]
fn every_generated_call_position_crosses_reply_faults_loss_and_control_eof() {
    let mut violations = Vec::new();
    for layout in 0..3 {
        for repetitions in 1..=3 {
            let body = "main.set voltage=12V limit=2A\nmain.on\nexpect main.voltage == 12V +- 0.1V\nwait 1ms\nmain.off\n";
            let mut text = "uses supply main\n\nsetup\n  main.set voltage=12V limit=2A\nteardown\n  main.off\n  main.off\n\n".to_owned();
            if layout == 2 {
                text.push_str("group cycle\n  param psu supply\n");
                for line in body.replace("main.", "psu.").lines() {
                    text.push_str(&format!("  {line}\n"));
                }
            }
            text.push_str("\ntest Boundaries\n  setup\n    main.set voltage=12V limit=2A\n");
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
                } else {
                    for line in body.lines() {
                        text.push_str(&format!("      {line}\n"));
                    }
                }
            }
            text.push_str("  teardown\n    main.off\n    main.off\n");
            let (calls, _, _) = exercise(&text, None, &mut violations);
            for (index, member) in calls.iter().enumerate() {
                for fault in [
                    Fault::Reject,
                    Fault::NoReply,
                    Fault::LateReply,
                    Fault::Exit,
                    Fault::ControlEof,
                ] {
                    exercise(&text, Some((index, fault)), &mut violations);
                }
                if matches!(member.as_str(), "setpoint" | "voltage") {
                    exercise(&text, Some((index, Fault::OutOfLimit)), &mut violations);
                }
            }
        }
    }
    assert!(
        violations.is_empty(),
        "faults folded to pass: {violations:#?}"
    );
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
            assert!(lines.is_empty());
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
    let (normal, _, _) = exercise(text, None, &mut violations);
    let index = normal.iter().position(|member| member == "off").unwrap();
    for (fault, cause) in [(Fault::ControlEof, "eof"), (Fault::Reject, "gate_fault")] {
        let (_, events, result) = exercise(text, Some((index, fault)), &mut violations);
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
        assert_eq!(hbs_record::exit_code(&result), ExitCode::Clean);
    }
    assert!(violations.is_empty(), "{violations:?}");
}
