#![cfg(test)]
use hbs_engine::{ExchangeOutcome, Input, SafetyEffect, SafetyInput};
use hbs_link::{
    ControlRequest, EndpointRole, LinkEvent,
    fixtures::{PracticeEndpoint, practice},
    session::Answer,
};
use hbs_schema::{Name, Nanos};
use hbs_testkit::{Limits, Role, supervise};
use hbs_wire::device::{self, Body};
use std::{
    fs,
    path::{Path, PathBuf},
    time::Duration,
};
const LIMIT: Duration = Duration::from_secs(15);
const SAFE: &str = include_str!("../../../../fixtures/s3/gate/safe_ok.script");
const FAILED: &str = include_str!("../../../../fixtures/s3/gate/safe_failure.script");
fn name(value: &str) -> Name {
    Name::new(value).unwrap()
}
fn peer(folder: &Path, label: &str, script: &str) -> PracticeEndpoint {
    let program = std::env::current_exe()
        .unwrap()
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .join("hbs-peer.exe");
    let executable = folder.join(format!("{label}.exe"));
    fs::copy(program, &executable).unwrap();
    let path = hbs_testkit::peer::script_path(&executable);
    fs::write(&path, script).unwrap();
    PracticeEndpoint::ScriptedPeer {
        script: path,
        journal: hbs_testkit::peer::journal_path(&executable),
        executable,
    }
}
fn journal(folder: &Path, label: &str) -> Vec<String> {
    fs::read_to_string(hbs_testkit::peer::journal_path(
        &folder.join(format!("{label}.exe")),
    ))
    .unwrap()
    .lines()
    .filter(|line| !line.starts_with('#'))
    .map(str::to_owned)
    .collect()
}
fn request() -> ControlRequest {
    ControlRequest::Safe(device::Safe {
        device: "d1".into(),
        deadline_ms: 5000,
    })
}
#[test]
fn a_stalled_safety_endpoint_does_not_block_other_results_or_kill_their_processes() {
    if supervise(
        "gate::a_stalled_safety_endpoint_does_not_block_other_results_or_kill_their_processes",
        Limits {
            case: Duration::from_secs(60),
            reap: LIMIT,
        },
    ) == Role::Supervisor
    {
        return;
    }
    let folder: PathBuf = std::env::current_dir().unwrap();
    let stalled = SAFE
        .lines()
        .filter(|line| !line.starts_with("< ") && !line.starts_with("! "))
        .collect::<Vec<_>>()
        .join("\n")
        + "\n! stall\n";
    let mut host = practice(vec![
        (
            name("stalled"),
            peer(&folder, "stalled", &stalled),
            EndpointRole::Simulator,
        ),
        (
            name("healthy"),
            peer(&folder, "healthy", SAFE),
            EndpointRole::Simulator,
        ),
        (
            name("rejected"),
            peer(&folder, "rejected", FAILED),
            EndpointRole::Simulator,
        ),
    ])
    .unwrap();
    let slow_stamp = host.process_stamp(&name("stalled")).unwrap();
    let healthy_stamp = host.process_stamp(&name("healthy")).unwrap();
    let pending = host.control(&name("stalled"), request()).unwrap().unwrap();
    let good = host.control(&name("healthy"), request()).unwrap().unwrap();
    let bad = host.control(&name("rejected"), request()).unwrap().unwrap();
    let mut answered = Vec::new();
    while answered.len() != 2 {
        match host.next_at(Nanos(0), LIMIT).unwrap().unwrap() {
            LinkEvent::Answer {
                endpoint,
                ticket,
                answer: Answer::Reply(message),
                ..
            } => {
                assert_ne!(ticket, pending);
                let result = device::SafeDone::decode(message.field("result").unwrap())
                    .unwrap()
                    .value;
                assert_eq!(result.channels.len(), 1);
                if endpoint == name("healthy") {
                    assert_eq!(ticket, good);
                    assert!(result.channels[0].commanded);
                } else {
                    assert_eq!(endpoint, name("rejected"));
                    assert_eq!(ticket, bad);
                    assert!(!result.channels[0].commanded);
                    assert!(result.channels[0].reason.is_some());
                }
                assert!(!answered.contains(&endpoint));
                answered.push(endpoint);
            }
            LinkEvent::Diagnostic { .. } => {}
            event => panic!("parallel safety: {event:?}"),
        }
    }
    host.safety_at(
        Nanos(1_000_000_000),
        SafetyEffect::EndAdapter {
            connection: name("stalled"),
        },
    )
    .unwrap();
    loop {
        match host.next_at(Nanos(1_000_000_000), LIMIT).unwrap().unwrap() {
            LinkEvent::Device {
                endpoint,
                input: Input::Safety(input),
            } if matches!(
                *input,
                SafetyInput::AdapterEnded {
                    outcome: ExchangeOutcome::Done,
                    ..
                }
            ) =>
            {
                assert_eq!(endpoint, name("stalled"));
                break;
            }
            LinkEvent::Lost { endpoint, .. } | LinkEvent::Answer { endpoint, .. } => {
                assert_eq!(endpoint, name("stalled"))
            }
            LinkEvent::Diagnostic { .. } => {}
            event => panic!("end one adapter: {event:?}"),
        }
    }
    assert_eq!(
        futures::executor::block_on(hbs_rpc::recorded_life(slow_stamp)).unwrap(),
        hbs_rpc::RecordedLife::Gone
    );
    assert_eq!(
        futures::executor::block_on(hbs_rpc::recorded_life(healthy_stamp)).unwrap(),
        hbs_rpc::RecordedLife::Alive
    );
    // A1 F13: an observed live PID with a different creation time is another process.
    let reused = hbs_rpc::ProcessStamp {
        created: healthy_stamp.created ^ 1,
        ..healthy_stamp
    };
    assert_eq!(
        futures::executor::block_on(hbs_rpc::recorded_life(reused)).unwrap(),
        hbs_rpc::RecordedLife::NotThatProcess
    );
    let expected = SAFE
        .lines()
        .filter_map(|line| line.strip_prefix("> "))
        .map(str::to_owned)
        .collect::<Vec<_>>();
    for label in ["stalled", "healthy", "rejected"] {
        assert_eq!(
            journal(&folder, label),
            expected,
            "one send per endpoint, no retransmission"
        );
    }
    host.safety_at(
        Nanos(1_000_000_000),
        SafetyEffect::EndAdapter {
            connection: name("rejected"),
        },
    )
    .unwrap();
    loop {
        match host.next_at(Nanos(1_000_000_000), LIMIT).unwrap().unwrap() {
            LinkEvent::Device {
                endpoint,
                input: Input::Safety(input),
            } if matches!(
                *input,
                SafetyInput::AdapterEnded {
                    outcome: ExchangeOutcome::Done,
                    ..
                }
            ) =>
            {
                assert_eq!(endpoint, name("rejected"));
                break;
            }
            LinkEvent::Lost { .. } | LinkEvent::Diagnostic { .. } => {}
            event => panic!("end rejected adapter: {event:?}"),
        }
    }
}
