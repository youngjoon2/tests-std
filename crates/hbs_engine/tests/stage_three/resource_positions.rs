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
    let registry = hbs_catalog::fixtures::std_registry();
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
                role,
                outcome: ExchangeOutcome::Done,
                channels: vec![],
                at,
            },
            Effect::Safety(SafetyEffect::Safe { device, .. }) => {
                Input::Safety(Box::new(SafetyInput::Safed {
                    device,
                    outcome: ExchangeOutcome::Done,
                    channels: vec![],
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
                    at,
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
                if matches!(failure, Failure::Eof | Failure::Record) {
                    assert_eq!(end, RunEnd::Interrupted);
                }
                return records;
            }
            other => panic!("unexpected capture effect: {other:?}"),
        };
        queue.extend(
            engine
                .handle(input)
                .unwrap_or_else(|e| panic!("capture {position:?} / {failure:?}: {e:?}")),
        );
    }
    panic!("unfinished capture")
}

#[test]
fn capture_start_stop_and_attach_cross_only_their_real_failure_boundaries() {
    for rehearsal in [false, true] {
        for op in [ResourceOp::Start, ResourceOp::Stop, ResourceOp::Attach] {
            for failure in [Failure::Eof, Failure::Record] {
                let lines = exercise(rehearsal, op, failure);
                if failure == Failure::Eof {
                    assert!(lines.iter().any(|line| matches!(line, EventBody::ControlLost(l) if l.reason == ControlLoss::Eof)));
                } else {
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
            if failure == Failure::Lost {
                assert!(lines.iter().any(|line| matches!(line, EventBody::Fault(f) if f.kind == hbs_record::FaultKind::PortLost)));
            } else {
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
