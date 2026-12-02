//! Contract 32a's session behavior and public boundaries.

mod arming;
mod control;
mod durability;
mod fault_positions;
mod fx_ask1;
mod fx_bench;
mod fx_d26;
mod fx_end;
mod fx_eng1;
mod fx_eng2;
mod fx_eng4;
mod fx_eng5;
mod fx_haltclk;
mod fx_port;
mod fx_stop;
mod images;
mod interruption;
mod ladder_positions;
mod late_results;
mod positions;
mod releases;
mod resource_positions;
mod suites;

use std::sync::Arc;

use hbs_bench::fixtures::dut_board_a;
use hbs_catalog::fixtures::registry_std;
use hbs_engine::*;
use hbs_plan::fixtures::runnable_pass;
use hbs_record::ControlLoss;
use hbs_schema::fixtures::{digest, name};
use hbs_schema::{ClockName, Nanos, Source};

use crate::harness::{config, detail, engine, point, started};

fn inputs() -> Vec<SafetyInput> {
    let now = Nanos(99);
    let mut inputs = vec![
        SafetyInput::PlanStored {
            now,
            device: name("example_device"),
            revision: 1,
            outcome: ExchangeOutcome::Done,
        },
        SafetyInput::Safed {
            device: name("example_device"),
            outcome: ExchangeOutcome::Done,
            channels: vec![SessionSafeResult {
                endpoint: "out".into(),
                channel: "1".to_owned(),
                commanded: None,
                reason: None,
            }],
            at: point(now),
        },
        SafetyInput::SessionOpened {
            now,
            session: SessionDescription {
                bench: name("example_bench"),
                profile: name("example_profile"),
                fingerprint: digest('a'),
                test_bundle: None,
                connections: Vec::new(),
                devices: Vec::new(),
            },
        },
        SafetyInput::Arm {
            now,
            request: ArmRequest {
                human_requested: true,
                permit: None,
                fingerprint: digest('a'),
                utc_seconds: 2_000_000_000,
                approve_unreadable_protection: Vec::new(),
                approve_unverified_safety: Vec::new(),
            },
        },
        SafetyInput::Suspend { now },
        SafetyInput::RecordFailed {
            now,
            detail: detail("example_failure", None),
        },
        SafetyInput::Wake { now },
        SafetyInput::AdapterEnded {
            now,
            connection: name("example_connection"),
            outcome: ExchangeOutcome::Done,
        },
        SafetyInput::Restarted {
            now,
            connection: name("example_connection"),
            outcome: ExchangeOutcome::Done,
            devices: Vec::new(),
        },
        SafetyInput::FingerprintChanged {
            now,
            fingerprint: digest('b'),
        },
        SafetyInput::KickRejected {
            now,
            device: name("example_device"),
            detail: detail("example_failure", None),
        },
        SafetyInput::HealthResult {
            device: name("example_device"),
            outcome: ExchangeOutcome::Done,
            healthy: None,
            detail: None,
            at: point(now),
        },
        SafetyInput::JournalResult {
            serial: JournalSerial(1),
            now,
            result: Ok(()),
        },
    ];
    for control in [
        SessionControl::Stop,
        SessionControl::Safety,
        SessionControl::Pause,
        SessionControl::Resume,
        SessionControl::KeepArmed,
        SessionControl::KeepPaused,
    ] {
        inputs.push(SafetyInput::Control { now, control });
    }
    for reason in [
        ControlLoss::Eof,
        ControlLoss::HeartbeatExpired,
        ControlLoss::OutputFailed,
    ] {
        inputs.push(SafetyInput::ControlLost { now, reason });
    }
    for event in [
        ConsoleEvent::Interrupt,
        ConsoleEvent::Break,
        ConsoleEvent::Close,
        ConsoleEvent::Logoff,
        ConsoleEvent::Shutdown,
    ] {
        inputs.push(SafetyInput::Console { now, event });
    }
    for reason in [
        Invalidation::Reconnected,
        Invalidation::RemoteLocalChanged,
        Invalidation::Tripped,
        Invalidation::UsbReattached,
    ] {
        inputs.push(SafetyInput::Invalidated {
            now,
            device: name("example_device"),
            reason,
        });
    }
    for failure in [ConnectionFailure::Closed, ConnectionFailure::Unresponsive] {
        inputs.push(SafetyInput::ConnectionFailed {
            now,
            connection: name("example_connection"),
            failure,
            outstanding: Outstanding::None,
            detail: detail("example_failure", None),
        });
    }
    inputs
}

#[test]
fn session_only_inputs_are_unexpected_and_preserve_the_next_simulator_answer() {
    let registry = registry_std();
    let dut = dut_board_a();
    for input in inputs().into_iter().filter(|input| {
        matches!(
            input,
            SafetyInput::SessionOpened { .. }
                | SafetyInput::Arm { .. }
                | SafetyInput::PlanStored { .. }
                | SafetyInput::HealthResult { .. }
        )
    }) {
        let mut probed = engine(runnable_pass(), &registry, &dut);
        let mut baseline = engine(runnable_pass(), &registry, &dut);
        assert!(
            matches!(
                probed.handle(Input::Safety(Box::new(input.clone()))),
                Err(EngineError::UnexpectedInput { .. })
            ),
            "before start: {input:?}"
        );
        assert_eq!(
            probed.handle(started(&["main"])),
            baseline.handle(started(&["main"]))
        );
        assert!(
            matches!(
                probed.handle(Input::Safety(Box::new(input.clone()))),
                Err(EngineError::UnexpectedInput { .. })
            ),
            "running: {input:?}"
        );
        let answer = Input::SafePlanResult {
            role: name("main"),
            revision: 1,
            outcome: ExchangeOutcome::Done,
        };
        let expected = baseline.handle(answer.clone()).unwrap();
        assert!(!expected.is_empty());
        assert_eq!(probed.handle(answer).unwrap(), expected, "{input:?}");
        assert!(!probed.is_finished());
    }
}

#[test]
fn only_the_fixture_shape_requests_arming_and_constructs_an_engine() {
    let simulator = config();
    let rehearsal = hbs_engine::fixtures::rehearsal_config(1234);
    assert!(!simulator.session.requires_arming());
    assert_eq!(simulator.clock(), ClockName::Virtual);
    assert!(rehearsal.session.requires_arming());
    assert_eq!(rehearsal.clock(), ClockName::Engine);
    assert_eq!(rehearsal.target.source(), Source::Simulated);
    assert_eq!(rehearsal.call_deadline_ms, 1234);
    assert!(
        Engine::new(
            runnable_pass(),
            Arc::new(registry_std()),
            Arc::new(dut_board_a()),
            rehearsal
        )
        .is_ok()
    );
}

#[test]
fn safety_ceilings_are_the_declared_contract_values() {
    assert_eq!(MAX_CONNECTIONS, 16);
    assert_eq!(MAX_KICK_DEVICES_PER_CONNECTION, 8);
    assert_eq!((IDLE_LIMIT_MS, PAUSE_LIMIT_MS), (300_000, 60_000));
    assert_eq!((T1_MS, T2_MS), (1_000, 5_000));
    assert_eq!(TEARDOWN_LIMIT_MS, 10_000);
    assert_eq!(KICK_PERIOD_MS, 250);
}
