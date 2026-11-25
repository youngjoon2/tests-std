//! Hand-driven arming exchanges. No transport, OS clock or simulator implementation.

use hbs_bench::{ReportedIdentity, fixtures::dut_ecu_a};
use hbs_catalog::{PackState, fixtures::std_registry_declared};
use hbs_engine::*;
use hbs_record::{
    ArmState, Capability, CapabilityVerification, EventBody, JobCheck, VerificationLevel,
};
use hbs_schema::fixtures::{amps, digest, name, seconds, volts};
use hbs_schema::{ClockName, Nanos, Origin, TimeInterval, TimeSpan, Value};
use std::sync::Arc;

pub(super) fn description() -> SessionDescription {
    SessionDescription {
        bench: name("example_bench"),
        profile: name("ecu_a"),
        fingerprint: digest('a'),
        test_bundle: None,
        connections: vec![SessionConnection {
            name: name("c1"),
            request_deadline_ms: 1000,
            eof_finish_ms: Some(5000),
            latency_bound_ms: Some(100),
            common_counter: true,
            job: JobCheck {
                connection: "c1".to_owned(),
                in_job: Ok(true),
                kill_on_close: Ok(false),
                breakaway: Ok(false),
            },
        }],
        devices: vec![SessionDevice {
            name: name("psu"),
            connection: name("c1"),
            roles: vec![OpenedRole {
                endpoint: "out".into(),
                role: name("main"),
                channels: vec!["1".to_owned()],
                ratings: Vec::new(),
                groups: vec![name("protection"), name("watchdog")],
            }],
            expected: Vec::new(),
            reported: ReportedIdentity::NoQuery,
            declared_groups: vec![name("protection"), name("watchdog")],
            pack_state: PackState::Product,
            verification: vec![CapabilityVerification {
                capability: Capability::SafetyEof,
                level: VerificationLevel::SelfSimulated,
            }],
            health_declared: false,
            protection_readback: true,
        }],
    }
}

fn engine() -> Engine {
    engine_for("uses supply main\n\ntest Power\n  main.set voltage=12V limit=2A\n  main.on\n")
}

pub(super) fn engine_for(text: &str) -> Engine {
    engine_in(std_registry_declared(), text)
}

/// An engine of `text` over `registry`, for ecu_a with the rehearsal configuration.
pub(super) fn engine_in(registry: hbs_catalog::Registry, text: &str) -> Engine {
    let dut = dut_ecu_a();
    let plan = crate::stage_two::runnable(&[text], &registry, &dut);
    match Engine::new(
        plan,
        Arc::new(registry),
        Arc::new(dut),
        fixtures::rehearsal_config(1000),
    ) {
        Ok(engine) => engine,
        Err(error) => panic!("fixture engine: {error:?}"),
    }
}

pub(super) fn send(engine: &mut Engine, input: SafetyInput) -> Vec<Effect> {
    match engine.handle(Input::Safety(Box::new(input))) {
        Ok(out) => out,
        Err(error) => panic!("session input: {error:?}"),
    }
}

pub(super) fn opened(description: SessionDescription) -> Engine {
    opened_in(engine(), description)
}

pub(super) fn opened_in(mut engine: Engine, description: SessionDescription) -> Engine {
    let effects = send(
        &mut engine,
        SafetyInput::SessionOpened {
            now: Nanos(0),
            session: description,
        },
    );
    assert!(
        matches!(&effects[..], [Effect::Safety(SafetyEffect::StorePlan { device, revision: 1, entries }), Effect::Safety(SafetyEffect::WakeAt { at: Nanos(1_000_000_000) })]
        if *device == name("psu") && entries.len() == 1 && entries[0].target == name("off") && entries[0].delay_ms == 0 && entries[0].grace_ms == 0)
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
    engine
}

pub(super) fn request() -> ArmRequest {
    ArmRequest {
        human_requested: true,
        permit: None,
        fingerprint: digest('a'),
        utc_seconds: 100,
        approve_unreadable_protection: Vec::new(),
        approve_unverified_safety: Vec::new(),
    }
}

pub(super) fn arm(engine: &mut Engine, request: ArmRequest) -> Vec<Effect> {
    send(
        engine,
        SafetyInput::Arm {
            now: Nanos(0),
            request,
        },
    )
}

pub(super) fn field(field: &str, value: Value) -> Observed {
    Observed {
        name: name(field),
        value,
        origin: Origin::SetpointReadback,
        t: TimeInterval {
            earliest: Some(Nanos(0)),
            latest: Nanos(0),
        },
        clock: ClockName::Engine,
    }
}

pub(super) fn protection(voltage: i128, current: i128) -> Vec<Observed> {
    vec![
        field("voltage", Value::Quantity(volts(voltage, 0))),
        field("current", Value::Quantity(amps(current, 0))),
    ]
}

pub(super) fn watchdog(period: i128) -> Vec<Observed> {
    vec![
        field("state", Value::Word(name("armed"))),
        field("period", Value::Quantity(seconds(period, 0))),
    ]
}

pub(super) fn answer(
    engine: &mut Engine,
    effects: Vec<Effect>,
    member: &str,
    values: Vec<Observed>,
) -> Vec<Effect> {
    answer_ending_at(engine, effects, member, values, Nanos(0))
}

fn answer_ending_at(
    engine: &mut Engine,
    effects: Vec<Effect>,
    member: &str,
    values: Vec<Observed>,
    end: Nanos,
) -> Vec<Effect> {
    let mut calls = effects.into_iter().filter_map(|effect| {
        if let Effect::Call { call, deadline_ms } = effect {
            Some((call.into_parts(), deadline_ms))
        } else {
            None
        }
    });
    let (call, deadline) = match calls.next() {
        Some(call) => call,
        None => panic!("no call for {member}"),
    };
    assert!(calls.next().is_none());
    assert_eq!(call.member, name(member));
    assert_eq!(call.cause, CallCause::Arming);
    assert_eq!(call.step, None);
    assert_eq!(deadline, 1000);
    if member == "arm" {
        assert_eq!(
            call.args,
            vec![(name("period"), Value::Quantity(seconds(2, 0)))]
        );
    }
    if member == "set_ovp" {
        assert_eq!(
            call.args,
            vec![(name("voltage"), Value::Quantity(volts(16, 0)))]
        );
    }
    match engine.handle(Input::Reply {
        serial: call.serial,
        reply: CallReply::Done { values },
        at: TimeSpan {
            start: Nanos(0),
            end,
        },
    }) {
        Ok(out) => out,
        Err(error) => panic!("arming reply: {error:?}"),
    }
}

pub(super) fn through_protection(engine: &mut Engine, effects: Vec<Effect>) -> Vec<Effect> {
    let effects = answer(engine, effects, "protection_state", protection(30, 5));
    let effects = answer(engine, effects, "set_ovp", Vec::new());
    let effects = answer(engine, effects, "protection_state", protection(16, 5));
    let effects = answer(engine, effects, "protection_state", protection(16, 5));
    let effects = answer(engine, effects, "set_ocp", Vec::new());
    answer(engine, effects, "protection_state", protection(16, 3))
}

pub(super) fn armed(effects: &[Effect]) -> bool {
    effects
        .iter()
        .any(|e| matches!(e, Effect::Record(EventBody::Arm(arm)) if arm.state == ArmState::Armed))
}

pub(super) fn ready() -> Engine {
    ready_for("uses supply main\n\ntest Power\n  main.set voltage=12V limit=2A\n  main.on\n")
}

pub(super) fn ready_for(text: &str) -> Engine {
    let mut engine = opened_in(engine_for(text), description());
    arm_with_readback(&mut engine, Nanos(0));
    engine
}

pub(super) fn arm_with_readback(engine: &mut Engine, completed_at: Nanos) {
    let effects = arm(engine, request());
    let effects = through_protection(engine, effects);
    let effects = answer(engine, effects, "watchdog_state", watchdog(0));
    let effects = answer(engine, effects, "arm", Vec::new());
    let effects = answer_ending_at(engine, effects, "watchdog_state", watchdog(2), completed_at);
    assert!(effects.iter().any(|e| matches!(e, Effect::Record(EventBody::Arm(a)) if a.state == ArmState::Armed && a.at == completed_at)));
}

pub(super) fn refusal(effects: &[Effect]) -> Option<&str> {
    effects.iter().find_map(|e| match e {
        Effect::Record(EventBody::Arm(arm)) if arm.state == ArmState::Refused => {
            arm.reason.as_ref().map(|d| d.kind.as_str())
        }
        _ => None,
    })
}

/// A4: catches granting authority after a partial write and inventing an unsafe previous
/// value for rollback. The prior 30 V is looser than the 16 V guard, so undo tightens to 16 V.
#[test]
fn rejected_protection_readback_is_tightened_and_confirmed_before_refusal() {
    for accepted in [10, 17] {
        let mut engine = opened(description());
        let effects = arm(&mut engine, request());
        let effects = answer(&mut engine, effects, "protection_state", protection(30, 5));
        let effects = answer(&mut engine, effects, "set_ovp", Vec::new());
        let effects = answer(
            &mut engine,
            effects,
            "protection_state",
            protection(accepted, 5),
        );
        assert!(!armed(&effects));
        let undo = effects.iter().find_map(|e| match e {
            Effect::Call { call, .. } => Some(format!("{call:?}")),
            _ => None,
        });
        assert!(undo.is_some_and(|text| text.contains("set_ovp")));
        let effects = answer(&mut engine, effects, "set_ovp", Vec::new());
        let effects = answer(&mut engine, effects, "protection_state", protection(16, 5));
        assert_eq!(refusal(&effects), Some("protection_unconfirmed"));
        assert!(!armed(&effects));
        assert!(!effects.iter().any(|e| matches!(e, Effect::Call { .. })));
    }
}

/// A5: catches treating explicit inability approval as a measured readback, or requiring
/// a query the device explicitly cannot perform.
#[test]
fn unavailable_readback_needs_its_own_approval_and_is_recorded_as_unchecked() {
    let mut description = description();
    description.devices[0].protection_readback = false;
    let mut engine = opened(description);
    assert_eq!(
        refusal(&arm(&mut engine, request())),
        Some("device_approval_missing")
    );
    let mut approved = request();
    approved.approve_unreadable_protection = vec![name("psu")];
    let effects = arm(&mut engine, approved);
    let effects = answer(&mut engine, effects, "set_ovp", Vec::new());
    let effects = answer(&mut engine, effects, "set_ocp", Vec::new());
    let effects = answer(&mut engine, effects, "arm", Vec::new());
    assert!(armed(&effects));
    assert!(effects.iter().any(|e| matches!(e, Effect::Record(EventBody::Arm(arm)) if arm.reason.as_ref().and_then(|r| r.text.as_ref()).is_some_and(|text| text.contains("readback=not_checked; device_approved")))));
}

/// A2/L1: catches a safe command overlapping a protection write whose result is still
/// pending, including when its engine-injected timeout fired before a host reply.
#[test]
fn safety_during_arming_cancels_the_pending_call_before_sending_safe() {
    for timeout in [false, true] {
        let (engine, plan) = interactive_wait();
        let mut engine = opened_in(engine, description());
        let effects = arm(&mut engine, request());
        let effects = answer(&mut engine, effects, "protection_state", protection(30, 5));
        let call = match effects.into_iter().find_map(|e| match e {
            Effect::Call { call, .. } => Some(call.into_parts()),
            _ => None,
        }) {
            Some(call) => call,
            None => panic!("no protection write"),
        };
        let now = if timeout {
            Nanos(1_000_000_000)
        } else {
            Nanos(0)
        };
        let effects = send(
            &mut engine,
            if timeout {
                SafetyInput::Wake { now }
            } else {
                SafetyInput::Control {
                    now,
                    control: SessionControl::Safety,
                }
            },
        );
        assert!(effects.iter().any(|e| matches!(e, Effect::Safety(SafetyEffect::Cancel { serial, .. }) if *serial == call.serial)));
        assert!(!effects.iter().any(|e| matches!(
            e,
            Effect::Call { .. } | Effect::Safety(SafetyEffect::Safe { .. })
        )));
        let effects = engine
            .handle(Input::Reply {
                serial: call.serial,
                reply: CallReply::Done { values: Vec::new() },
                at: TimeSpan {
                    start: Nanos(0),
                    end: now,
                },
            })
            .unwrap();
        assert!(!armed(&effects));
        assert!(engine.select_bench_run(plan).is_err());
        assert!(
            effects
                .iter()
                .any(|e| matches!(e, Effect::Safety(SafetyEffect::Safe { .. })))
        );
    }
}

/// F1/P3: catches kicking before 250 ms, extending arming implicitly on Wake, reviving an
/// expired token through KeepArmed, or emitting more than one revocation for the same token.
#[test]
fn injected_deadlines_kick_and_expire_without_implicit_keep() {
    let mut engine = ready();
    let effects = send(
        &mut engine,
        SafetyInput::Wake {
            now: Nanos(249_999_999),
        },
    );
    assert!(
        !effects
            .iter()
            .any(|e| matches!(e, Effect::Safety(SafetyEffect::Kick { .. })))
    );
    let effects = send(
        &mut engine,
        SafetyInput::Wake {
            now: Nanos(250_000_000),
        },
    );
    assert_eq!(
        effects
            .iter()
            .filter(|e| matches!(e, Effect::Safety(SafetyEffect::Kick { .. })))
            .count(),
        1
    );
    let effects = send(
        &mut engine,
        SafetyInput::Control {
            now: Nanos(299_000_000_000),
            control: SessionControl::KeepArmed,
        },
    );
    assert!(
        effects.iter().any(
            |e| matches!(e, Effect::Record(EventBody::Arm(arm)) if arm.state == ArmState::Kept)
        )
    );
    let effects = send(
        &mut engine,
        SafetyInput::Wake {
            now: Nanos(599_000_000_000),
        },
    );
    assert_eq!(effects.iter().filter(|e| matches!(e, Effect::Record(EventBody::Arm(arm)) if arm.state == ArmState::Disarmed)).count(), 1);
    assert!(
        !effects
            .iter()
            .any(|e| matches!(e, Effect::Safety(SafetyEffect::Kick { .. })))
    );
    assert!(
        engine
            .handle(Input::Safety(Box::new(SafetyInput::Control {
                now: Nanos(599_000_000_000),
                control: SessionControl::KeepArmed
            })))
            .is_err()
    );
    let effects = send(
        &mut engine,
        SafetyInput::Wake {
            now: Nanos(600_000_000_000),
        },
    );
    assert!(!effects.iter().any(
        |e| matches!(e, Effect::Record(EventBody::Arm(arm)) if arm.state == ArmState::Disarmed)
    ));
}

fn delayed_arming() -> (Engine, hbs_plan::RunnablePlan) {
    let (engine, plan) = interactive_wait();
    let mut engine = opened_in(engine, description());
    arm_with_readback(&mut engine, Nanos(500_000_000));
    (engine, plan)
}

fn start_test(engine: &mut Engine, now: Nanos) -> Vec<Effect> {
    engine
        .handle(Input::Started {
            now,
            opened: description().devices.remove(0).roles,
        })
        .unwrap_or_else(|e| panic!("starting after arming: {e:?}"))
}

fn entered_test(effects: &[Effect]) -> bool {
    effects.iter().any(|e| matches!(e, Effect::Record(EventBody::Enter(scope)) if scope.scope == hbs_record::ScopeKind::Test))
}

fn assert_idle_expiry(effects: &[Effect], at: Nanos) {
    assert!(effects.iter().any(|e| matches!(e, Effect::Record(EventBody::Arm(a)) if a.state == ArmState::Disarmed && a.at == at && a.reason.as_ref().is_some_and(|r| r.kind == "idle_expired"))), "{effects:?}");
    assert!(effects.iter().any(
        |e| matches!(e, Effect::Safety(SafetyEffect::Safe { device, .. }) if *device == name("psu"))
    ));
    assert!(!entered_test(effects));
    assert!(!effects.iter().any(|e| matches!(
        e,
        Effect::WaitUntil { .. } | Effect::Call { .. } | Effect::Safety(SafetyEffect::Kick { .. })
    )));
}

/// N3: Started must honor the deadline measured from the arm event even before any Wake.
#[test]
fn first_test_start_observes_the_deadline_from_arm_completion() {
    let (mut before_engine, plan) = delayed_arming();
    before_engine.select_bench_run(plan).unwrap();
    let before = start_test(&mut before_engine, Nanos(300_499_999_999));
    assert!(entered_test(&before));
    assert!(before.iter().any(|e| matches!(e, Effect::WaitUntil { .. })));
    let due = Nanos(300_500_000_000);
    let (mut due_engine, plan) = delayed_arming();
    due_engine.select_bench_run(plan.clone()).unwrap();
    let expired = start_test(&mut due_engine, due);
    assert!(due_engine.bench_idle_deadline().is_none());
    assert!(due_engine.select_bench_run(plan).is_err());
    assert_idle_expiry(&expired, due);
}

/// N3: an explicit keep moves the idle deadline once. Intervening wakes cannot extend it.
#[test]
fn keep_armed_extends_the_pre_start_deadline_until_its_new_boundary() {
    for start_before in [true, false] {
        let (mut engine, plan) = delayed_arming();
        let kept = Nanos(299_500_000_000);
        let effects = send(
            &mut engine,
            SafetyInput::Control {
                now: kept,
                control: SessionControl::KeepArmed,
            },
        );
        assert!(effects.iter().any(|e| matches!(e, Effect::Record(EventBody::Arm(a)) if a.state == ArmState::Kept && a.at == kept)));
        for now in [Nanos(300_500_000_000), Nanos(599_499_999_999)] {
            let effects = send(&mut engine, SafetyInput::Wake { now });
            assert!(!effects.iter().any(
                |e| matches!(e, Effect::Record(EventBody::Arm(a)) if a.state == ArmState::Disarmed)
            ));
        }
        if start_before {
            engine.select_bench_run(plan).unwrap();
            let started = start_test(&mut engine, Nanos(599_499_999_999));
            assert!(entered_test(&started));
        } else {
            let due = Nanos(599_500_000_000);
            let effects = send(&mut engine, SafetyInput::Wake { now: due });
            assert_idle_expiry(&effects, due);
            assert!(engine.bench_idle_deadline().is_none());
            assert!(engine.select_bench_run(plan).is_err());
        }
    }
}

/// A1/A5, decision 30: catches arming before declared protection and watchdog readbacks,
/// accepting a too-long watchdog, and replacing the requested period with the kick period.
#[test]
fn declared_protection_and_watchdog_are_checked_before_arming() {
    for period in [1, 2, 3] {
        let mut engine = opened(description());
        let effects = arm(&mut engine, request());
        let effects = through_protection(&mut engine, effects);
        let effects = answer(&mut engine, effects, "watchdog_state", watchdog(0));
        let effects = answer(&mut engine, effects, "arm", Vec::new());
        let effects = answer(&mut engine, effects, "watchdog_state", watchdog(period));
        if period <= 2 {
            assert!(armed(&effects), "{effects:?}");
            assert!(effects.iter().any(|e| matches!(e, Effect::Record(EventBody::Arm(a))
                if a.reason.as_ref().is_some_and(|r| r.kind == "arming_checks" && r.text.as_ref().is_some_and(|t| t.contains("worst_safe_ms=Some(11100)"))))));
        } else {
            assert!(!armed(&effects));
            assert!(
                effects.iter().any(|e| matches!(e, Effect::Call { .. })),
                "undo must begin"
            );
        }
    }
}

/// A2/A3/A10: catches an absent expected identity, product-name trust, and a permit that
/// overrides changed bytes or expiry. Every rejection precedes device calls.
#[test]
fn identity_pack_and_permit_failures_cannot_start_protection_calls() {
    for (change, expected) in [
        (0, "identity_mismatch"),
        (1, "pack_not_allowed"),
        (2, "permit_expired"),
        (3, "permit_binding_mismatch"),
        (4, "pack_not_allowed"),
    ] {
        let mut description = description();
        let mut request = request();
        if change == 0 {
            description.devices[0].expected = vec![(name("serial"), "EXAMPLE0001".to_owned())];
            description.devices[0].reported = ReportedIdentity::Absent;
        }
        if change == 1 {
            description.devices[0].pack_state = PackState::ProductUnverified;
        }
        if change == 4 {
            description.devices[0].pack_state = PackState::Development;
        }
        if change >= 2 {
            request.human_requested = false;
            request.permit = Some(SessionPermit {
                name: name("example_permit"),
                binding: PermitBinding {
                    fingerprint: digest(if change == 3 { 'b' } else { 'a' }),
                    bench: description.bench.clone(),
                    profile: description.profile.clone(),
                    identities: vec![SessionIdentity {
                        device: name("psu"),
                        state: hbs_bench::IdentityState::NotDeclared,
                        reported: ReportedIdentity::NoQuery,
                    }],
                    test_bundle: None,
                },
                expires_utc: if change == 2 { 100 } else { 101 },
                without_watchdog: false,
            });
        }
        let (engine, plan) = interactive_wait();
        let mut engine = opened_in(engine, description);
        let effects = arm(&mut engine, request);
        assert_eq!(refusal(&effects), Some(expected));
        assert!(engine.select_bench_run(plan).is_err());
        assert!(engine.bench_idle_deadline().is_none());
        assert!(!effects.iter().any(|e| matches!(
            e,
            Effect::Call { .. } | Effect::Safety(SafetyEffect::Health { .. })
        )));
    }
}

/// A7: catches an ack of an obsolete/future plan authorizing arming, and mutation on refusal.
#[test]
fn a_wrong_plan_revision_is_rejected_without_storing_anything() {
    let (mut engine, plan) = interactive_wait();
    send(
        &mut engine,
        SafetyInput::SessionOpened {
            now: Nanos(0),
            session: description(),
        },
    );
    assert!(matches!(
        engine.handle(Input::Safety(Box::new(SafetyInput::PlanStored {
            now: Nanos(1),
            device: name("psu"),
            revision: 2,
            outcome: ExchangeOutcome::Done
        }))),
        Err(EngineError::UnexpectedInput { .. })
    ));
    assert_eq!(
        refusal(&arm(&mut engine, request())),
        Some("safe_plan_unstored")
    );
    assert!(engine.select_bench_run(plan.clone()).is_err());
    send(
        &mut engine,
        SafetyInput::PlanStored {
            now: Nanos(0),
            device: name("psu"),
            revision: 1,
            outcome: ExchangeOutcome::Done,
        },
    );
    arm_with_readback(&mut engine, Nanos(1));
    engine.select_bench_run(plan).unwrap();
}

/// A1/L6: catches accepting malformed routing or replacing missing/overflowing budgets by zero.
#[test]
fn malformed_session_routes_and_unknown_safety_budgets_cannot_arm() {
    for case in [
        "no_connections",
        "duplicate_connection",
        "duplicate_device",
        "unknown_connection",
        "duplicate_channel",
        "zero_deadline",
    ] {
        let mut description = description();
        match case {
            "no_connections" => description.connections.clear(),
            "duplicate_connection" => description
                .connections
                .push(description.connections[0].clone()),
            "duplicate_device" => description.devices.push(description.devices[0].clone()),
            "unknown_connection" => description.devices[0].connection = name("missing"),
            "duplicate_channel" => description.devices[0].roles[0]
                .channels
                .push("1".to_owned()),
            "zero_deadline" => description.connections[0].request_deadline_ms = 0,
            _ => panic!("fixture case"),
        }
        let mut engine = engine();
        assert!(
            matches!(
                engine.handle(Input::Safety(Box::new(SafetyInput::SessionOpened {
                    now: Nanos(0),
                    session: description
                }))),
                Err(EngineError::UnexpectedInput { .. })
            ),
            "{case}"
        );
        // A malformed input did not consume the single SessionOpened transition.
        send(
            &mut engine,
            SafetyInput::SessionOpened {
                now: Nanos(0),
                session: self::description(),
            },
        );
    }
    // FR-FNA-26: a declared zero is no valid positive bound either; the old code added it as
    // a zero and armed with a shorter budget.
    for case in ["eof", "latency", "overflow", "eof_zero", "latency_zero"] {
        let mut description = description();
        match case {
            "eof" => description.connections[0].eof_finish_ms = None,
            "latency" => description.connections[0].latency_bound_ms = None,
            "eof_zero" => description.connections[0].eof_finish_ms = Some(0),
            "latency_zero" => description.connections[0].latency_bound_ms = Some(0),
            "overflow" => description.connections[0].latency_bound_ms = Some(u64::MAX),
            _ => panic!("fixture case"),
        }
        let mut engine = engine();
        let out = send(
            &mut engine,
            SafetyInput::SessionOpened {
                now: Nanos(0),
                session: description,
            },
        );
        assert!(
            !out.iter()
                .any(|e| matches!(e, Effect::Safety(SafetyEffect::StorePlan { .. })))
        );
        assert_eq!(
            refusal(&arm(&mut engine, request())),
            Some("safety_bound_unknown")
        );
    }
}

/// T1/T2: catches revocation on an equal fingerprint, a doubled revocation, or keep reviving
/// an expired pause. Profile limits cannot silently extend the engine ceilings.
#[test]
fn equal_fingerprints_keep_authority_and_pause_keep_cannot_revive_expiry() {
    let mut engine = ready();
    let out = send(
        &mut engine,
        SafetyInput::FingerprintChanged {
            now: Nanos(0),
            fingerprint: digest('a'),
        },
    );
    assert!(!out.iter().any(|e| matches!(
        e,
        Effect::Record(EventBody::Arm(_)) | Effect::Safety(SafetyEffect::Safe { .. })
    )));
    let out = send(
        &mut engine,
        SafetyInput::Control {
            now: Nanos(0),
            control: SessionControl::Pause,
        },
    );
    assert!(out.iter().any(|e| matches!(e, Effect::Record(EventBody::Pause(p)) if p.until == Some(Nanos(60_000_000_000)))));
    let out = send(
        &mut engine,
        SafetyInput::Control {
            now: Nanos(59_000_000_000),
            control: SessionControl::KeepPaused,
        },
    );
    assert!(out.iter().any(|e| matches!(e, Effect::Record(EventBody::Pause(p)) if p.action == hbs_record::PauseAction::Kept && p.until == Some(Nanos(119_000_000_000)))));
    let out = send(
        &mut engine,
        SafetyInput::Wake {
            now: Nanos(118_999_999_999),
        },
    );
    assert!(!out.iter().any(
        |e| matches!(e, Effect::Record(EventBody::Arm(arm)) if arm.state == ArmState::Disarmed)
    ));
    // Resume itself checks the time; it cannot race past expiration by omitting Wake.
    let out = send(
        &mut engine,
        SafetyInput::Control {
            now: Nanos(119_000_000_000),
            control: SessionControl::Resume,
        },
    );
    assert_eq!(out.iter().filter(|e| matches!(e, Effect::Record(EventBody::Arm(arm)) if arm.state == ArmState::Disarmed && arm.reason.as_ref().is_some_and(|r| r.kind == hbs_record::RevocationReason::PauseExpired.as_str()))).count(), 1);
    assert!(!out.iter().any(|e| matches!(e, Effect::Record(EventBody::Pause(p)) if p.action == hbs_record::PauseAction::Resumed)));
    assert!(
        engine
            .handle(Input::Safety(Box::new(SafetyInput::Control {
                now: Nanos(119_000_000_000),
                control: SessionControl::KeepPaused
            })))
            .is_err()
    );
    let out = send(
        &mut engine,
        SafetyInput::Wake {
            now: Nanos(119_000_000_000),
        },
    );
    assert!(!out.iter().any(
        |e| matches!(e, Effect::Record(EventBody::Arm(arm)) if arm.state == ArmState::Disarmed)
    ));
}

/// A6: approvals are per device and per absence. Neither approval substitutes for the other.
#[test]
fn unreadable_protection_and_unverified_safety_need_independent_approvals() {
    for approved in [0, 1, 2, 3] {
        let mut description = description();
        description.devices[0].protection_readback = false;
        description.devices[0].verification.clear();
        let mut request = request();
        if approved & 1 != 0 {
            request.approve_unreadable_protection.push(name("psu"));
        }
        if approved & 2 != 0 {
            request.approve_unverified_safety.push(name("psu"));
        }
        let (engine, plan) = interactive_wait();
        let mut engine = opened_in(engine, description);
        let out = arm(&mut engine, request);
        if approved != 3 {
            assert_eq!(refusal(&out), Some("device_approval_missing"));
            assert!(!out.iter().any(|e| matches!(e, Effect::Call { .. })));
        } else {
            let out = answer(&mut engine, out, "set_ovp", Vec::new());
            let out = answer(&mut engine, out, "set_ocp", Vec::new());
            let out = answer(&mut engine, out, "arm", Vec::new());
            assert!(armed(&out));
        }
        assert_eq!(engine.bench_idle_deadline().is_some(), approved == 3);
        assert_eq!(engine.select_bench_run(plan).is_ok(), approved == 3);
    }
}

/// A9: only a selected energize role requires the permit's explicit without-watchdog flag.
#[test]
fn a_supply_role_requires_its_device_watchdog_even_for_a_selected_off_call() {
    for energize in [false, true] {
        for without_watchdog in [false, true] {
            let text = if energize {
                "uses supply main\n\ntest Permit\n  main.on\n"
            } else {
                "uses supply main\n\ntest Permit\n  main.off\n"
            };
            let mut description = description();
            description.devices[0].roles[0].groups.clear();
            description.devices[0].declared_groups.clear();
            let mut request = request();
            request.human_requested = false;
            request.permit = Some(SessionPermit {
                name: name("example_permit"),
                expires_utc: 101,
                without_watchdog,
                binding: PermitBinding {
                    fingerprint: digest('a'),
                    bench: description.bench.clone(),
                    profile: description.profile.clone(),
                    test_bundle: None,
                    identities: vec![SessionIdentity {
                        device: name("psu"),
                        state: hbs_bench::IdentityState::NotDeclared,
                        reported: ReportedIdentity::NoQuery,
                    }],
                },
            });
            let mut engine = opened_in(engine_for(text), description);
            let out = arm(&mut engine, request);
            assert_eq!(armed(&out), without_watchdog, "{out:?}");
            if !without_watchdog {
                assert_eq!(refusal(&out), Some("permit_watchdog_missing"));
            }
            assert!(!out.iter().any(|e| matches!(
                e,
                Effect::Call { .. } | Effect::Safety(SafetyEffect::Kick { .. })
            )));
        }
    }
}

/// A3: a health query ending does not itself prove health, and cannot become safe confirmation.
#[test]
fn a_declared_health_query_requires_an_explicit_healthy_success() {
    for healthy in [None, Some(false), Some(true)] {
        let mut description = description();
        description.devices[0].health_declared = true;
        let mut engine = opened(description);
        let out = arm(&mut engine, request());
        assert!(
            out.iter()
                .any(|e| matches!(e, Effect::Safety(SafetyEffect::Health { .. })))
        );
        assert!(!out.iter().any(|e| matches!(e, Effect::Call { .. })));
        let out = send(
            &mut engine,
            SafetyInput::HealthResult {
                device: name("psu"),
                outcome: ExchangeOutcome::Done,
                healthy,
                detail: None,
                at: TimeSpan {
                    start: Nanos(0),
                    end: Nanos(0),
                },
            },
        );
        if healthy == Some(true) {
            assert!(out.iter().any(|e| matches!(e, Effect::Call { .. })));
        } else {
            assert_eq!(refusal(&out), Some("health_unconfirmed"));
        }
        assert!(!armed(&out));
        assert!(
            !out.iter()
                .any(|e| matches!(e, Effect::Record(EventBody::EndState(_))))
        );
    }
}

fn watchdog_devices(count: usize, unreadable: &[usize]) -> Engine {
    watchdog_fixture(count, unreadable, None)
}

/// The resident variant leaves exactly one supply without a watchdog.
fn watchdog_fixture(count: usize, unreadable: &[usize], resident_without: Option<usize>) -> Engine {
    watchdog_fixture_in(std_registry_declared(), count, unreadable, resident_without)
}

/// [`watchdog_fixture`] over `registry`: `count` devices on one connection, each opening one
/// supply role with a group named `watchdog` offered and declared by its driver.
pub(super) fn watchdog_fixture_in(
    registry: hbs_catalog::Registry,
    count: usize,
    unreadable: &[usize],
    resident_without: Option<usize>,
) -> Engine {
    let mut dut = dut_ecu_a();
    let template = dut
        .roles
        .iter()
        .find(|role| role.name == name("main"))
        .unwrap_or_else(|| panic!("fixture lacks supply role"))
        .clone();
    dut.roles.clear();
    dut.safe_order = None;
    let mut text = String::new();
    let mut description = description();
    let device = description.devices[0].clone();
    description.devices.clear();
    for i in 0..count {
        let role_name = name(&format!("supply{i}"));
        let mut role = template.clone();
        role.name = role_name.clone();
        dut.roles.push(role);
        text.push_str(&format!("uses supply supply{i}\n"));
        let mut device = device.clone();
        device.name = name(&format!("device{i}"));
        device.roles[0].role = role_name;
        device.protection_readback = !unreadable.contains(&i);
        let groups = if resident_without == Some(i) {
            vec![]
        } else {
            vec![name("watchdog")]
        };
        device.roles[0].groups = groups.clone();
        device.declared_groups = groups;
        description.devices.push(device);
    }
    text.push_str("\ntest Capacity\n");
    for i in 0..count {
        text.push_str(&format!("  supply{i}.off\n"));
    }
    let config = fixtures::rehearsal_config(1000);
    let mut engine = if resident_without.is_some() {
        Engine::bench_session(Arc::new(registry), Arc::new(dut), config)
    } else {
        let plan = crate::stage_two::runnable(&[&text], &registry, &dut);
        Engine::new(plan, Arc::new(registry), Arc::new(dut), config)
    }
    .unwrap_or_else(|e| panic!("watchdog fixture: {e:?}"));
    let out = send(
        &mut engine,
        SafetyInput::SessionOpened {
            now: Nanos(0),
            session: description,
        },
    );
    assert_eq!(
        out.iter()
            .filter(|e| matches!(e, Effect::Safety(SafetyEffect::StorePlan { .. })))
            .count(),
        1
    );
    for i in 0..count {
        let out = send(
            &mut engine,
            SafetyInput::PlanStored {
                now: Nanos(0),
                device: name(&format!("device{i}")),
                revision: 1,
                outcome: ExchangeOutcome::Done,
            },
        );
        assert_eq!(
            out.iter()
                .filter(|e| matches!(e, Effect::Safety(SafetyEffect::StorePlan { .. })))
                .count(),
            usize::from(i + 1 < count)
        );
    }
    engine
}

/// L6/A1: local endpoint/channel names may repeat on distinct device handles. Every declared
/// watchdog must fit the connection's eight slots; the ninth is refused before any write.
#[test]
fn eight_watchdog_devices_fit_and_the_ninth_is_refused_without_dropping_one() {
    for count in [8, 9] {
        let mut engine = watchdog_devices(count, &[]);
        let out = arm(&mut engine, request());
        if count == 9 {
            assert_eq!(refusal(&out), Some("kick_capacity"));
            assert!(!out.iter().any(|e| matches!(e, Effect::Call { .. })));
        } else {
            assert!(out.iter().any(|e| matches!(e, Effect::Call { .. })));
            assert_eq!(refusal(&out), None);
            // A1 K11: only device0 has acknowledged watchdog arm. device1's
            // prior read is already pending when the first periodic kick is due.
            let out = answer(&mut engine, out, "watchdog_state", watchdog(0));
            let out = answer(&mut engine, out, "arm", Vec::new());
            assert!(
                !out.iter()
                    .any(|e| matches!(e, Effect::Safety(SafetyEffect::Kick { .. })))
            );
            let out = answer(&mut engine, out, "watchdog_state", watchdog(2));
            assert!(!armed(&out));
            assert!(
                out.iter()
                    .any(|e| matches!(e,Effect::Call {call,..} if call.role() == &name("supply1")))
            );
            for out in [
                out,
                send(
                    &mut engine,
                    SafetyInput::Wake {
                        now: Nanos(250_000_000),
                    },
                ),
            ] {
                let devices = out
                    .iter()
                    .filter_map(|e| match e {
                        Effect::Safety(SafetyEffect::Kick { device }) => Some(device.clone()),
                        _ => None,
                    })
                    .collect::<Vec<_>>();
                assert_eq!(devices, vec![name("device0")]);
            }
        }
    }
}

pub(super) fn kicked_devices(effects: &[Effect]) -> Vec<&str> {
    effects
        .iter()
        .filter_map(|effect| match effect {
            Effect::Safety(SafetyEffect::Kick { device }) => Some(device.as_str()),
            _ => None,
        })
        .collect()
}

/// N2: explicit device approval grants kicks only after the whole arm succeeds.
#[test]
fn unreadable_watchdog_is_kicked_from_arm_completion_onward() {
    for period in [2, 3] {
        let mut engine = watchdog_devices(2, &[0]);
        let mut approved = request();
        approved.approve_unreadable_protection = vec![name("device0")];
        let out = arm(&mut engine, approved);
        assert!(kicked_devices(&out).is_empty());
        let out = answer(&mut engine, out, "arm", Vec::new());
        assert!(!armed(&out));
        assert!(kicked_devices(&out).is_empty());
        let out = answer(&mut engine, out, "watchdog_state", watchdog(0));
        let out = answer(&mut engine, out, "arm", Vec::new());
        assert!(kicked_devices(&out).is_empty());
        let out = answer(&mut engine, out, "watchdog_state", watchdog(period));
        if period == 3 {
            // The second device exceeded the bound. Complete each queued restoration.
            assert!(!armed(&out));
            assert!(kicked_devices(&out).is_empty());
            let out = answer(&mut engine, out, "arm", Vec::new());
            let out = answer(&mut engine, out, "watchdog_state", watchdog(2));
            let out = answer(&mut engine, out, "arm", Vec::new());
            assert_eq!(refusal(&out), Some("protection_unconfirmed"));
            let due = send(
                &mut engine,
                SafetyInput::Wake {
                    now: Nanos(250_000_000),
                },
            );
            assert!(kicked_devices(&out).is_empty());
            assert!(kicked_devices(&due).is_empty());
            continue;
        }
        let index = out.iter().position(|e| matches!(e, Effect::Record(EventBody::Arm(a)) if a.state == ArmState::Armed && a.reason.as_ref().and_then(|d| d.text.as_deref()).is_some_and(|text| text.contains("supply0.arm: readback=not_checked; device_approved")))).expect("armed with explicit unchecked readback");
        assert_eq!(kicked_devices(&out[..index]), ["device1"]);
        assert_eq!(kicked_devices(&out[index + 1..]), ["device0"]);
        let early = send(
            &mut engine,
            SafetyInput::Wake {
                now: Nanos(249_999_999),
            },
        );
        assert!(kicked_devices(&early).is_empty());
        for now in [Nanos(250_000_000), Nanos(500_000_000)] {
            let due = send(&mut engine, SafetyInput::Wake { now });
            assert_eq!(kicked_devices(&due), ["device0", "device1"]);
        }
    }
}

/// A2: ordinary calls cannot impersonate arming. A declared safety command remains callable
/// without authority only at the required verification level; observations remain readable.
#[test]
fn an_unarmed_session_refuses_setpoint_and_energize_before_precondition_reads() {
    for (line, permitted) in [
        ("main.set voltage=12V limit=2A", false),
        ("main.on", false),
        ("main.off", true),
        ("expect main.output == off", true),
    ] {
        for verified in [false, true] {
            let mut description = description();
            if !verified {
                description.devices[0].verification.clear();
            }
            let text = format!("uses supply main\n\ntest Unarmed\n  {line}\n");
            let mut engine = opened_in(engine_for(&text), description.clone());
            let out = engine
                .handle(Input::Started {
                    now: Nanos(0),
                    opened: description.devices.remove(0).roles,
                })
                .unwrap();
            let allowed = permitted && (verified || line.starts_with("expect"));
            assert_eq!(
                out.iter().any(|e| matches!(e, Effect::Call { .. })),
                allowed,
                "{line} verified={verified}: {out:?}"
            );
            if !allowed {
                assert!(out.iter().any(|e| matches!(e, Effect::Record(EventBody::Action(action)) if matches!(action.outcome, hbs_record::ActionOutcome::Refused(hbs_record::RefusalError::EffectRefused { .. })))));
            }
        }
    }
}

/// A1 F3/F5: a verified watchdog keeps serving the active wait past idle expiry;
/// a later rejected kick retains its original detail before any pending call exists.
#[test]
fn active_wait_outlives_idle_deadline_and_preserves_a_kick_refusal() {
    let mut engine = ready_for(
        "uses supply main

test Long
  wait 600s
  main.off
",
    );
    let out = engine
        .handle(Input::Started {
            now: Nanos(0),
            opened: description().devices.remove(0).roles,
        })
        .unwrap();
    assert!(out.iter().any(|e| matches!(e, Effect::WaitUntil { .. })));
    let now = Nanos(301_000_000_000);
    let out = send(&mut engine, SafetyInput::Wake { now });
    assert!(
        !out.iter().any(
            |e| matches!(e,Effect::Record(EventBody::Arm(a)) if a.state == ArmState::Disarmed)
        )
    );
    assert!(out.iter().any(
        |e| matches!(e,Effect::Safety(SafetyEffect::Kick {device}) if *device == name("psu"))
    ));
    let cause = hbs_schema::Detail {
        kind: "kick_io".to_owned(),
        text: Some("EXAMPLE0001".to_owned()),
    };
    let out = send(
        &mut engine,
        SafetyInput::KickRejected {
            now,
            device: name("psu"),
            detail: cause.clone(),
        },
    );
    assert!(out.iter().any(|e|matches!(e,Effect::Record(EventBody::Ladder(l)) if l.step == hbs_record::LadderStep::Safe && l.detail.as_ref() == Some(&cause))));
    assert!(out.iter().any(
        |e| matches!(e,Effect::Safety(SafetyEffect::Safe {device,..}) if *device == name("psu"))
    ));
}

/// A1 F6: driver admission alone cannot authorize protection writes for an unverified type.
#[test]
fn a_type_without_a_verified_product_owner_cannot_write_during_arming() {
    let standard = std_registry_declared();
    let registry =
        hbs_catalog::Registry::new(standard.types().to_vec(), standard.units().clone()).unwrap();
    let dut = dut_ecu_a();
    let plan = crate::stage_two::runnable(
        &["uses supply main

test Power
  main.off
"],
        &registry,
        &dut,
    );
    let engine = Engine::new(
        plan,
        Arc::new(registry),
        Arc::new(dut),
        fixtures::rehearsal_config(1000),
    )
    .unwrap();
    let mut engine = opened_in(engine, description());
    let out = arm(&mut engine, request());
    assert_eq!(refusal(&out), Some("pack_not_allowed"));
    assert!(!out.iter().any(|e| matches!(e, Effect::Call { .. })));
}

/// A1 K10/K12: two physical channels of device A must have one common start,
/// and a shared connection needs a complete, contiguous declared ordering.
#[test]
fn multichannel_admission_and_plan_delays_use_physical_devices() {
    for (order, accepted) in [
        (vec![], false),
        (vec!["a2", "a1"], false),
        (vec!["a1", "b", "a2"], false),
        (vec!["a2", "a1", "b"], true),
        (vec!["b", "a2", "a1"], true),
    ] {
        let registry = std_registry_declared();
        let mut dut = dut_ecu_a();
        let role = dut
            .roles
            .iter()
            .find(|r| r.name == name("main"))
            .unwrap()
            .clone();
        dut.roles = ["a1", "a2", "b"]
            .map(|s| {
                let mut next = role.clone();
                next.name = name(s);
                next
            })
            .to_vec();
        dut.safe_order = (!order.is_empty()).then(|| order.iter().map(|s| name(s)).collect());
        let text = "uses supply a1
uses supply a2
uses supply b

test Order
  a1.on
  b.on
  a2.on
";
        let plan = crate::stage_two::runnable(&[text], &registry, &dut);
        let mut engine = Engine::new(
            plan,
            Arc::new(registry),
            Arc::new(dut),
            fixtures::rehearsal_config(1000),
        )
        .unwrap();
        let mut session = description();
        let mut second = session.devices[0].clone();
        second.name = name("device_b");
        second.roles[0].role = name("b");
        let a = &mut session.devices[0];
        a.name = name("device_a");
        a.roles[0].role = name("a1");
        let mut a2 = a.roles[0].clone();
        a2.role = name("a2");
        a2.channels = vec!["2".into()];
        a.roles.push(a2);
        session.devices.push(second);
        let response = engine.handle(Input::Safety(Box::new(SafetyInput::SessionOpened {
            now: Nanos(0),
            session,
        })));
        if !accepted {
            assert!(
                matches!(response, Err(EngineError::SafeOrderRefused(ref item))
                    if item.kind == if order.len() == 3 { "safe_order_interleaved" } else { "safe_order_incomplete" }),
                "{order:?}"
            );
            continue;
        }
        let out = response.unwrap();
        let delay_a = if order[0] == "b" { 11_100 } else { 0 };
        let delay_b = if order[0] == "b" { 0 } else { 11_100 };
        let entries = out
            .iter()
            .find_map(|e| match e {
                Effect::Safety(SafetyEffect::StorePlan {
                    device, entries, ..
                }) if *device == name("device_a") => Some(entries),
                _ => None,
            })
            .unwrap();
        assert_eq!(
            entries
                .iter()
                .map(|e| (e.channel.as_str(), e.delay_ms))
                .collect::<Vec<_>>(),
            [("2", delay_a), ("1", delay_a)]
        );
        let out = send(
            &mut engine,
            SafetyInput::PlanStored {
                now: Nanos(0),
                device: name("device_a"),
                revision: 1,
                outcome: ExchangeOutcome::Done,
            },
        );
        assert!(out.iter().any(|e|matches!(e,Effect::Safety(SafetyEffect::StorePlan{device,entries,..}) if *device==name("device_b") && entries.len()==1 && entries[0].delay_ms==delay_b)));
    }
}

#[test]
fn two_endpoints_may_reuse_a_channel_but_never_a_physical_address_or_another_roles_evidence() {
    for duplicate in [false, true] {
        let registry = std_registry_declared();
        let mut profile = dut_ecu_a();
        let mut original = profile
            .roles
            .iter()
            .find(|r| r.name == name("main"))
            .unwrap()
            .clone();
        original.name = name("first");
        let mut second = original.clone();
        second.name = name("second");
        profile.roles = vec![original, second];
        profile.safe_order = Some(vec![name("second"), name("first")]);
        let plan = crate::stage_two::runnable(
            &["uses supply first\nuses supply second\n\ntest Both\n  first.on\n  second.on\n"],
            &registry,
            &profile,
        );
        let mut engine = Engine::new(
            plan,
            Arc::new(registry),
            Arc::new(profile),
            fixtures::rehearsal_config(1000),
        )
        .unwrap();
        let mut s = description();
        let mut a = s.devices[0].roles[0].clone();
        a.role = name("first");
        a.endpoint = "left".into();
        let mut b = a.clone();
        b.role = name("second");
        if !duplicate {
            b.endpoint = "right".into();
        }
        s.devices[0].roles = vec![a, b];
        let opened = engine.handle(Input::Safety(Box::new(SafetyInput::SessionOpened {
            now: Nanos(0),
            session: s,
        })));
        if duplicate {
            assert!(opened.is_err());
            continue;
        }
        let out = opened.unwrap();
        let plans: Vec<_> = out
            .iter()
            .filter_map(|e| {
                if let Effect::Safety(SafetyEffect::StorePlan {
                    device,
                    revision,
                    entries,
                }) = e
                {
                    Some((device, revision, entries))
                } else {
                    None
                }
            })
            .collect();
        assert_eq!(plans.len(), 1);
        let (device, revision, entries) = plans[0];
        assert_eq!((device.as_str(), *revision), ("psu", 1));
        assert_eq!(
            entries
                .iter()
                .map(|e| (e.endpoint.as_str(), e.channel.as_str(), e.target.as_str()))
                .collect::<Vec<_>>(),
            [("right", "1", "off"), ("left", "1", "off")]
        );
        let stored = send(
            &mut engine,
            SafetyInput::PlanStored {
                now: Nanos(0),
                device: name("psu"),
                revision: 1,
                outcome: ExchangeOutcome::Done,
            },
        );
        let roles: Vec<_> = stored
            .iter()
            .filter_map(|e| {
                if let Effect::Record(EventBody::SafePlan(p)) = e {
                    Some((p.role.as_str(), p.plan.len(), p.plan[0].channel.as_str()))
                } else {
                    None
                }
            })
            .collect();
        assert_eq!(roles, [("first", 1, "1"), ("second", 1, "1")]);
        let now = Nanos(0);
        let at = TimeSpan {
            start: now,
            end: now,
        };
        let effects = send(
            &mut engine,
            SafetyInput::Control {
                now,
                control: SessionControl::Safety,
            },
        );
        assert!(effects.iter().any(|e| matches!(e, Effect::Safety(SafetyEffect::Safe { device, .. }) if device == &name("psu"))));
        let missed = hbs_schema::Detail {
            kind: "fixture_missing".into(),
            text: None,
        };
        let effects = send(
            &mut engine,
            SafetyInput::Safed {
                device: name("psu"),
                outcome: ExchangeOutcome::Done,
                at,
                channels: vec![
                    SessionSafeResult {
                        endpoint: "right".into(),
                        channel: "1".into(),
                        commanded: Some(false),
                        reason: Some(missed.clone()),
                    },
                    SessionSafeResult {
                        endpoint: "left".into(),
                        channel: "1".into(),
                        commanded: Some(true),
                        reason: None,
                    },
                ],
            },
        );
        let records: Vec<_> = effects
            .iter()
            .filter_map(|effect| {
                if let Effect::Record(EventBody::Safe(event)) = effect {
                    Some((event.role.clone(), event.channels.clone()))
                } else {
                    None
                }
            })
            .collect();
        assert_eq!(records.len(), 2);
        for ((role, channels), (expected, sent, why)) in records
            .into_iter()
            .zip([("first", true, None), ("second", false, Some(missed))])
        {
            assert_eq!(role, name(expected));
            assert_eq!(channels.len(), 1);
            assert_eq!(
                (
                    channels[0].channel.as_str(),
                    channels[0].commanded,
                    &channels[0].reason
                ),
                ("1", Some(sent), &why)
            );
        }
        let mut pending = std::collections::VecDeque::from(effects);
        let mut read_roles = Vec::new();
        let mut confirmed = Vec::new();
        while let Some(effect) = pending.pop_front() {
            let response = match effect {
                Effect::Call { call, .. } => {
                    let call = call.into_parts();
                    assert_eq!(call.member, name("output"));
                    read_roles.push(call.role.clone());
                    let state = if call.role == name("first") {
                        "off"
                    } else {
                        "on"
                    };
                    Input::Reply {
                        serial: call.serial,
                        at,
                        reply: CallReply::Done {
                            values: vec![field("output", Value::Word(name(state)))],
                        },
                    }
                }
                Effect::Safety(SafetyEffect::Journal {
                    serial,
                    channel,
                    change,
                    ..
                }) => {
                    if change == JournalChange::Settle(JournalSettlement::Confirmed) {
                        assert_eq!(
                            (channel.endpoint.as_str(), channel.channel.as_str()),
                            ("left", "1")
                        );
                    }
                    Input::Safety(Box::new(SafetyInput::JournalResult {
                        now,
                        serial,
                        result: Ok(()),
                    }))
                }
                Effect::Record(EventBody::EndState(end))
                    if end.state == hbs_record::EndState::Confirmed =>
                {
                    confirmed.push((end.role, end.channel));
                    continue;
                }
                _ => continue,
            };
            pending.extend(engine.handle(response).unwrap());
        }
        assert_eq!(read_roles, [name("first"), name("second")]);
        assert_eq!(confirmed, [(name("first"), "1".into())]);
    }
}
mod end_request;
mod interactive_faults;
mod manual;

pub(super) fn interactive_wait() -> (Engine, hbs_plan::RunnablePlan) {
    let registry = std_registry_declared();
    let mut profile = dut_ecu_a();
    profile.roles.retain(|r| r.name == name("main"));
    profile.safe_order = Some(vec![name("main")]);
    profile.identify.clear();
    let plan = crate::stage_two::runnable(
        &["uses supply main\n\ntest Wait\n  wait 1ms\n"],
        &registry,
        &profile,
    );
    let engine = Engine::bench_session(
        Arc::new(registry),
        Arc::new(profile),
        fixtures::rehearsal_config(1000),
    )
    .unwrap_or_else(|error| panic!("interactive bench fixture: {error:?}"));
    (engine, plan)
}
#[test]
fn idle_bench_binds_its_actual_roles_before_test_selection_and_deadline_fences_start() {
    let (mut engine, plan) = interactive_wait();
    assert!(engine.select_bench_run(plan.clone()).is_err());
    engine = opened_in(engine, description());
    assert!(engine.select_bench_run(plan.clone()).is_err());
    arm_with_readback(&mut engine, Nanos(50));
    assert!(
        engine
            .handle(Input::Started {
                now: Nanos(51),
                opened: description().devices.remove(0).roles
            })
            .is_err()
    );
    engine.select_bench_run(plan.clone()).unwrap();
    assert!(engine.select_bench_run(plan).is_err());
    let due = Nanos(300_000_000_050);
    assert_idle_expiry(&start_test(&mut engine, due), due);
}

#[test]
fn continuing_on_the_same_open_bench_requires_a_direct_confirmed_channel_end() {
    for (readback, expected) in [
        ("off", hbs_record::EndState::Confirmed),
        ("on", hbs_record::EndState::Unknown),
    ] {
        let (engine, plan) = interactive_wait();
        let mut engine = opened_in(engine, description());
        arm_with_readback(&mut engine, Nanos(0));
        engine
            .select_verified_bench_run(plan.clone(), digest('b'))
            .unwrap();
        assert!(
            engine
                .permit_binding(Nanos(0), &request(), 200, false, Some(&digest('b')))
                .is_err()
        );
        assert!(engine.return_to_bench().is_err());
        let initial = start_test(&mut engine, Nanos(0));
        let (now, ends) = finish_and_read_each_role(&mut engine, initial, &["out"], |_| readback);
        assert_eq!(ends, vec![(name("main"), "1".into(), expected)]);
        assert!(engine.is_finished());
        let idle = engine.return_to_bench().unwrap();
        assert!(!engine.is_finished());
        assert_eq!(
            idle.iter()
                .any(|e| matches!(e, Effect::Safety(SafetyEffect::WakeAt { .. }))),
            readback == "off"
        );
        assert_eq!(
            engine
                .permit_binding(now, &request(), 200, false, Some(&digest('b')))
                .is_ok(),
            readback == "off"
        );
        assert!(
            engine
                .permit_binding(now, &request(), 200, false, Some(&digest('c')))
                .is_err()
        );
        assert_eq!(engine.select_bench_run(plan).is_ok(), readback == "off");
    }
}

#[test]
fn issuing_a_permit_binds_only_a_fresh_human_approval_and_every_live_power_role() {
    let (engine, _) = interactive_wait();
    let mut description = description();
    description.devices[0].declared_groups.clear();
    description.devices[0].roles[0].groups.clear();
    let mut engine = opened_in(engine, description.clone());
    let approval = request();
    let check = |e: &Engine, at, approval: &ArmRequest, utc, exception| {
        e.permit_binding(Nanos(at), approval, utc, exception, None)
    };
    assert_eq!(
        check(&engine, 0, &approval, 200, true).unwrap_err().kind,
        "arm_authority_missing"
    );
    assert!(armed(&arm(&mut engine, approval.clone())));
    assert_eq!(
        check(&engine, 0, &approval, 200, false).unwrap_err().kind,
        "permit_watchdog_missing"
    );
    let expected = PermitBinding {
        bench: description.bench,
        profile: description.profile,
        fingerprint: digest('a'),
        identities: vec![SessionIdentity {
            device: name("psu"),
            state: hbs_bench::IdentityState::NotDeclared,
            reported: ReportedIdentity::NoQuery,
        }],
        test_bundle: None,
    };
    assert_eq!(
        check(&engine, 0, &approval, 101, true),
        Ok(expected.clone())
    );
    assert_eq!(check(&engine, 0, &approval, 86_500, true), Ok(expected));
    for end in [86_501, i64::MAX] {
        assert_eq!(
            check(&engine, 0, &approval, end, true).unwrap_err().kind,
            "permit_lifetime_exceeded"
        );
    }
    assert_eq!(
        check(&engine, 0, &approval, 100, true).unwrap_err().kind,
        "permit_expired"
    );
    let mut different = approval.clone();
    different.fingerprint = digest('f');
    assert_eq!(
        check(&engine, 0, &different, 101, true).unwrap_err().kind,
        "fingerprint_mismatch"
    );
    different = approval.clone();
    different.human_requested = false;
    assert_eq!(
        check(&engine, 0, &different, 101, true).unwrap_err().kind,
        "arm_authority_missing"
    );
    assert_eq!(
        check(&engine, 300_000_000_000, &approval, 101, true)
            .unwrap_err()
            .kind,
        "arm_authority_missing"
    );
}

#[test]
fn arm_preview_uses_the_actual_stored_budget_and_guard_values_without_committing_an_approval() {
    for (readback, verified) in [(true, true), (false, true), (true, false)] {
        let mut session = description();
        session.devices[0].protection_readback = readback;
        if !verified {
            session.devices[0].verification.clear();
        }
        let mut engine = opened(session);
        let preview = engine.bench_arm_preview().unwrap();
        assert_eq!(preview.order, vec![name("main")]);
        let device = &preview.devices[0];
        assert_eq!(
            (&device.device, device.stored, &device.worst_safe_ms),
            (&name("psu"), true, &Ok(11100))
        );
        assert_eq!(
            (device.unreadable_protection, device.unverified_safety),
            (!readback, !verified)
        );
        let checks = preview.desired.unwrap();
        for (verb, value, reading) in [
            ("set_ovp", volts(16, 0), "protection_state"),
            ("set_ocp", amps(3, 0), "protection_state"),
            ("arm", seconds(2, 0), "watchdog_state"),
        ] {
            let check = checks.iter().find(|p| p.verb == name(verb)).unwrap();
            assert_eq!(check.requested[0].1, Value::Quantity(value));
            assert_eq!(check.readback, readback.then(|| name(reading)));
        }
        let effects = send(
            &mut engine,
            SafetyInput::Arm {
                now: Nanos(0),
                request: request(),
            },
        );
        if readback && verified {
            assert!(effects.iter().any(|e| matches!(e, Effect::Call { .. })));
        } else {
            assert_eq!(refusal(&effects), Some("device_approval_missing"));
            assert!(!effects.iter().any(|e| matches!(e, Effect::Call { .. })));
        }
    }
}

#[test]
fn an_interactively_accepted_device_exception_cannot_be_stored_for_an_unattended_run() {
    for (readback, verified) in [(false, true), (true, false)] {
        let (engine, _) = interactive_wait();
        let mut spec = description();
        let device = &mut spec.devices[0];
        device.roles[0].groups.clear();
        device.declared_groups.clear();
        device.protection_readback = readback;
        if !verified {
            device.verification.clear();
        }
        let mut engine = opened_in(engine, spec);
        let mut approved = request();
        if !readback {
            approved.approve_unreadable_protection.push(name("psu"));
        }
        if !verified {
            approved.approve_unverified_safety.push(name("psu"));
        }
        assert!(armed(&arm(&mut engine, approved.clone())));
        for approval in [&approved, &request()] {
            let e = engine
                .permit_binding(Nanos(0), approval, 101, true, None)
                .unwrap_err();
            assert_eq!(e.kind, "device_approval_missing");
            assert!(e.text.unwrap().contains("psu"));
        }
    }
}

#[test]
fn a_confirmed_watchdog_only_covers_the_supply_on_its_own_device() {
    let (engine, _) = interactive_wait();
    let mut covered = opened_in(engine, description());
    arm_with_readback(&mut covered, Nanos(0));
    assert!(
        covered
            .permit_binding(Nanos(0), &request(), 101, false, None)
            .is_ok()
    );

    for unguarded in 0..2 {
        let mut bench = watchdog_fixture(2, &[], Some(unguarded));
        let out = arm(&mut bench, request());
        let out = answer(&mut bench, out, "watchdog_state", watchdog(0));
        let out = answer(&mut bench, out, "arm", vec![]);
        let out = answer(&mut bench, out, "watchdog_state", watchdog(2));
        assert!(armed(&out));
        let denied = bench
            .permit_binding(Nanos(0), &request(), 101, false, None)
            .unwrap_err();
        assert_eq!(denied.kind, "permit_watchdog_missing");
        assert_eq!(
            denied.text,
            Some(format!("supply{unguarded}: device{unguarded}"))
        );
        assert!(
            bench
                .permit_binding(Nanos(0), &request(), 101, true, None)
                .is_ok()
        );
    }
}

#[test]
fn interactive_debug_keep_replaces_the_deadline_and_a_step_at_expiry_only_starts_safety() {
    use hbs_schema::{ScopeSeg, StepRef};
    let (engine, plan) = interactive_wait();
    let mut engine = opened_in(engine, description());
    arm_with_readback(&mut engine, Nanos(0));
    engine.select_bench_run(plan).unwrap();
    let step = StepRef {
        input: crate::stage_two::file(0),
        line: 4,
        path: vec![ScopeSeg::File, ScopeSeg::Test(1)],
    };
    engine.configure_debug(vec![step.clone()], false).unwrap();
    let effects = start_test(&mut engine, Nanos(2));
    let held = engine.debug_position().unwrap();
    assert_eq!(
        (held.state, held.clock, held.step.as_ref(), held.until),
        (
            DebugPhase::AtBreakpoint,
            ClockName::Engine,
            Some(&step),
            Some(Nanos(60_000_000_002))
        )
    );
    assert!(
        !effects
            .iter()
            .any(|e| matches!(e, Effect::Call { .. } | Effect::WaitUntil { .. }))
    );
    let command = |now, token, action| Input::Debug {
        now: Nanos(now),
        token,
        action: Box::new(action),
    };
    let kept = engine
        .handle(command(20, held.token, DebugAction::KeepPaused))
        .unwrap();
    let due = Nanos(60_000_000_020);
    assert!(kept.iter().any(|e|matches!(e,Effect::Record(EventBody::Pause(p)) if p.action==hbs_record::PauseAction::Kept && p.clock==ClockName::Engine && p.until==Some(due))));
    let fresh = engine.debug_position().unwrap();
    assert!(fresh.token > held.token);
    assert_eq!((fresh.at, fresh.until), (Nanos(20), Some(due)));
    assert!(matches!(
        engine.handle(command(21, held.token, DebugAction::StepIn)),
        Err(EngineError::DebugRejected { .. })
    ));
    let expired = engine
        .handle(command(due.0, fresh.token, DebugAction::StepIn))
        .unwrap();
    assert_eq!(expired.iter().filter(|e|matches!(e,Effect::Record(EventBody::Arm(a)) if a.state==ArmState::Disarmed && a.at==due && a.reason.as_ref().is_some_and(|r|r.kind=="pause_expired"))).count(),1);
    assert!(expired.iter().any(
        |e| matches!(e,Effect::Safety(SafetyEffect::Safe{device,..}) if *device==name("psu"))
    ));
    assert!(!expired.iter().any(|e| matches!(
        e,
        Effect::WaitUntil { .. } | Effect::Call { .. } | Effect::Record(EventBody::Wait(_))
    )));
    assert_eq!(
        engine.debug_position().unwrap().state,
        DebugPhase::StopRequested
    );
}

#[test]
fn a_human_can_arm_a_development_device_but_cannot_issue_a_permit_for_it() {
    let (engine, _) = interactive_wait();
    let mut spec = description();
    spec.devices[0].pack_state = PackState::Development;
    let mut engine = opened_in(engine, spec);
    arm_with_readback(&mut engine, Nanos(0));
    for bypass_watchdog in [false, true] {
        let refusal = engine
            .permit_binding(Nanos(0), &request(), 101, bypass_watchdog, None)
            .unwrap_err();
        assert_eq!(refusal.kind, "pack_not_allowed");
        // FR-FNA-28: record text in English like the refusal's other details.
        assert!(refusal.text.unwrap().contains("a pack in development"));
    }
}

#[test]
fn held_bench_position_expires_without_operator_input_and_all_loss_paths_start_safety() {
    for fault in ["expiry", "heartbeat", "eof", "adapter", "record"] {
        let (engine, plan) = interactive_wait();
        let mut engine = opened_in(engine, description());
        arm_with_readback(&mut engine, Nanos(0));
        engine.select_bench_run(plan).unwrap();
        let step = hbs_schema::StepRef {
            input: crate::stage_two::file(0),
            line: 4,
            path: vec![hbs_schema::ScopeSeg::File, hbs_schema::ScopeSeg::Test(1)],
        };
        engine.configure_debug(vec![step.clone()], false).unwrap();
        let begun = start_test(&mut engine, Nanos(2));
        let held = engine.debug_position().unwrap();
        assert_eq!(held.step.as_ref(), Some(&step));
        let due = held.until.unwrap();
        assert!(
            begun
                .iter()
                .any(|e| matches!(e, Effect::Safety(SafetyEffect::WakeAt { at }) if *at==due)),
            "{begun:?}"
        );
        let now = if fault == "expiry" { due } else { Nanos(3) };
        let detail = hbs_schema::Detail {
            kind: "injected".into(),
            text: Some("EXAMPLE_FAULT".into()),
        };
        let signal = match fault {
            "expiry" => SafetyInput::Wake { now },
            "heartbeat" => SafetyInput::ControlLost {
                now,
                reason: hbs_record::ControlLoss::HeartbeatExpired,
            },
            "eof" => SafetyInput::ControlLost {
                now,
                reason: hbs_record::ControlLoss::Eof,
            },
            "adapter" => SafetyInput::ConnectionFailed {
                now,
                connection: name("c1"),
                outstanding: Outstanding::None,
                failure: ConnectionFailure::Closed,
                detail: detail.clone(),
            },
            _ => SafetyInput::RecordFailed { now, detail },
        };
        assert!(
            !begun
                .iter()
                .any(|e| matches!(e, Effect::Call { .. } | Effect::WaitUntil { .. }))
        );
        let effects = send(&mut engine, signal);
        assert!(engine.bench_idle_deadline().is_none());
        assert!(
            !effects.iter().any(|e| matches!(
                e,
                Effect::Call { .. } | Effect::WaitUntil { .. } | Effect::Record(EventBody::Wait(_))
            )),
            "{fault}: {effects:?}"
        );
        if fault == "adapter" {
            assert!(effects.iter().any(|e|matches!(e,Effect::Record(EventBody::Connection(c)) if c.action==hbs_record::ConnectionAction::Lost && c.detail.as_ref().is_some_and(|d|d.kind=="injected"))));
            assert!(effects.iter().any(|e| matches!(
                e,
                Effect::Safety(SafetyEffect::EndAdapter { .. } | SafetyEffect::WakeAt { .. })
            )));
        } else {
            assert!(effects.iter().any(|e|matches!(e,Effect::Safety(SafetyEffect::Safe{device,..}) if device==&name("psu"))),"{fault}: {effects:?}");
        }
        match fault {
            "record"=>assert!(!effects.iter().any(|e|matches!(e,Effect::Record(_)))),
            "expiry"=>assert!(effects.iter().any(|e|matches!(e,Effect::Record(EventBody::Arm(a)) if a.at==due && a.reason.as_ref().is_some_and(|d|d.kind=="pause_expired")))),
            "heartbeat"|"eof"=>assert!(effects.iter().any(|e|matches!(e,Effect::Record(EventBody::ControlLost(loss)) if loss.at==now && loss.reason==if fault=="eof" {hbs_record::ControlLoss::Eof} else {hbs_record::ControlLoss::HeartbeatExpired}))),
            _=>{}
        }
        assert!(
            engine
                .handle(Input::Debug {
                    now,
                    token: held.token,
                    action: Box::new(DebugAction::Continue)
                })
                .is_err(),
            "{fault}"
        );
    }
}

fn finish_and_read_each_role(
    engine: &mut Engine,
    initial: Vec<Effect>,
    endpoints: &[&str],
    readback: impl Fn(&hbs_schema::Name) -> &'static str,
) -> (Nanos, Vec<(hbs_schema::Name, String, hbs_record::EndState)>) {
    let mut effects: std::collections::VecDeque<_> = initial.into();
    let mut now = Nanos(0);
    let mut ends = Vec::new();
    let mut confirmed_reads = 0;
    let mut wake = None;
    for _ in 0..100 {
        let Some(effect) = effects.pop_front() else {
            if engine.is_finished() {
                break;
            }
            now = wake
                .take()
                .unwrap_or_else(|| panic!("safety ladder has no scheduled wake"));
            effects.extend(send(engine, SafetyInput::Wake { now }));
            continue;
        };
        let at = TimeSpan {
            start: now,
            end: now,
        };
        let input = match effect {
            Effect::WaitUntil { at } => {
                now = at;
                Input::TimeReached { now }
            }
            Effect::Safety(SafetyEffect::Safe { device, .. }) => {
                Input::Safety(Box::new(SafetyInput::Safed {
                    device,
                    outcome: ExchangeOutcome::Done,
                    channels: endpoints
                        .iter()
                        .map(|id| SessionSafeResult {
                            endpoint: (*id).into(),
                            channel: "1".into(),
                            commanded: Some(true),
                            reason: None,
                        })
                        .collect(),
                    at,
                }))
            }
            Effect::Call { call, .. } => {
                let call = call.into_parts();
                assert_eq!(call.member.as_str(), "output");
                assert_eq!(call.cause, CallCause::SafeConfirm);
                confirmed_reads += 1;
                let mut sample = field("output", Value::Word(name(readback(&call.role))));
                sample.t = TimeInterval {
                    earliest: Some(now),
                    latest: now,
                };
                Input::Reply {
                    serial: call.serial,
                    reply: CallReply::Done {
                        values: vec![sample],
                    },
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
            Effect::Record(EventBody::EndState(end)) => {
                ends.push((end.role, end.channel, end.state));
                continue;
            }
            Effect::Safety(SafetyEffect::WakeAt { at }) => {
                wake = Some(at);
                continue;
            }
            Effect::Safety(SafetyEffect::EndAdapter { connection, .. }) => {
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
                    outcome: ExchangeOutcome::AdapterRejected {
                        detail: hbs_schema::Detail {
                            kind: "unavailable".into(),
                            text: None,
                        },
                    },
                    devices: Vec::new(),
                }))
            }
            Effect::Safety(SafetyEffect::Cancel { .. })
            | Effect::Record(_)
            | Effect::Safety(SafetyEffect::Kick { .. })
            | Effect::Finished(_) => continue,
            effect => panic!("unexpected effect: {effect:?}"),
        };
        effects.extend(
            engine
                .handle(input)
                .unwrap_or_else(|e| panic!("safety readback: {e:?}")),
        );
    }
    assert_eq!(confirmed_reads, endpoints.len());
    (now, ends)
}

#[test]
fn another_endpoints_readback_cannot_authorize_the_next_run_on_the_same_bench() {
    for right in ["off", "on"] {
        let registry = std_registry_declared();
        let mut profile = dut_ecu_a();
        let mut first = profile
            .roles
            .iter()
            .find(|r| r.name == name("main"))
            .unwrap()
            .clone();
        first.name = name("first");
        let mut second = first.clone();
        second.name = name("second");
        profile.roles = vec![first, second];
        profile.identify.clear();
        profile.safe_order = Some(vec![name("second"), name("first")]);
        let plan = crate::stage_two::runnable(
            &["uses supply first\nuses supply second\n\ntest Both\n  wait 1ms\n"],
            &registry,
            &profile,
        );
        let mut engine = Engine::bench_session(
            Arc::new(registry),
            Arc::new(profile),
            fixtures::rehearsal_config(1000),
        )
        .unwrap();
        let mut session = description();
        let mut left = session.devices[0].roles[0].clone();
        left.role = name("first");
        left.endpoint = "left".into();
        let mut other = left.clone();
        other.role = name("second");
        other.endpoint = "right".into();
        let roles = vec![left, other];
        session.devices[0].roles = roles.clone();
        let effects = send(
            &mut engine,
            SafetyInput::SessionOpened {
                now: Nanos(0),
                session,
            },
        );
        assert!(effects.iter().any(|e|matches!(e,Effect::Safety(SafetyEffect::StorePlan{entries,..}) if entries.iter().map(|e|(e.endpoint.as_str(),e.channel.as_str())).collect::<Vec<_>>()==[("right","1"),("left","1")])));
        send(
            &mut engine,
            SafetyInput::PlanStored {
                now: Nanos(0),
                device: name("psu"),
                revision: 1,
                outcome: ExchangeOutcome::Done,
            },
        );
        let mut effects = arm(&mut engine, request());
        let mut watchdog_armed = false;
        for _ in 0..32 {
            if armed(&effects) {
                break;
            }
            let member = effects
                .iter()
                .find_map(|e| {
                    if let Effect::Call { call, .. } = e {
                        Some(call.parts().member.clone())
                    } else {
                        None
                    }
                })
                .expect("arming operation");
            let values = match member.as_str() {
                "protection_state" => protection(16, 3),
                "watchdog_state" => watchdog(if watchdog_armed { 2 } else { 0 }),
                "arm" => {
                    watchdog_armed = true;
                    vec![]
                }
                "set_ovp" | "set_ocp" => vec![],
                verb => panic!("unexpected arming operation {verb}"),
            };
            effects = answer(&mut engine, effects, member.as_str(), values);
        }
        assert!(armed(&effects), "{effects:?}");
        engine.select_bench_run(plan.clone()).unwrap();
        let initial = engine
            .handle(Input::Started {
                now: Nanos(0),
                opened: roles,
            })
            .unwrap();
        assert!(entered_test(&initial));
        let (_, ends) =
            finish_and_read_each_role(&mut engine, initial, &["right", "left"], |role| {
                if role.as_str() == "first" {
                    "off"
                } else {
                    right
                }
            });
        assert_eq!(ends.len(), 2);
        for (role, expected) in [
            ("first", hbs_record::EndState::Confirmed),
            (
                "second",
                if right == "off" {
                    hbs_record::EndState::Confirmed
                } else {
                    hbs_record::EndState::Unknown
                },
            ),
        ] {
            assert!(
                ends.contains(&(name(role), "1".into(), expected)),
                "{ends:?}"
            );
        }
        assert!(engine.is_finished());
        engine.return_to_bench().unwrap();
        assert_eq!(engine.select_bench_run(plan).is_ok(), right == "off");
    }
}
