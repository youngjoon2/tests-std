//! Gate G1. Stop and attach write record facts. Only starting the capture contacts a device.
use super::arming::{description, request, send};
use hbs_engine::*;
use hbs_record::{ArmState, ControlLoss, EventBody, LineOutcome, ResourceOp, ResourceOutcome};
use hbs_schema::{Detail, Nanos, TimeSpan, fixtures::name};
use std::{collections::VecDeque, sync::Arc};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Failure {
    Rejected,
    Deadline,
    Lost,
    Eof,
    Record,
}

fn exercise(rehearsal: bool, position: ResourceOp, failure: Failure) -> Vec<EventBody> {
    let registry = hbs_catalog::fixtures::std_registry_declared();
    let dut = hbs_bench::fixtures::dut_ecu_a();
    let text = "uses console uart\n\ntest Capture\n  start uart.capture as log\n  wait 10ms\n  stop log\n  wait 10ms\n  attach log\n  wait 10ms\n";
    let plan = crate::stage_two::runnable(&[text], &registry, &dut);
    let config = if rehearsal {
        fixtures::rehearsal_config(1000)
    } else {
        crate::harness::config()
    };
    let mut engine = Engine::new(plan, Arc::new(registry), Arc::new(dut), config)
        .unwrap_or_else(|e| panic!("capture {position:?} / {failure:?}: {e:?}"));
    let now = Nanos(0);
    let mut session = description();
    let device = &mut session.devices[0];
    device.name = name("serial_fixture");
    device.declared_groups.clear();
    let opened = vec![OpenedRole {
        endpoint: "out".into(),
        role: name("uart"),
        channels: vec!["twin".into()],
        ratings: vec![],
        groups: vec![],
    }];
    device.roles = opened.clone();
    if rehearsal {
        let opening = send(&mut engine, SafetyInput::SessionOpened { now, session });
        assert!(
            opening
                .iter()
                .any(|e| matches!(e, Effect::Safety(SafetyEffect::StorePlan { .. })))
        );
        send(
            &mut engine,
            SafetyInput::PlanStored {
                now,
                device: name("serial_fixture"),
                revision: 1,
                outcome: ExchangeOutcome::Done,
            },
        );
        let arming = send(
            &mut engine,
            SafetyInput::Arm {
                now,
                request: request(),
            },
        );
        assert!(
            arming.iter().any(
                |e| matches!(e, Effect::Record(EventBody::Arm(a)) if a.state == ArmState::Armed)
            ),
            "{arming:?}"
        );
    }
    let mut queue: VecDeque<_> = engine
        .handle(Input::Started { now, opened })
        .unwrap_or_else(|e| panic!("capture {position:?} / {failure:?}: {e:?}"))
        .into();
    let mut now = now;
    let mut records = Vec::new();
    let mut injected = false;
    let mut overdue_subscription = None;
    let mut rejected_late_reply = false;
    let mut wake = None;
    let cause = || Detail {
        kind: "capture_fault".into(),
        text: None,
    };
    for _ in 0..100 {
        let Some(effect) = queue.pop_front() else {
            now = wake.take().unwrap_or_else(|| {
                panic!("no next capture effect: {rehearsal} {position:?} {failure:?}")
            });
            queue.extend(send(&mut engine, SafetyInput::Wake { now }));
            continue;
        };
        let at = TimeSpan {
            start: now,
            end: now,
        };
        let input = match effect {
            Effect::StoreSafePlan { role, revision, .. } => Input::SafePlanResult {
                role,
                revision,
                outcome: ExchangeOutcome::Done,
            },
            Effect::Safety(SafetyEffect::WakeAt { at }) => {
                if at > now {
                    wake = Some(at);
                }
                continue;
            }
            Effect::Safety(SafetyEffect::Cancel { .. } | SafetyEffect::CancelSimulator { .. }) => {
                continue;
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
                    outcome: ExchangeOutcome::NotSent { detail: cause() },
                    devices: vec![],
                }))
            }
            Effect::Safe { role } => Input::SafeResult {
                sessions: Vec::new(),
                role,
                outcome: ExchangeOutcome::Done,
                channels: vec![SafeChannelResult {
                    channel: "twin".into(),
                    commanded: Some(true),
                }],
                at,
            },
            Effect::Safety(SafetyEffect::Safe { device, .. }) => {
                Input::Safety(Box::new(SafetyInput::Safed {
                    device,
                    outcome: ExchangeOutcome::Done,
                    channels: vec![SessionSafeResult {
                        endpoint: "out".into(),
                        channel: "twin".into(),
                        commanded: Some(true),
                        reason: None,
                    }],
                    at,
                }))
            }
            Effect::Safety(SafetyEffect::Journal { serial, .. }) => {
                Input::Safety(Box::new(SafetyInput::JournalResult {
                    now,
                    serial,
                    result: Ok(()),
                }))
            }
            Effect::Call { call, .. } => {
                let call = call.into_parts();
                assert_eq!(call.cause, CallCause::SafeConfirm);
                assert_eq!(call.member, name("state"));
                let state = Observed {
                    name: name("state"),
                    value: hbs_schema::Value::Word(name("closed")),
                    origin: hbs_schema::Origin::SetpointReadback,
                    t: hbs_schema::TimeInterval {
                        earliest: Some(now),
                        latest: now,
                    },
                    clock: if rehearsal {
                        hbs_schema::ClockName::Engine
                    } else {
                        hbs_schema::ClockName::Virtual
                    },
                };
                Input::Reply {
                    serial: call.serial,
                    reply: CallReply::Done {
                        values: vec![state],
                    },
                    at,
                }
            }
            Effect::Subscribe { stream, .. } => {
                let sent = now;
                if position == ResourceOp::Start && failure == Failure::Deadline {
                    now = Nanos(sent.0 + config.call_deadline_ms * 1_000_000);
                    overdue_subscription = Some((stream, sent));
                }
                let outcome = if position == ResourceOp::Start && failure != Failure::Record {
                    injected = true;
                    match failure {
                        Failure::Rejected => ExchangeOutcome::AdapterRejected { detail: cause() },
                        Failure::Deadline => ExchangeOutcome::Unknown {
                            cause: UnknownCause::Deadline,
                            detail: cause(),
                        },
                        Failure::Lost => {
                            queue.extend(
                                engine
                                    .handle(super::positions::connection_loss(rehearsal, now))
                                    .unwrap_or_else(|e| {
                                        panic!("capture {position:?} / {failure:?}: {e:?}")
                                    }),
                            );
                            continue;
                        }
                        Failure::Eof => {
                            queue.extend(send(
                                &mut engine,
                                SafetyInput::ControlLost {
                                    now,
                                    reason: ControlLoss::Eof,
                                },
                            ));
                            ExchangeOutcome::Done
                        }
                        Failure::Record => unreachable!(),
                    }
                } else {
                    ExchangeOutcome::Done
                };
                Input::Subscribed {
                    stream,
                    outcome,
                    at: TimeSpan {
                        start: sent,
                        end: now,
                    },
                }
            }
            Effect::Record(body) => {
                if !injected && matches!(&body, EventBody::Resource(r) if r.op == position) {
                    injected = true;
                    assert!(matches!(failure, Failure::Eof | Failure::Record));
                    let input = if failure == Failure::Record {
                        SafetyInput::RecordFailed {
                            now,
                            detail: cause(),
                        }
                    } else {
                        records.push(body);
                        SafetyInput::ControlLost {
                            now,
                            reason: ControlLoss::Eof,
                        }
                    };
                    // The next requested exchange has not been sent. Here it is the
                    // wait immediately following this resource line.
                    assert!(queue.iter().all(|e| matches!(
                        e,
                        Effect::WaitUntil { .. } | Effect::Safety(SafetyEffect::WakeAt { .. })
                    )));
                    queue.clear();
                    queue.extend(send(&mut engine, input));
                } else {
                    assert!(
                        !(injected && failure == Failure::Record),
                        "record after write failure"
                    );
                    records.push(body);
                }
                continue;
            }
            Effect::WaitUntil { at } => {
                now = at;
                Input::TimeReached { now }
            }
            Effect::Finished(end) => {
                assert!(injected);
                if position == ResourceOp::Start && failure == Failure::Deadline {
                    assert!(
                        rejected_late_reply,
                        "no later exchange checked the late capture response"
                    );
                }
                if matches!(failure, Failure::Eof | Failure::Record) {
                    assert_eq!(end, RunEnd::Interrupted);
                }
                return records;
            }
            other => panic!("unexpected capture effect: {other:?}"),
        };
        let next_exchange = matches!(&input, Input::Reply { .. } | Input::SafeResult { .. })
            || matches!(&input, Input::Safety(fact) if matches!(&**fact, SafetyInput::Safed { .. }));
        if next_exchange && let Some((stream, sent)) = overdue_subscription.take() {
            let late = Input::Subscribed {
                stream,
                outcome: ExchangeOutcome::Done,
                at: TimeSpan {
                    start: sent,
                    end: now,
                },
            };
            assert!(matches!(
                engine.handle(late),
                Err(EngineError::UnexpectedInput { .. })
            ));
            rejected_late_reply = true;
        }
        queue.extend(
            engine
                .handle(input)
                .unwrap_or_else(|e| panic!("capture {position:?} / {failure:?}: {e:?}")),
        );
    }
    panic!("unfinished capture")
}

fn fold_capture(lines: &[EventBody], rehearsal: bool, complete: bool) -> hbs_record::RunResult {
    use hbs_record::fixtures as r;
    use hbs_schema::{
        ClockName, Source,
        fixtures::{digest, type_id},
    };
    let mut head = r::header(
        1,
        1,
        r::tool("gate".into(), "1".into()),
        "CAPTURE".into(),
        "20260101T000000Z".into(),
        Source::Simulated,
        if rehearsal {
            ClockName::Engine
        } else {
            ClockName::Virtual
        },
        vec![],
        r::dut_ref(name("ecu_a"), digest('d')),
        digest('a'),
        digest('b'),
        vec![r::input_ref(
            hbs_record::InputKind::Test,
            "capture.hbt".into(),
            digest('c'),
        )],
        vec![r::role_ref(
            name("uart"),
            type_id("console", 1),
            Source::Simulated,
        )],
        vec![],
    );
    if rehearsal {
        head.arming = Some(Box::new(hbs_record::ArmingHeader {
            rehearsal: true,
            permit: None,
            fingerprint: digest('a'),
            jobs: vec![],
        }));
    }
    let events = std::iter::once(EventBody::Header(head))
        .chain(lines.iter().cloned())
        .chain(complete.then_some(EventBody::Tail))
        .enumerate()
        .map(|(n, body)| hbs_record::Event {
            n: n as u64,
            source: Source::Simulated,
            body,
            redacted: None,
        })
        .collect::<Vec<_>>();
    hbs_record::fold(&events).unwrap_or_else(|e| panic!("capture fold: {e:?}"))
}

#[test]
fn capture_start_stop_and_attach_cross_only_their_real_failure_boundaries() {
    for rehearsal in [false, true] {
        for op in [ResourceOp::Start, ResourceOp::Stop, ResourceOp::Attach] {
            for failure in [Failure::Eof, Failure::Record] {
                let lines = exercise(rehearsal, op, failure);
                let folded = fold_capture(&lines, rehearsal, failure != Failure::Record);
                assert_eq!(folded.tests.len(), 1);
                if failure == Failure::Eof {
                    assert!(folded.complete);
                    assert_eq!(folded.tests[0].verdict, hbs_schema::Verdict::Aborted);
                    assert_eq!(
                        hbs_record::exit_code(&folded),
                        hbs_record::ExitCode::Errored
                    );
                    assert!(lines.iter().any(|line| matches!(line, EventBody::ControlLost(l) if l.reason == ControlLoss::Eof)));
                } else {
                    assert!(!folded.complete);
                    assert_eq!(folded.tests[0].verdict, hbs_schema::Verdict::Error);
                    assert_eq!(
                        hbs_record::exit_code(&folded),
                        hbs_record::ExitCode::Unconfirmed
                    );
                    assert!(
                        !lines
                            .iter()
                            .any(|line| matches!(line, EventBody::Resource(r) if r.op == op))
                    );
                }
            }
        }
        for failure in [Failure::Rejected, Failure::Deadline, Failure::Lost] {
            let lines = exercise(rehearsal, ResourceOp::Start, failure);
            let folded = fold_capture(&lines, rehearsal, true);
            assert!(folded.complete);
            assert_eq!(folded.tests.len(), 1);
            if failure == Failure::Lost {
                assert_eq!(folded.tests[0].verdict, hbs_schema::Verdict::Error);
                assert_eq!(
                    hbs_record::exit_code(&folded),
                    if rehearsal {
                        hbs_record::ExitCode::Unconfirmed
                    } else {
                        hbs_record::ExitCode::Errored
                    }
                );
                let sub = lines
                    .iter()
                    .position(|line| {
                        matches!(line, EventBody::Subscribe(s)
                    if s.outcome == LineOutcome::Unknown && s.t.is_some()
                        && s.detail.as_ref().is_some_and(|d| d.kind == "reply_lost" && d.text.is_none()))
                    })
                    .unwrap();
                let fault = lines
                    .iter()
                    .position(|line| {
                        matches!(line, EventBody::Fault(f)
                    if f.kind == hbs_record::FaultKind::PortLost
                        && f.detail.as_ref().is_some_and(|d| d.kind == "gate_fault"))
                    })
                    .unwrap();
                let leave = lines.iter().position(|line| matches!(line, EventBody::Leave(l)
                    if l.scope == hbs_record::ScopeKind::Test && l.flow == hbs_record::Flow::PortLost)).unwrap();
                assert!(sub < fault && fault < leave, "{rehearsal}: {lines:#?}");
                assert_eq!(folded.tests[0].checks, 0);
                assert!(
                    !lines
                        .iter()
                        .any(|line| matches!(line, EventBody::Resource(r)
                    if r.op == ResourceOp::Start))
                );
            } else {
                // No check occurs in this body. The failing capture start itself gives the verdict.
                assert_eq!(folded.tests[0].checks, 0);
                assert_eq!(folded.tests[0].verdict, hbs_schema::Verdict::Error);
                assert_eq!(
                    hbs_record::exit_code(&folded),
                    hbs_record::ExitCode::Errored
                );
                let expected = if failure == Failure::Rejected {
                    LineOutcome::AdapterRejected
                } else {
                    LineOutcome::Unknown
                };
                assert!(
                    lines.iter().any(
                        |line| matches!(line, EventBody::Subscribe(s) if s.outcome == expected)
                    )
                );
                assert!(lines.iter().any(|line| matches!(line, EventBody::Resource(r) if r.op == ResourceOp::Start && r.outcome == ResourceOutcome::Failed)));
            }
        }
    }
}
