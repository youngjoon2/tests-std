//! Exhaust the host-answer boundaries of generated short runs, including cleanup and safety.

use super::arming::{description, field, ready_for, send};
use hbs_engine::*;
use hbs_record::{ControlLoss, EndState, EventBody};
use hbs_schema::fixtures::{amps, name, volts};
use hbs_schema::{Detail, Nanos, TimeSpan, Value, Verdict};
use std::collections::{BTreeSet, VecDeque};

#[derive(Clone, Copy, Debug)]
enum Fault {
    Control(ControlLoss),
    Record,
}

fn drive(text: &str, inject: Option<(usize, Fault)>) -> (usize, BTreeSet<&'static str>) {
    let mut engine = ready_for(text);
    let mut queue: VecDeque<_> = match engine.handle(Input::Started {
        now: Nanos(0),
        opened: description().devices.remove(0).roles,
    }) {
        Ok(out) => out.into(),
        Err(error) => panic!("start: {error:?}"),
    };
    let mut now = Nanos(0);
    let mut count = 0;
    let mut kinds = BTreeSet::new();
    let mut injected = false;
    let mut safe_seen = false;
    let mut ended = false;
    let mut finished = false;
    for _ in 0..500 {
        let Some(effect) = queue.pop_front() else {
            break;
        };
        let at = TimeSpan {
            start: now,
            end: now,
        };
        let (kind, answer) = match effect {
            Effect::Record(event) => {
                if injected && matches!(inject, Some((_, Fault::Record))) {
                    panic!("record after RecordFailed: {event:?}");
                }
                if injected {
                    assert!(!matches!(&event, EventBody::Verdict(v) if v.verdict == Verdict::Pass));
                }
                if let EventBody::EndState(end) = event {
                    assert_eq!(end.role, name("main"));
                    assert_eq!(end.state, EndState::Confirmed);
                    ended = true;
                }
                continue;
            }
            Effect::Capture { .. } => panic!("fixture has no capture"),
            Effect::Finished(end) => {
                assert_eq!(
                    end,
                    if injected {
                        RunEnd::Interrupted
                    } else {
                        RunEnd::Completed
                    }
                );
                finished = true;
                break;
            }
            Effect::Call { call, .. } => {
                let call = call.into_parts();
                let (kind, values) = match call.member.as_str() {
                    "set" | "on" | "off" => ("action", Vec::new()),
                    "setpoint" => (
                        "precondition",
                        vec![
                            field("voltage", Value::Quantity(volts(12, 0))),
                            field("limit", Value::Quantity(amps(2, 0))),
                        ],
                    ),
                    "output" => (
                        "confirmation",
                        vec![field("output", Value::Word(name("off")))],
                    ),
                    other => panic!("undeclared fixture answer: {other}"),
                };
                (
                    kind,
                    Input::Reply {
                        serial: call.serial,
                        reply: CallReply::Done { values },
                        at,
                    },
                )
            }
            Effect::WaitUntil { at } => ("wait", Input::TimeReached { now: at }),
            Effect::Safety(SafetyEffect::StorePlan {
                device, revision, ..
            }) => (
                "store",
                Input::Safety(Box::new(SafetyInput::PlanStored {
                    now,
                    device,
                    revision,
                    outcome: ExchangeOutcome::Done,
                })),
            ),
            Effect::Safety(SafetyEffect::Journal { serial, .. }) => (
                "journal",
                Input::Safety(Box::new(SafetyInput::JournalResult {
                    now,
                    serial,
                    result: Ok(()),
                })),
            ),
            Effect::Safety(SafetyEffect::Safe { device, .. }) => {
                safe_seen = true;
                (
                    "safe",
                    Input::Safety(Box::new(SafetyInput::Safed {
                        device,
                        outcome: ExchangeOutcome::Done,
                        channels: vec![SessionSafeResult {
                            endpoint: "out".into(),
                            channel: "1".to_owned(),
                            commanded: Some(true),
                            reason: None,
                        }],
                        at,
                    })),
                )
            }
            Effect::Safety(
                SafetyEffect::WakeAt { .. }
                | SafetyEffect::Cancel { .. }
                | SafetyEffect::Kick { .. },
            ) => continue,
            other => panic!("unexpected fixture effect: {other:?}"),
        };
        kinds.insert(kind);
        let mut interrupted_wait = false;
        if inject.is_some_and(|(index, _)| index == count) {
            // Earlier effects from this batch have already been consumed, including records.
            assert!(
                queue
                    .iter()
                    .all(|e| matches!(e, Effect::Safety(SafetyEffect::WakeAt { .. })))
            );
            queue.clear();
            let fault = match inject {
                Some((_, fault)) => fault,
                None => panic!("missing fault"),
            };
            let input = match fault {
                Fault::Control(reason) => SafetyInput::ControlLost { now, reason },
                Fault::Record => SafetyInput::RecordFailed {
                    now,
                    detail: Detail {
                        kind: "fixture_disk_full".to_owned(),
                        text: None,
                    },
                },
            };
            let interrupted = send(&mut engine, input);
            let cleanup_continues = interrupted.iter().any(|effect| matches!(effect,
                Effect::Record(EventBody::ControlLost(loss)) if loss.step.as_ref().is_some_and(|step| step.path.contains(&hbs_schema::ScopeSeg::Teardown))));
            queue.extend(interrupted);
            injected = true;
            interrupted_wait = matches!(answer, Input::TimeReached { .. }) && !cleanup_continues;
        }
        count += 1;
        if interrupted_wait {
            continue;
        }
        if let Input::TimeReached { now: reached } = &answer {
            now = *reached;
        }
        let out = match engine.handle(answer) {
            Ok(out) => out,
            Err(error) => panic!("boundary {count} ({kind}), {inject:?}: {error:?}"),
        };
        queue.extend(out);
    }
    assert!(finished && safe_seen, "did not finish safety: {inject:?}");
    assert_eq!(injected, inject.is_some());
    if !matches!(inject, Some((_, Fault::Record))) {
        assert!(ended, "opened channel has no end state: {inject:?}");
    }
    (count, kinds)
}

/// C1/J3: catches loss at a later body/cleanup/end boundary being ignored, or recording after failure.
#[test]
fn control_and_record_failures_at_every_generated_exchange_finish_safety() {
    for repetitions in 1..=4 {
        let mut text = "uses supply main\n\ntest Boundaries\n".to_owned();
        for _ in 0..repetitions {
            text.push_str("  main.set voltage=12V limit=2A\n  main.on\n  wait 10ms\n  main.off\n");
        }
        text.push_str(
            "  teardown\n    main.set voltage=2V limit=1A\n    wait 10ms\n    main.off\n",
        );
        let (boundaries, kinds) = drive(&text, None);
        for kind in [
            "action",
            "precondition",
            "wait",
            "journal",
            "safe",
            "confirmation",
        ] {
            assert!(kinds.contains(kind), "missing boundary {kind}");
        }
        for boundary in 0..boundaries {
            for fault in [
                Fault::Control(ControlLoss::Eof),
                Fault::Control(ControlLoss::HeartbeatExpired),
                Fault::Control(ControlLoss::OutputFailed),
                Fault::Record,
            ] {
                drive(&text, Some((boundary, fault)));
            }
        }
    }
}
