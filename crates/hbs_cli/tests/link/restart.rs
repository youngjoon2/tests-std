#![cfg(test)]

use hbs_engine::{ExchangeOutcome, Input, OpenedRole, SafetyEffect, SafetyInput, SessionDevice};
use hbs_link::{
    AdapterAdmission, ControlRequest, DeviceBinding, EndpointHost, EndpointLaunch, EndpointRole,
    LinkEvent, RestartDevice, RestartPlan, TypeDeclaration,
};
use hbs_schema::{Name, Nanos, TypeId, TypeName, UnitTable};
use hbs_wire::{
    Known, RawJson,
    device::{self, OpenMode},
};
use std::{fs, time::Duration};

const INITIAL: &str = include_str!("../../../../fixtures/s3/link/restart-initial.transcript");
const REOPEN: &str = include_str!("../../../../fixtures/s3/link/restart-safe.transcript");
const LIMIT: Duration = Duration::from_secs(20);
fn name(text: &str) -> Name {
    Name::new(text).unwrap()
}

fn next(host: &mut EndpointHost) -> LinkEvent {
    loop {
        let event = host.next_at(Nanos(10), LIMIT).unwrap().unwrap();
        if !matches!(event, LinkEvent::Diagnostic { .. } | LinkEvent::Lost { .. }) {
            return event;
        }
    }
}

fn answered(host: &mut EndpointHost, request: ControlRequest) -> hbs_rpc::Message {
    let sent = host.control(&name("driver"), request).unwrap().unwrap();
    match next(host) {
        LinkEvent::Answer {
            ticket,
            answer: hbs_link::session::Answer::Reply(message),
            ..
        } => {
            assert_eq!(ticket, sent);
            message
        }
        event => panic!("{event:?}"),
    }
}

fn exercise(changed_identity: bool) {
    let folder = std::env::current_dir().unwrap();
    let current = std::env::current_exe().unwrap();
    let built = current
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .join("hbs-peer.exe");
    let executable = folder.join("driver.exe");
    fs::copy(built, &executable).unwrap();
    let script = hbs_testkit::peer::script_path(&executable);
    let journal = hbs_testkit::peer::journal_path(&executable);
    fs::write(&script, INITIAL.as_bytes()).unwrap();
    let mut host = EndpointHost::new();
    host.launch(EndpointLaunch {
        name: name("driver"),
        executable,
        args: Vec::new(),
        pack_dir: folder,
        environment: Vec::new(),
        role: EndpointRole::Driver {
            pack: TypeName::new("example").unwrap(),
            driver: TypeName::new("relay").unwrap(),
            admission: AdapterAdmission::ProductVerified,
        },
    })
    .unwrap();
    let initialize = device::Initialize {
        protocol: 1,
        host: device::PeerInfo {
            name: "hbs".to_owned(),
            version: "fixture".to_owned(),
        },
        manifest_sha256: "0".repeat(64),
    };
    answered(&mut host, ControlRequest::Initialize(initialize.clone()));
    let open = device::DeviceOpen {
        instance: "main".to_owned(),
        driver: "relay".to_owned(),
        address: "tunnel:example".to_owned(),
        unit: None,
        settings: RawJson::new(hbs_rpc::RawValue::from_string("{}".to_owned()).unwrap()),
        target: None,
        mode: Known::Known(OpenMode::Normal),
        deadline_ms: 5000,
    };
    let message = answered(&mut host, ControlRequest::Open(open.clone()));
    let declaration = TypeDeclaration {
        id: TypeId::parse("relay@1").unwrap(),
        per_channel: true,
    };
    let opened = hbs_link::reply::opened(&message, &declaration, &UnitTable::product()).unwrap();
    host.bind_role(&name("driver"), name("main"), opened.clone())
        .unwrap();
    host.bind_device(
        &name("driver"),
        DeviceBinding {
            name: name("relay"),
            opened,
            channels: vec!["1".to_owned()],
        },
    )
    .unwrap();
    let description = SessionDevice {
        name: name("relay"),
        connection: name("driver"),
        endpoint: hbs_engine::SessionEndpoint::resolve(&name("relay"), &["relay"], &["relay"])
            .unwrap(),
        roles: vec![OpenedRole {
            role: name("main"),
            channels: vec!["1".to_owned()],
            ratings: Vec::new(),
            groups: Vec::new(),
        }],
        expected: vec![(name("serial"), "EXAMPLE0001".to_owned())],
        reported: hbs_bench::ReportedIdentity::Fields(vec![(
            "serial".to_owned(),
            "EXAMPLE0001".to_owned(),
        )]),
        declared_groups: Vec::new(),
        pack_state: hbs_catalog::PackState::Product,
        verification: Vec::new(),
        protection_readback: false,
    };
    host.register_restart(
        &name("driver"),
        RestartPlan {
            initialize,
            devices: vec![RestartDevice {
                open: open.clone(),
                declaration,
                description: description.clone(),
                identity_query: true,
            }],
            units: UnitTable::product(),
        },
    )
    .unwrap();
    host.safety_at(
        Nanos(10),
        SafetyEffect::EndAdapter {
            connection: name("driver"),
        },
    )
    .unwrap();
    match next(&mut host) {
        LinkEvent::Device {
            input: Input::Safety(input),
            ..
        } => assert!(matches!(
            *input,
            SafetyInput::AdapterEnded {
                outcome: ExchangeOutcome::Done,
                ..
            }
        )),
        event => panic!("{event:?}"),
    }
    let first = fs::read_to_string(&journal).unwrap();
    assert_eq!(
        first.lines().collect::<Vec<_>>(),
        INITIAL
            .lines()
            .filter_map(|line| line.strip_prefix("> "))
            .collect::<Vec<_>>()
    );
    // Replay peers create a fresh journal. Only this test's generated artifact is removed.
    fs::remove_file(&journal).unwrap();
    let script_text = if changed_identity {
        REOPEN.replace("EXAMPLE0001", "EXAMPLE0002")
    } else {
        REOPEN.to_owned()
    };
    fs::write(&script, script_text.as_bytes()).unwrap();
    host.safety_at(
        Nanos(10),
        SafetyEffect::RestartSafeOnly {
            connection: name("driver"),
        },
    )
    .unwrap();
    let mut diagnostics = Vec::new();
    let event = loop {
        match host.next_at(Nanos(10), LIMIT).unwrap().unwrap() {
            LinkEvent::Diagnostic { bytes, .. } => diagnostics.extend(bytes),
            LinkEvent::Lost { .. } => (),
            event => break event,
        }
    };
    assert!(
        String::from_utf8(diagnostics)
            .unwrap()
            .contains("EXAMPLE_REOPEN_DIAGNOSTIC")
    );
    let LinkEvent::Device {
        input: Input::Safety(input),
        ..
    } = event
    else {
        panic!("no restart result");
    };
    let SafetyInput::Restarted {
        outcome,
        devices,
        now,
        ..
    } = *input
    else {
        panic!("not restarted");
    };
    assert_eq!(now, Nanos(10));
    if changed_identity {
        assert!(matches!(outcome, ExchangeOutcome::NotSent { .. }));
        assert!(devices.is_empty());
        assert_eq!(fs::read_to_string(journal).unwrap().lines().count(), 2);
        return;
    }
    assert_eq!(outcome, ExchangeOutcome::Done);
    assert_eq!(devices, [description]);
    assert!(
        host.control(&name("driver"), ControlRequest::Open(open))
            .is_err()
    );
    host.safety_at(
        Nanos(10),
        SafetyEffect::StorePlan {
            device: name("relay"),
            revision: 1,
            entries: Vec::new(),
        },
    )
    .unwrap();
    assert!(
        matches!(next(&mut host), LinkEvent::Device { input: Input::Safety(input), .. }
        if matches!(*input, SafetyInput::PlanStored { outcome: ExchangeOutcome::Done, .. }))
    );
    host.safety_at(
        Nanos(10),
        SafetyEffect::Safe {
            device: name("relay"),
            deadline_ms: 5000,
        },
    )
    .unwrap();
    assert!(
        matches!(next(&mut host), LinkEvent::Device { input: Input::Safety(input), .. }
        if matches!(*input, SafetyInput::Safed { outcome: ExchangeOutcome::Done, ref channels, .. } if channels.is_empty()))
    );
    answered(&mut host, ControlRequest::Shutdown);
    assert_eq!(
        fs::read_to_string(journal)
            .unwrap()
            .lines()
            .collect::<Vec<_>>(),
        REOPEN
            .lines()
            .filter_map(|line| line.strip_prefix("> "))
            .collect::<Vec<_>>()
    );
    assert!(
        host.safety(SafetyEffect::RestartSafeOnly {
            connection: name("driver")
        })
        .is_err()
    );
}

#[test]
fn one_safe_only_restart_reopens_the_same_device_and_uses_its_new_remote_id() {
    if crate::support::supervised(
        "link::restart::one_safe_only_restart_reopens_the_same_device_and_uses_its_new_remote_id",
    ) {
        return;
    }
    exercise(false);
}

#[test]
fn another_reported_identity_refuses_restart_without_storing_or_safing() {
    if crate::support::supervised(
        "link::restart::another_reported_identity_refuses_restart_without_storing_or_safing",
    ) {
        return;
    }
    exercise(true);
}
