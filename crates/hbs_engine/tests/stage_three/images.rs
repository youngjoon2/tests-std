//! Image intentions are distinct from power intentions, even after confirmed safing.

use super::arming::{description, field, send};
use hbs_engine::*;
use hbs_record::{ArmState, EventBody};
use hbs_schema::fixtures::{digest, name};
use hbs_schema::{AddressRange, Detail, Nanos, Origin, TimeSpan, Value};
use std::collections::VecDeque;
use std::sync::Arc;

fn point() -> TimeSpan {
    TimeSpan {
        start: Nanos(0),
        end: Nanos(0),
    }
}
fn failure() -> Detail {
    Detail {
        kind: "fixture_image_unknown".to_owned(),
        text: None,
    }
}
fn input(engine: &mut Engine, input: Input) -> Vec<Effect> {
    match engine.handle(input) {
        Ok(out) => out,
        Err(error) => panic!("input: {error:?}"),
    }
}

fn opened() -> (Engine, Vec<Effect>) {
    let registry = hbs_catalog::fixtures::std_registry_declared();
    let mut dut = hbs_bench::fixtures::dut_ecu_a();
    match dut
        .roles
        .iter_mut()
        .find(|role| role.name == name("probe"))
        .and_then(|role| role.safe.as_mut())
    {
        Some(safe) => safe.value = name("halt"),
        None => panic!("no probe safe position"),
    }
    let plan = crate::stage_two::runnable(
        &["uses debugger probe\n\ntest Flash\n  probe.load image=$dut.image.app\n"],
        &registry,
        &dut,
    )
    .with_images(vec![hbs_plan::ImageFact {
        name: name("app"),
        state: hbs_plan::ImageState::Present {
            digest: digest('a'),
            segments: vec![AddressRange {
                first: 0x0800_0000,
                last: 0x0800_0fff,
            }],
        },
    }]);
    let mut engine = match Engine::new(
        plan,
        Arc::new(registry),
        Arc::new(dut),
        fixtures::rehearsal_config(1000),
    ) {
        Ok(engine) => engine,
        Err(error) => panic!("engine: {error:?}"),
    };
    let mut session = description();
    session.devices[0].name = name("probe_device");
    session.devices[0].roles[0].role = name("probe");
    session.devices[0].roles[0].groups = vec![name("flash")];
    session.devices[0].declared_groups = vec![name("flash")];
    let opened = session.devices[0].roles.clone();
    send(
        &mut engine,
        SafetyInput::SessionOpened {
            now: Nanos(0),
            session,
        },
    );
    send(
        &mut engine,
        SafetyInput::PlanStored {
            now: Nanos(0),
            device: name("probe_device"),
            revision: 1,
            outcome: ExchangeOutcome::Done,
        },
    );
    let out = send(
        &mut engine,
        SafetyInput::Arm {
            now: Nanos(0),
            request: ArmRequest {
                human_requested: true,
                permit: None,
                fingerprint: digest('a'),
                utc_seconds: 100,
                approve_unreadable_protection: Vec::new(),
                approve_unverified_safety: Vec::new(),
            },
        },
    );
    assert!(
        out.iter().any(
            |e| matches!(e, Effect::Record(EventBody::Arm(arm)) if arm.state == ArmState::Armed)
        )
    );
    let out = input(
        &mut engine,
        Input::Started {
            now: Nanos(0),
            opened,
        },
    );
    (engine, out)
}

/// J1/J2: catches image writes before both durable intentions, deleting interrupted image
/// state during power settlement, or treating an image-intent failure as authorization.
#[test]
fn image_completion_alone_clears_image_intent_and_failed_intent_blocks_load() {
    for case in ["completed", "unknown", "intent_failed"] {
        let (mut engine, out) = opened();
        let mut pending = VecDeque::from(out);
        let mut changes = Vec::new();
        let mut loaded = false;
        let mut finished = false;
        for _ in 0..160 {
            let Some(effect) = pending.pop_front() else {
                break;
            };
            let reply = match effect {
                Effect::Record(_) => None,
                Effect::Safety(SafetyEffect::WakeAt { .. }) => None,
                Effect::Safety(SafetyEffect::StorePlan {
                    device, revision, ..
                }) => Some(Input::Safety(Box::new(SafetyInput::PlanStored {
                    now: Nanos(0),
                    device,
                    revision,
                    outcome: ExchangeOutcome::Done,
                }))),
                Effect::Safety(SafetyEffect::Journal { serial, change, .. }) => {
                    let fails = case == "intent_failed"
                        && change == JournalChange::Intend(JournalIntent::ImageChange);
                    changes.push(change);
                    Some(Input::Safety(Box::new(SafetyInput::JournalResult {
                        serial,
                        now: Nanos(0),
                        result: if fails { Err(failure()) } else { Ok(()) },
                    })))
                }
                Effect::Call { call, .. } => {
                    let call = call.into_parts();
                    let reply = match call.member.as_str() {
                        "read32" => {
                            let mut value = field("read32", Value::Int(0xEC0A_0001));
                            value.origin = Origin::Measured;
                            CallReply::Done {
                                values: vec![value],
                            }
                        }
                        "load" => {
                            assert!(matches!(
                                changes.as_slice(),
                                [
                                    JournalChange::Intend(JournalIntent::Energize(_)),
                                    JournalChange::Intend(JournalIntent::ImageChange)
                                ]
                            ));
                            loaded = true;
                            if case == "unknown" {
                                CallReply::Unknown {
                                    cause: UnknownCause::AdapterSaidUnknown,
                                    detail: failure(),
                                }
                            } else {
                                CallReply::Done { values: Vec::new() }
                            }
                        }
                        "state" => {
                            let mut value = field("state", Value::Word(name("halted")));
                            value.origin = Origin::Measured;
                            CallReply::Done {
                                values: vec![value],
                            }
                        }
                        other => panic!("unexpected call: {other}"),
                    };
                    Some(Input::Reply {
                        serial: call.serial,
                        reply,
                        at: point(),
                    })
                }
                Effect::Safety(SafetyEffect::Safe { device, .. }) => {
                    Some(Input::Safety(Box::new(SafetyInput::Safed {
                        device,
                        outcome: ExchangeOutcome::Done,
                        channels: vec![SessionSafeResult {
                            endpoint: "out".into(),
                            channel: "1".to_owned(),
                            commanded: Some(true),
                            reason: None,
                        }],
                        at: point(),
                    })))
                }
                Effect::Finished(_) => {
                    finished = true;
                    None
                }
                other => panic!("unexpected effect: {other:?}"),
            };
            if let Some(reply) = reply {
                pending.extend(input(&mut engine, reply));
            }
        }
        assert!(finished && pending.is_empty(), "{case}: {changes:?}");
        assert_eq!(loaded, case != "intent_failed");
        assert_eq!(
            changes.contains(&JournalChange::ImageCompleted),
            case == "completed"
        );
        assert!(
            changes.contains(&JournalChange::Settle(JournalSettlement::Confirmed)),
            "{case}: {changes:?}"
        );
        assert_eq!(
            changes
                .iter()
                .filter(|change| matches!(
                    change,
                    JournalChange::Intend(JournalIntent::Energize(_))
                ))
                .count(),
            1
        );
    }
}
