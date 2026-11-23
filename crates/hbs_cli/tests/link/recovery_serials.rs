//! Decision 71: the observer is the actual independently opened adapter connection.

use hbs_catalog::fixtures::std_registry;
use hbs_engine::{CallCause, CallKind, CallSerial, RecoveryConfirmation};
use hbs_link::{
    AdapterAdmission, ControlRequest, EndpointHost, EndpointLaunch, EndpointRole, LinkEvent,
    Ticket, TypeDeclaration, session::Answer,
};
use hbs_schema::{Name, TypeId, TypeName, UnitTable};
use hbs_wire::{
    Known, RawJson,
    device::{self, Body},
};
use std::{fs, path::PathBuf, time::Duration};

const TRANSCRIPT: &str = include_str!("../../../../fixtures/s3/link/recovery-serials.transcript");

fn name(value: &str) -> Name {
    Name::new(value).unwrap()
}

fn answer(
    host: &mut EndpointHost,
    endpoint: &Name,
    expected: Ticket,
) -> (hbs_rpc::Message, Option<hbs_engine::CallParts>) {
    loop {
        match host
            .next(Duration::from_secs(20))
            .unwrap()
            .unwrap_or_else(|| panic!("recovery peer did not answer {expected:?}"))
        {
            LinkEvent::Diagnostic { .. } => {}
            LinkEvent::Answer {
                endpoint: from,
                ticket,
                answer: Answer::Reply(message),
                call,
            } => {
                assert_eq!(&from, endpoint);
                assert_eq!(ticket, expected);
                return (message, call);
            }
            other => panic!("unexpected recovery event: {other:?}"),
        }
    }
}

fn control(host: &mut EndpointHost, endpoint: &Name, request: ControlRequest) -> hbs_rpc::Message {
    let ticket = host.control(endpoint, request).unwrap().unwrap();
    let (message, call) = answer(host, endpoint, ticket);
    assert!(call.is_none());
    assert!(message.field("result").is_some());
    message
}

fn launch(host: &mut EndpointHost, endpoint: &Name) -> PathBuf {
    let folder = std::env::current_dir().unwrap();
    let executable = folder.join(format!("{}.exe", endpoint.as_str()));
    fs::copy(crate::support::built("hbs-peer.exe"), &executable).unwrap();
    fs::write(hbs_testkit::peer::script_path(&executable), TRANSCRIPT).unwrap();
    let journal = hbs_testkit::peer::journal_path(&executable);
    host.launch(EndpointLaunch {
        name: endpoint.clone(),
        executable,
        args: Vec::new(),
        environment: Vec::new(),
        pack_dir: folder,
        role: EndpointRole::Driver {
            pack: TypeName::new("example").unwrap(),
            driver: TypeName::new("psu").unwrap(),
            admission: AdapterAdmission::ProductVerified,
        },
    })
    .unwrap();
    control(
        host,
        endpoint,
        ControlRequest::Initialize(device::Initialize {
            protocol: 1,
            host: device::PeerInfo {
                name: "hbs".to_owned(),
                version: "fixture".to_owned(),
            },
            manifest_sha256: "0".repeat(64),
        }),
    );
    journal
}

fn open_and_confirm(host: &mut EndpointHost, endpoint: &Name, role: &Name, expected: u64) {
    let registry = std_registry();
    let supply = registry
        .types()
        .iter()
        .find(|ty| ty.id == TypeId::parse("supply@1").unwrap())
        .unwrap();
    let confirm =
        RecoveryConfirmation::for_plan(role, supply, None, &[&name("off")], &[], registry.units())
            .unwrap()
            .unwrap();
    // Neither an unbound role nor a new declaration can select an issuer on this connection.
    assert_eq!(
        host.confirm_recovery(endpoint, &confirm, 5000)
            .unwrap_err()
            .kind,
        hbs_link::LinkErrorKind::Protocol
    );
    let open = device::DeviceOpen {
        instance: role.as_str().to_owned(),
        driver: "psu".to_owned(),
        address: "tunnel:example".to_owned(),
        unit: None,
        settings: RawJson::new(hbs_rpc::RawValue::from_string("{}".to_owned()).unwrap()),
        target: None,
        mode: Known::Known(device::OpenMode::SafeOnly),
        deadline_ms: 5000,
    };
    let message = control(host, endpoint, ControlRequest::Open(open));
    let opened = hbs_link::reply::opened(
        &message,
        &TypeDeclaration {
            id: supply.id.clone(),
            per_channel: supply.per_channel,
        },
        &UnitTable::product(),
    )
    .unwrap();
    host.bind_role(endpoint, role.clone(), opened).unwrap();
    let ticket = host.confirm_recovery(endpoint, &confirm, 5000).unwrap();
    let (message, parts) = answer(host, endpoint, ticket);
    let parts = parts.unwrap();
    assert_eq!(parts.serial, CallSerial(expected));
    assert_eq!(&parts.role, role);
    assert_eq!(parts.member, name("output"));
    assert_eq!(parts.kind, CallKind::Reading);
    assert_eq!(parts.cause, CallCause::SafeConfirm);
    let result = device::Invoked::decode(message.field("result").unwrap()).unwrap();
    assert_eq!(result.value.outcome, Known::Known(device::Outcome::Done));
}

fn finish(host: &mut EndpointHost, endpoint: &Name, journal: PathBuf) {
    control(host, endpoint, ControlRequest::Shutdown);
    let journal = fs::read_to_string(journal).unwrap();
    assert_eq!(
        journal.lines().collect::<Vec<_>>(),
        TRANSCRIPT
            .lines()
            .filter_map(|line| line.strip_prefix("> "))
            .collect::<Vec<_>>()
    );
}

#[test]
fn a_second_open_on_one_recovery_connection_cannot_restart_its_serials() {
    if crate::support::supervised(
        "link::recovery_serials::a_second_open_on_one_recovery_connection_cannot_restart_its_serials",
    ) {
        return;
    }
    let mut host = EndpointHost::new();
    let endpoint = name("psu");
    let journal = launch(&mut host, &endpoint);
    open_and_confirm(&mut host, &endpoint, &name("main"), 1);
    open_and_confirm(&mut host, &endpoint, &name("backup"), 2);
    finish(&mut host, &endpoint, journal);
}

#[test]
fn separately_opened_recovery_connections_each_start_at_c1() {
    if crate::support::supervised(
        "link::recovery_serials::separately_opened_recovery_connections_each_start_at_c1",
    ) {
        return;
    }
    let mut host = EndpointHost::new();
    let endpoints = [name("left"), name("right")].map(|endpoint| {
        let journal = launch(&mut host, &endpoint);
        (endpoint, journal)
    });
    for (role, expected) in [(name("main"), 1), (name("backup"), 2)] {
        for (endpoint, _) in &endpoints {
            open_and_confirm(&mut host, endpoint, &role, expected);
        }
    }
    for (endpoint, journal) in endpoints {
        finish(&mut host, &endpoint, journal);
    }
}
