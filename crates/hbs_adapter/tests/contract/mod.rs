mod unused_device;

use hbs_adapter::*;
use hbs_rpc::{EndReason, Intake, Message};
use hbs_wire::device::{ErrorKind, Method, PeerInfo, SafePlan};
use std::{
    path::Path,
    time::{Duration, Instant},
};
use unused_device::UnusedDevice;

const INTAKE_LINES: &str = include_str!("data/intake.lines");

#[test]
fn every_method_has_one_receive_class_and_one_independently_ordered_dispatch_slot() {
    // Mutation: a new method lacks a table row, kick shares invoke's priority, or credit is lossy.
    use DispatchPriority::{Flow, Kick, Log, Normal, Safe, SessionStop};
    let expected = [
        (Method::Initialize, Intake::Normal, Normal),
        (Method::DeviceOpen, Intake::Normal, Normal),
        (Method::DeviceSafePlan, Intake::Normal, Normal),
        (Method::DeviceInvoke, Intake::Normal, Normal),
        (Method::DeviceSafe, Intake::Urgent, Safe),
        (Method::DeviceClose, Intake::Normal, Normal),
        (Method::Shutdown, Intake::Normal, Normal),
        (Method::SimAdvance, Intake::Normal, Normal),
        (Method::DeviceSubscribe, Intake::Normal, Normal),
        (Method::DeviceMark, Intake::Normal, Normal),
        (Method::DeviceCredit, Intake::Normal, Flow),
        (Method::DeviceEvent, Intake::Normal, Normal),
        (Method::Log, Intake::Lossy, Log),
        (Method::DeviceCancel, Intake::Normal, Flow),
        (Method::DeviceKick, Intake::Normal, Kick),
        (Method::DeviceHealth, Intake::Normal, Normal),
        (Method::TunnelWrite, Intake::Normal, Normal),
        (Method::TunnelRead, Intake::Normal, Normal),
        (Method::DriverDiscover, Intake::Normal, Normal),
        (Method::DeviceSessionStart, Intake::Normal, Normal),
        (Method::DeviceSessionUpdate, Intake::Normal, Normal),
        (Method::DeviceSessionRead, Intake::Normal, Normal),
        (Method::DeviceSessionStop, Intake::Normal, SessionStop),
        (Method::DeviceSessionEvent, Intake::Normal, Normal),
    ];
    assert_eq!(Method::ALL.len(), expected.len());
    for (actual, (method, receive, dispatch)) in Method::ALL.into_iter().zip(expected) {
        assert_eq!(actual, method);
        assert_eq!(intake(method), receive);
        assert_eq!(priority(method), dispatch);
    }
    assert!(Safe < Kick && Kick < Flow && Flow < SessionStop);
    assert!(SessionStop < Normal && Normal < Log);
}

#[test]
fn rpc_policy_keeps_requests_lossless_and_reserves_urgent_only_for_real_safe_requests() {
    // Mutation: a log request is discarded, a safe notification grabs the urgent reserve,
    // or unknown notifications consume lossless request capacity.
    let lines: Vec<_> = INTAKE_LINES.lines().collect();
    assert_eq!(lines[0], "hbs-lines 1 adapter-intake");
    assert!(!INTAKE_LINES.as_bytes().starts_with(&[239, 187, 191]));
    assert!(!INTAKE_LINES.contains(['\r', '\t']));
    assert!(INTAKE_LINES.ends_with('\n'));
    let expected = [
        Intake::Urgent,
        Intake::Normal,
        Intake::Normal,
        Intake::Normal,
        Intake::Normal,
        Intake::Normal,
        Intake::Lossy,
        Intake::Normal,
        Intake::Lossy,
        Intake::Normal,
        Intake::Normal,
    ];
    assert_eq!(lines.len(), expected.len() + 1);
    let policy = policy();
    assert_eq!(policy.reserve, 4);
    for (line, expected) in lines[1..].iter().zip(expected) {
        assert!(!line.is_empty() && line.trim_end() == *line);
        let message = Message::parse(line.as_bytes()).unwrap();
        assert_eq!((policy.classify)(&message), expected);
    }
}

#[test]
fn constants_error_spellings_and_exit_codes_are_the_contract_values() {
    // Mutation: timeout claims change, limits stop bounding work, or a wire kind is respelled.
    assert_eq!((EOF_DEADLINE_MS, LATENCY_BOUND_MS), (5000, 100));
    assert_eq!(
        (
            PRODUCT_LIMITS.eof_deadline_ms,
            PRODUCT_LIMITS.latency_bound_ms
        ),
        (5000, 100)
    );
    assert_eq!(
        (MAX_DEVICES, MAX_SAFE_ITEMS_PER_DEVICE, MAX_STREAMS),
        (16, 128, 8)
    );
    assert_eq!(
        (DRIVER_OUTPUT_SLOTS, RECEIVE_RESERVE, MAX_REPLY_BYTES),
        (16, 4, 65_536)
    );
    let spellings = [
        "not_sent",
        "rejected",
        "outcome_unknown",
        "io",
        "unsupported",
        "out_of_range",
    ];
    for (kind, expected) in ErrorKind::ALL.into_iter().zip(spellings) {
        let error = DeviceError {
            kind,
            detail: None,
            received: None,
        };
        assert_eq!(error.spelling(), expected);
    }
    for (value, code) in [
        (AdapterExit::Done, 0),
        (AdapterExit::NoSafePlan, 70),
        (AdapterExit::SafetyIncomplete, 71),
        (AdapterExit::Deadline, 72),
        (AdapterExit::Protocol, 73),
        (AdapterExit::Io, 74),
    ] {
        assert_eq!(value.code(), code);
    }
}

#[test]
fn invalid_limits_fail_before_stdio_or_device_callbacks_and_eof_watch_observes_its_signal() {
    assert_eq!(
        watch_eof(std::future::ready(EndReason::InputClosed)),
        Ok(EndReason::InputClosed)
    );
    let identity = AdapterIdentity {
        peer: PeerInfo {
            name: "EXAMPLE".into(),
            version: "1".into(),
        },
        manifest_digest: "a".repeat(64),
    };
    assert_eq!(
        serve(
            UnusedDevice,
            identity,
            AdapterLimits {
                eof_deadline_ms: 0,
                latency_bound_ms: 1
            }
        ),
        Err(AdapterError::InvalidLimits)
    );
    let mut plans = SavedPlans::new();
    assert!(matches!(
        plans.store(
            &SafePlan {
                device: "EXAMPLE".into(),
                revision: 1,
                plan: Vec::new()
            },
            &UnusedDevice
        ),
        Err(AdapterError::Device(DeviceError {
            kind: ErrorKind::Rejected,
            ..
        }))
    ));
    assert_eq!(
        plans.execute(SafeScope::AllOpened, &mut UnusedDevice, Instant::now()),
        Ok(Vec::new())
    );
}

#[test]
fn rig_setup_failure_does_not_take_stdio_or_create_a_device() {
    let limits = hbs_testkit::Limits {
        case: Duration::from_secs(30),
        reap: Duration::from_secs(10),
    };
    if hbs_testkit::supervise(
        "contract::rig_setup_failure_does_not_take_stdio_or_create_a_device",
        limits,
    ) == hbs_testkit::Role::Supervisor
    {
        return;
    }
    let cwd = std::env::current_dir().unwrap();
    let result = hbs_testkit::run_bounded(
        Path::new(env!("CARGO_BIN_EXE_hbs-adapter-rig")),
        &[],
        &cwd,
        &[],
        limits,
    );
    assert_eq!(result.exit_code, Some(74));
    assert!(result.stdout.is_empty());
    assert!(String::from_utf8(result.stderr).unwrap().contains("usage:"));
}
