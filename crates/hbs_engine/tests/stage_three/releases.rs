//! A declared release has no implicit safe predicate. Its completion is only a command.

use super::arming::{description, send};
use hbs_bench::fixtures::dut_ecu_a;
use hbs_catalog::{Registry, SafeDecl};
use hbs_engine::*;
use hbs_record::{ActionOutcome, EndState, EventBody};
use hbs_schema::fixtures::{digest, name};
use hbs_schema::{Detail, Nanos, TimeSpan};
use std::sync::Arc;

fn registry() -> Registry {
    let product = hbs_catalog::fixtures::std_registry_declared();
    let mut types = product.types().to_vec();
    let supply = match types
        .iter_mut()
        .find(|kind| kind.id.name.as_str() == "supply")
    {
        Some(kind) => kind,
        None => panic!("no supply"),
    };
    supply.safe = SafeDecl::None;
    let on = match supply.verbs.iter_mut().find(|verb| verb.name == name("on")) {
        Some(verb) => verb,
        None => panic!("no on"),
    };
    on.pair = None;
    on.released_by = Some(name("off"));
    on.requires_fresh.clear();
    on.timing = Some(hbs_catalog::Timing::Uninterruptible);
    match Registry::new(types, product.units().clone()) {
        Ok(registry) => registry,
        Err(error) => panic!("registry: {error:?}"),
    }
}

fn input(engine: &mut Engine, input: Input) -> Vec<Effect> {
    match engine.handle(input) {
        Ok(out) => out,
        Err(error) => panic!("input: {error:?}"),
    }
}

fn point() -> TimeSpan {
    TimeSpan {
        start: Nanos(0),
        end: Nanos(0),
    }
}

fn opened(text: &str, rehearsal: bool) -> (Engine, Vec<Effect>) {
    let registry = registry();
    let dut = dut_ecu_a();
    let plan = crate::stage_two::runnable(&[text], &registry, &dut);
    let config = if rehearsal {
        fixtures::rehearsal_config(1000)
    } else {
        crate::harness::config()
    };
    let mut engine = match Engine::new(plan, Arc::new(registry), Arc::new(dut), config) {
        Ok(engine) => engine,
        Err(error) => panic!("engine: {error:?}"),
    };
    let mut session = description();
    // No protection capabilities are claimed; this test isolates release-plan durability.
    session.devices[0].declared_groups.clear();
    session.devices[0].roles[0].groups.clear();
    let roles = session.devices[0].roles.clone();
    if rehearsal {
        let out = send(
            &mut engine,
            SafetyInput::SessionOpened {
                now: Nanos(0),
                session,
            },
        );
        assert!(out.iter().any(|e| matches!(e, Effect::Safety(SafetyEffect::StorePlan { entries, .. }) if entries.is_empty())));
        send(
            &mut engine,
            SafetyInput::PlanStored {
                now: Nanos(0),
                device: name("psu"),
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
        assert!(out.iter().any(|e| matches!(e, Effect::Record(EventBody::Arm(arm)) if arm.state == hbs_record::ArmState::Armed)), "{out:?}");
    }
    let out = input(
        &mut engine,
        Input::Started {
            now: Nanos(0),
            opened: roles,
        },
    );
    if rehearsal {
        (engine, out)
    } else {
        assert!(
            out.iter()
                .any(|e| matches!(e, Effect::StoreSafePlan { entries, .. } if entries.is_empty()))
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
}

/// L4/L5/J2: catches removing a release before it completes, skipping its changed plan,
/// releasing a file-owned resource at test exit, or reporting a command as confirmed.
#[test]
fn declared_release_is_stored_before_on_and_kept_until_a_successful_release() {
    for rehearsal in [false, true] {
        for file_owned in [false, true] {
            for fail_release in [false, true] {
                let text = if file_owned {
                    "uses supply main\n\nsetup\n  main.on\n\ntest Held\n  wait 0ms\n"
                } else {
                    "uses supply main\n\ntest Held\n  step Nested\n    main.on\n"
                };
                let (mut engine, out) = opened(text, rehearsal);
                let mut pending = std::collections::VecDeque::from(out);
                let mut lines = Vec::new();
                let mut revisions = Vec::new();
                let mut calls = Vec::new();
                let mut settled = false;
                let mut safed = false;
                let mut finished = false;
                for _ in 0..160 {
                    let Some(effect) = pending.pop_front() else {
                        break;
                    };
                    let reply = match effect {
                        Effect::Record(body) => {
                            lines.push(body);
                            None
                        }
                        Effect::StoreSafePlan {
                            role,
                            revision,
                            entries,
                        } => {
                            revisions.push((
                                revision,
                                entries.into_iter().map(|e| e.target).collect::<Vec<_>>(),
                            ));
                            Some(Input::SafePlanResult {
                                role,
                                revision,
                                outcome: ExchangeOutcome::Done,
                            })
                        }
                        Effect::Safety(SafetyEffect::StorePlan {
                            device,
                            revision,
                            entries,
                        }) => {
                            revisions.push((
                                revision,
                                entries.into_iter().map(|e| e.target).collect::<Vec<_>>(),
                            ));
                            Some(Input::Safety(Box::new(SafetyInput::PlanStored {
                                now: Nanos(0),
                                device,
                                revision,
                                outcome: ExchangeOutcome::Done,
                            })))
                        }
                        Effect::Safety(SafetyEffect::Journal { serial, change, .. }) => {
                            if change == JournalChange::Settle(JournalSettlement::Commanded) {
                                settled = true;
                            }
                            Some(Input::Safety(Box::new(SafetyInput::JournalResult {
                                serial,
                                now: Nanos(0),
                                result: Ok(()),
                            })))
                        }
                        Effect::Call { call, .. } => {
                            let call = call.into_parts();
                            if call.member == name("on") {
                                assert!(revisions.iter().any(|(revision, entries)| *revision == 2
                                    && entries.len() == 1
                                    && entries[0] == name("off")));
                            }
                            let fails = call.member == name("off") && fail_release;
                            calls.push(call.member);
                            Some(Input::Reply {
                                serial: call.serial,
                                reply: if fails {
                                    CallReply::Failed {
                                        detail: Detail {
                                            kind: "fixture_release_failed".to_owned(),
                                            text: None,
                                        },
                                    }
                                } else {
                                    CallReply::Done { values: Vec::new() }
                                },
                                at: point(),
                            })
                        }
                        Effect::Safe { role } => {
                            safed = true;
                            Some(Input::SafeResult {
                                sessions: Vec::new(),
                                role,
                                outcome: ExchangeOutcome::Done,
                                channels: vec![SafeChannelResult {
                                    channel: "1".to_owned(),
                                    commanded: Some(true),
                                }],
                                at: point(),
                            })
                        }
                        Effect::Safety(SafetyEffect::Safe { device, .. }) => {
                            safed = true;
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
                        Effect::WaitUntil { at } => Some(Input::TimeReached { now: at }),
                        Effect::Finished(_) => {
                            finished = true;
                            None
                        }
                        Effect::Safety(SafetyEffect::WakeAt { .. }) => None,
                        other => panic!("unexpected effect: {other:?}"),
                    };
                    if let Some(reply) = reply {
                        pending.extend(input(&mut engine, reply));
                    }
                }
                assert!(finished && pending.is_empty(), "{lines:?}");
                assert_eq!(calls, vec![name("on"), name("off")]);
                let release_index = lines
                    .iter()
                    .position(
                        |line| matches!(line, EventBody::Action(action) if action.engine_release),
                    )
                    .unwrap();
                let test_leave = lines.iter().position(|line| matches!(line, EventBody::Leave(leave) if leave.scope == hbs_record::ScopeKind::Test)).unwrap();
                assert_eq!(release_index > test_leave, file_owned);
                assert!(
                    matches!(&lines[release_index], EventBody::Action(action) if matches!(action.outcome, ActionOutcome::Issued(hbs_record::LineOutcome::Failed)) == fail_release)
                );
                assert_eq!(safed, fail_release);
                assert_eq!(settled, rehearsal);
                assert!(lines.iter().any(|line| matches!(line, EventBody::EndState(end) if end.state == EndState::Commanded)));
                assert!(!lines.iter().any(|line| matches!(line, EventBody::EndState(end) if end.state == EndState::Confirmed)));
                assert_eq!(
                    revisions.iter().any(|(_, entries)| entries.is_empty()),
                    !fail_release
                );
            }
        }
    }
}

/// L5: catches using the old empty plan after failure to store the new released_by target.
#[test]
fn a_failed_new_release_plan_never_releases_the_energize_call() {
    for rehearsal in [false, true] {
        let (mut engine, out) = opened("uses supply main\n\ntest Held\n  main.on\n", rehearsal);
        assert!(!out.iter().any(|e| matches!(e, Effect::Call { .. })));
        let refusal = ExchangeOutcome::NotSent {
            detail: Detail {
                kind: "fixture_plan_failed".to_owned(),
                text: None,
            },
        };
        let out = if rehearsal {
            assert!(out.iter().any(|e| matches!(e, Effect::Safety(SafetyEffect::StorePlan { revision: 2, entries, .. }) if entries[0].grace_ms == 1000)));
            send(
                &mut engine,
                SafetyInput::PlanStored {
                    now: Nanos(0),
                    device: name("psu"),
                    revision: 2,
                    outcome: refusal,
                },
            )
        } else {
            input(
                &mut engine,
                Input::SafePlanResult {
                    role: name("main"),
                    revision: 2,
                    outcome: refusal,
                },
            )
        };
        assert!(!out.iter().any(|e| matches!(
            e,
            Effect::Call { .. } | Effect::Safety(SafetyEffect::Journal { .. })
        )));
        assert!(out.iter().any(|e| matches!(e, Effect::Record(EventBody::SafePlan(plan)) if plan.revision == 2 && plan.outcome == hbs_record::LineOutcome::NotSent)));
        assert!(out.iter().any(|e| matches!(
            e,
            Effect::Safe { .. } | Effect::Safety(SafetyEffect::EndAdapter { .. })
        )));
    }
}

/// K12: a previously representable plan becomes too large only when the
/// uninterruptible action's grace is added. The normal input still drives safety.
#[test]
fn an_unrepresentable_revised_plan_records_refusal_and_finishes() {
    let registry = registry();
    let dut = dut_ecu_a();
    let plan = crate::stage_two::runnable(
        &["uses supply main

test Held
  main.on
"],
        &registry,
        &dut,
    );
    let mut engine = Engine::new(
        plan,
        Arc::new(registry),
        Arc::new(dut),
        fixtures::rehearsal_config(1000),
    )
    .unwrap();
    let mut session = description();
    session.connections[0].latency_bound_ms = Some(u64::MAX / 1_000_000 - 11_000);
    session.devices[0].declared_groups.clear();
    session.devices[0].roles[0].groups.clear();
    let roles = session.devices[0].roles.clone();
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
            device: name("psu"),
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
                approve_unreadable_protection: vec![],
                approve_unverified_safety: vec![],
            },
        },
    );
    assert!(out.iter().any(
        |e| matches!(e,Effect::Record(EventBody::Arm(a)) if a.state==hbs_record::ArmState::Armed)
    ));
    let out = engine
        .handle(Input::Started {
            now: Nanos(0),
            opened: roles,
        })
        .unwrap();
    assert!(!out.iter().any(|e| matches!(
        e,
        Effect::Call { .. } | Effect::Safety(SafetyEffect::StorePlan { .. })
    )));
    assert!(out.iter().any(|e|matches!(e,Effect::Record(EventBody::Action(a)) if a.verb==name("on") && a.outcome==ActionOutcome::Issued(hbs_record::LineOutcome::NotSent) && a.detail.as_ref().is_some_and(|d|d.kind=="safety_bound_unknown"))));
    assert!(
        out.iter()
            .any(|e| matches!(e, Effect::Finished(RunEnd::Interrupted))),
        "{out:?}"
    );
}
