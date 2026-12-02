use super::*;

const BODY: &str = "uses supply main\nuses can bus\n\ntest Late\n  main.off\n";

fn stored(device: &str, now: Nanos, outcome: ExchangeOutcome) -> SafetyInput {
    SafetyInput::PlanStored {
        now,
        device: name(device),
        revision: 1,
        outcome,
    }
}

fn reject_late(engine: &mut Engine, fact: SafetyInput) {
    assert!(matches!(
        engine.handle(Input::Safety(Box::new(fact))),
        Err(EngineError::UnexpectedInput { .. })
    ));
}

#[test]
fn a_late_initial_store_cannot_acknowledge_the_other_pending_device() {
    let (mut engine, _, effects) = pending_plans(true, true, BODY);
    for expected in ["psu", "can_device"] {
        assert!(effects.iter().any(|e| matches!(e, Effect::Safety(SafetyEffect::StorePlan { device, revision: 1, .. }) if *device == name(expected))));
    }
    let now = point(1000).end;
    let timed_out = send(
        &mut engine,
        stored(
            "psu",
            now,
            ExchangeOutcome::Unknown {
                cause: UnknownCause::Deadline,
                detail: hbs_schema::Detail {
                    kind: "deadline".into(),
                    text: None,
                },
            },
        ),
    );
    assert!(timed_out.iter().any(|e| matches!(e, Effect::Record(EventBody::SafePlan(p)) if p.role == name("main") && p.outcome == LineOutcome::Unknown)));
    reject_late(&mut engine, stored("psu", now, ExchangeOutcome::Done));
    let accepted = send(
        &mut engine,
        stored("can_device", now, ExchangeOutcome::Done),
    );
    let plans: Vec<_> = accepted
        .iter()
        .filter_map(|e| match e {
            Effect::Record(EventBody::SafePlan(p)) => Some((&p.role, p.outcome)),
            _ => None,
        })
        .collect();
    assert_eq!(plans, [(&name("bus"), LineOutcome::Done)]);
}

#[test]
fn late_reopen_and_restored_plan_replies_cannot_complete_the_other_lane() {
    for restore in [false, true] {
        let (mut engine, _) = opened_with(true, true, BODY);
        let safing = send(
            &mut engine,
            SafetyInput::Control {
                now: point(0).end,
                control: SessionControl::Safety,
            },
        );
        for expected in ["psu", "can_device"] {
            assert!(safing.iter().any(|e| matches!(e, Effect::Safety(SafetyEffect::Safe { device, .. }) if *device == name(expected))));
        }
        let now = point(1000).end;
        let ended = send(&mut engine, SafetyInput::Wake { now });
        assert!(ended.iter().any(|e| matches!(e, Effect::Safety(SafetyEffect::EndAdapter { connection }) if *connection == name("c1"))), "{ended:?}");
        let reopening = send(
            &mut engine,
            SafetyInput::AdapterEnded {
                now,
                connection: name("c1"),
                outcome: ExchangeOutcome::Done,
            },
        );
        assert!(reopening.iter().any(|e| matches!(e, Effect::Safety(SafetyEffect::RestartSafeOnly { connection, .. }) if *connection == name("c1"))));
        let reopened = |now| SafetyInput::Restarted {
            now,
            connection: name("c1"),
            outcome: ExchangeOutcome::Done,
            devices: description().devices,
        };
        if restore {
            let storing = send(&mut engine, reopened(now));
            assert!(storing.iter().any(|e| matches!(e, Effect::Safety(SafetyEffect::StorePlan { device, revision: 1, .. }) if *device == name("psu"))));
        }
        let now = point(2000).end;
        let expired = send(&mut engine, SafetyInput::Wake { now });
        if restore {
            assert!(expired.iter().any(|e| matches!(e, Effect::Record(EventBody::SafePlan(p)) if p.role == name("main") && p.outcome == LineOutcome::Unknown)), "{expired:?}");
            reject_late(&mut engine, stored("psu", now, ExchangeOutcome::Done));
        } else {
            assert!(expired.iter().any(|e| matches!(e, Effect::Record(EventBody::EndState(end)) if end.role == name("main") && end.state == EndState::Unknown)), "{expired:?}");
            // ENG-LATE: the late reopen is the answer c1 still owes. It is recorded and its
            // adapter ended unused; it stores no plan and completes nothing of c2.
            let late = send(&mut engine, reopened(now));
            assert!(late.iter().any(|e| matches!(e, Effect::Record(EventBody::Connection(c)) if c.connection == "c1" && c.action == hbs_record::ConnectionAction::RestartedLate)), "{late:?}");
            assert!(late.iter().any(|e| matches!(e, Effect::Safety(SafetyEffect::EndAdapter { connection }) if *connection == name("c1"))));
            assert!(
                !late.iter().any(|e| matches!(
                    e,
                    Effect::Safety(SafetyEffect::StorePlan { .. } | SafetyEffect::Safe { .. })
                        | Effect::Call { .. }
                        | Effect::Record(EventBody::EndState(_))
                )),
                "{late:?}"
            );
            let ended = send(
                &mut engine,
                SafetyInput::AdapterEnded {
                    now,
                    connection: name("c1"),
                    outcome: ExchangeOutcome::Done,
                },
            );
            assert!(ended.iter().any(|e| matches!(e, Effect::Record(EventBody::Connection(c)) if c.connection == "c1" && c.action == hbs_record::ConnectionAction::EndedLate)), "{ended:?}");
            reject_late(&mut engine, reopened(now));
        }
        assert!(!engine.is_finished());
        let at = point(11100);
        let safe = send(
            &mut engine,
            SafetyInput::Safed {
                device: name("can_device"),
                outcome: ExchangeOutcome::Done,
                at,
                channels: vec![SessionSafeResult {
                    endpoint: "out".into(),
                    channel: "2".into(),
                    commanded: Some(true),
                    reason: None,
                }],
            },
        );
        let call = safe
            .into_iter()
            .find_map(|e| match e {
                Effect::Call { call, .. } => Some(call.into_parts()),
                _ => None,
            })
            .expect("the other lane must confirm its own device");
        assert_eq!(
            (call.role, call.cause),
            (name("bus"), CallCause::SafeConfirm)
        );
        let confirmed = input(
            &mut engine,
            Input::Reply {
                serial: call.serial,
                at,
                reply: CallReply::Done {
                    values: vec![field("state", Value::Word(name("off")))],
                },
            },
        );
        assert!(confirmed.iter().any(|e| matches!(e, Effect::Record(EventBody::EndState(end)) if end.role == name("bus") && end.state == EndState::Confirmed)));
    }
}
