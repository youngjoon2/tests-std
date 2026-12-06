#![cfg(test)]

use super::*;
use hbs_engine::*;
use hbs_record::{
    ArmState, Capability, CapabilityVerification, EventBody, JobCheck, VerificationLevel,
};
use hbs_schema::fixtures::{amps, digest, name, seconds, volts};
use hbs_schema::{ClockName, Nanos, Origin, TimeInterval, TimeSpan, Value};

#[path = "../console/tests/flow.rs"]
mod flow;

#[derive(Default)]
struct Port {
    journal: Vec<bool>,
    fail: bool,
}
impl PowerPort for Port {
    fn prevent_sleep(&mut self, armed: bool) -> Result<(), hbs_schema::language::LocalizedText> {
        self.journal.push(armed);
        if self.fail {
            Err(hbs_schema::human_text!(
                "EXAMPLE_POWER_FAILURE",
                "EXAMPLE_전원_실패"
            ))
        } else {
            Ok(())
        }
    }
}

fn observe(power: &mut Power<Port>, effects: &[Effect]) {
    for effect in effects {
        if let Effect::Record(body) = effect {
            power.recorded(body).unwrap();
        }
    }
}

fn field(field: &str, value: Value) -> Observed {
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

/// Catches sleep prevention before arming, failure to release it on suspend, and treating
/// an OS suspend notification as an ordinary stop that leaves the session armed.
#[test]
fn injected_suspend_disarms_the_rehearsal_and_releases_its_power_request() {
    let mut power = Power::<Port>::default();
    let mut engine = Engine::new(
        hbs_plan::fixtures::runnable_pass_s2(),
        Arc::new(hbs_catalog::fixtures::std_registry_declared()),
        Arc::new(hbs_bench::fixtures::dut_board_a()),
        fixtures::rehearsal_config(1000),
    )
    .unwrap();
    let description = SessionDescription {
        bench: name("example_bench"),
        profile: name("board_a"),
        fingerprint: digest('a'),
        test_bundle: None,
        connections: vec![SessionConnection {
            name: name("c1"),
            request_deadline_ms: 1000,
            eof_finish_ms: Some(5000),
            latency_bound_ms: Some(100),
            common_counter: true,
            job: JobCheck {
                connection: "c1".into(),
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
                channels: vec!["1".into()],
                ratings: Vec::new(),
                groups: vec![name("protection"), name("watchdog")],
            }],
            expected: Vec::new(),
            reported: hbs_bench::ReportedIdentity::NoQuery,
            declared_groups: vec![name("protection"), name("watchdog")],
            pack_state: hbs_catalog::PackState::Product,
            verification: vec![CapabilityVerification {
                capability: Capability::SafetyEof,
                level: VerificationLevel::SelfSimulated,
            }],
            health_declared: false,
            protection_readback: true,
        }],
    };
    let effects = engine
        .handle(Input::Safety(Box::new(SafetyInput::SessionOpened {
            now: Nanos(0),
            session: description,
        })))
        .unwrap();
    observe(&mut power, &effects);
    let effects = engine
        .handle(Input::Safety(Box::new(SafetyInput::PlanStored {
            now: Nanos(0),
            device: name("psu"),
            revision: 1,
            outcome: ExchangeOutcome::Done,
        })))
        .unwrap();
    observe(&mut power, &effects);
    assert!(power.port.journal.is_empty());
    let mut effects = engine
        .handle(Input::Safety(Box::new(SafetyInput::Arm {
            now: Nanos(0),
            request: ArmRequest {
                human_requested: true,
                permit: None,
                fingerprint: digest('a'),
                utc_seconds: 100,
                approve_unreadable_protection: Vec::new(),
                approve_unverified_safety: Vec::new(),
            },
        })))
        .unwrap();
    let mut watchdog = false;
    loop {
        observe(&mut power, &effects);
        if effects.iter().any(|effect| matches!(effect, Effect::Record(EventBody::Arm(arm)) if arm.state == ArmState::Armed)) { break; }
        let call = effects
            .into_iter()
            .find_map(|effect| {
                if let Effect::Call { call, .. } = effect {
                    Some(crate::link::Link::discard(call))
                } else {
                    None
                }
            })
            .expect("one arming call");
        assert_eq!(call.cause, CallCause::Arming);
        let values = match call.member.as_str() {
            "protection_state" => vec![
                field("voltage", Value::Quantity(volts(16, 0))),
                field("current", Value::Quantity(amps(3, 0))),
            ],
            "watchdog_state" => vec![
                field("state", Value::Word(name("armed"))),
                field(
                    "period",
                    Value::Quantity(seconds(if watchdog { 2 } else { 0 }, 0)),
                ),
            ],
            "arm" => {
                watchdog = true;
                Vec::new()
            }
            "set_ovp" | "set_ocp" => Vec::new(),
            other => panic!("unexpected declaration {other}"),
        };
        effects = engine
            .handle(Input::Reply {
                serial: call.serial,
                reply: CallReply::Done { values },
                at: TimeSpan {
                    start: Nanos(0),
                    end: Nanos(0),
                },
            })
            .unwrap();
    }
    assert_eq!(power.port.journal, [true]);
    let effects = engine
        .handle(crate::console_input(ConsoleSignal::Suspend, Nanos(1)).unwrap())
        .unwrap();
    observe(&mut power, &effects);
    assert_eq!(power.port.journal, [true, false]);
    assert!(effects.iter().any(|effect| matches!(effect, Effect::Record(EventBody::Arm(arm)) if arm.state == ArmState::Disarmed)));
    assert!(effects.iter().any(|effect| matches!(effect, Effect::Safety(SafetyEffect::Safe { device, .. }) if *device == name("psu"))));
}

#[test]
fn a_failed_power_request_is_not_remembered_as_success() {
    let mut power = Power {
        port: Port {
            fail: true,
            ..Port::default()
        },
        armed: false,
    };
    assert!(
        matches!(power.changed(true), Err(CliError::Control { words }) if words.english == "EXAMPLE_POWER_FAILURE")
    );
    assert!(!power.armed);
    power.port.fail = false;
    power.changed(true).unwrap();
    power.changed(true).unwrap();
    power.changed(false).unwrap();
    assert_eq!(power.port.journal, [true, true, false]);
}
