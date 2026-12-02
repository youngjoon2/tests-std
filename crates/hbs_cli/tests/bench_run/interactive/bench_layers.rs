//! Package LB-N fix round 1, F3 (ADR 0057, judgment J131): the engine's preflight and connection
//! of a bench of two layers, over the engine control as the app sends it. Every device these
//! benches wire has no address, and a device with an address is never wired, so no port, no
//! device and no driver process is opened: a preflight opens nothing, and the connection is
//! refused before its opening.

use super::*;

/// The shared layer of schema 2: `fan` (wired to `cooler`) has no address; `spare` (wired to no
/// role) has the team's address.
const SHARED: &str = "schema = 2\nname = \"example\"\n\n[device.fan]\ndriver = \"demo.fan_ascii\"\n\n[device.spare]\ndriver = \"demo.fan_ascii\"\naddress = \"tcp:192.0.2.1:5025\"\n\n[wiring]\ncooler = \"fan\"\n";

/// The local layer: `spare`'s address and clues of this PC, no address for `fan`.
const LOCAL: &str = "schema = 1\nbench = \"example\"\n\n[device.spare]\naddress = \"tcp:192.0.2.2:5025\"\nexpect = { serial = \"EXAMPLE0001\" }\n";

/// The bench of the case and its local layer, written into the project.
fn layers(case: &Case, local: Option<&str>) -> (PathBuf, PathBuf) {
    let shared = case.project.join("example.bench.toml");
    let beside = case.project.join("example.bench.local.toml");
    fs::write(&shared, SHARED).unwrap();
    if let Some(local) = local {
        fs::write(&beside, local).unwrap();
    }
    (shared, beside)
}

fn evidence<'o>(
    observation: &'o c::BenchObservation,
    device: &str,
    kind: c::EvidenceKind,
) -> Vec<&'o c::BenchEvidence> {
    let row = observation
        .devices
        .iter()
        .find(|row| row.device == device)
        .unwrap_or_else(|| panic!("no row of {device}: {observation:?}"));
    row.evidence
        .iter()
        .filter(|e| e.kind == Known::Known(kind))
        .collect()
}

/// The preflight answers its observation for a bench whose wired device has no address (the
/// device's evidence `address` from the bench file with `no_address`, no requested value, the
/// device disconnected), and names the local layer as the source of the values it wrote. Catches
/// a preflight that fails on the wired device without an address (the role filter of the
/// opening's check gone), the reason `no_address` lost or another source named, and a local value
/// shown as the bench file's.
#[test]
fn the_preflight_shows_each_values_layer_and_a_device_without_an_address() {
    if support::supervised(
        "bench_run::interactive::bench_layers::the_preflight_shows_each_values_layer_and_a_device_without_an_address",
    ) {
        return;
    }
    let folder = support::case_folder();
    let case = Case::new(&folder);
    case.driver();
    let (shared, local) = layers(&case, Some(LOCAL));
    let files = c::BenchFiles {
        bench_local: Some(pin(&local)),
        ..inputs(&case, shared)
    };
    let mut client = Client::open(&folder);
    let seen: c::BenchObservation = client.ok(c::Method::Inspect, &files);

    let fan = evidence(&seen, "fan", c::EvidenceKind::Address);
    assert_eq!(fan.len(), 1, "{seen:?}");
    assert_eq!(fan[0].source, Known::Known(c::EvidenceSource::BenchFile));
    assert_eq!(
        fan[0].unavailable,
        Some(Known::Known(c::EvidenceAbsence::NoAddress))
    );
    assert_eq!((&fan[0].requested, &fan[0].observed), (&None, &None));
    let row = seen.devices.iter().find(|row| row.device == "fan").unwrap();
    assert_eq!(row.state, Known::Known(c::DevicePhase::Disconnected));

    let spare = evidence(&seen, "spare", c::EvidenceKind::Address);
    assert_eq!(spare.len(), 1, "{seen:?}");
    assert_eq!(spare[0].source, Known::Known(c::EvidenceSource::BenchLocal));
    assert_eq!(
        spare[0].requested,
        Some(c::EvidenceValue::Text("tcp:192.0.2.2:5025".into()))
    );
    assert_eq!(spare[0].unavailable, None);
    let clue = evidence(&seen, "spare", c::EvidenceKind::IdentityField);
    assert_eq!(clue.len(), 1, "{seen:?}");
    assert_eq!(clue[0].source, Known::Known(c::EvidenceSource::BenchLocal));
    assert_eq!(clue[0].subject.name.as_deref(), Some("serial"));

    let _: c::ShutdownAccepted = client.ok(c::Method::Shutdown, &c::Shutdown {});
    assert_eq!(client.child.finish().exit_code, Some(0));
    let store = m::MachineStore::open_writer(case.root.clone()).unwrap();
    assert!(store.device_locks().unwrap().is_empty());
}

/// The engine reads the local layer at its own place and holds it against what the client sent:
/// a local layer the client did not send, one sent at another place, and one of other bytes are
/// each `bench_local_mismatch`; the shared layer alone is never used. Catches a preflight that
/// does not hold the client's `bench_local` against its own read.
#[test]
fn the_preflight_refuses_a_local_layer_the_client_did_not_see() {
    if support::supervised(
        "bench_run::interactive::bench_layers::the_preflight_refuses_a_local_layer_the_client_did_not_see",
    ) {
        return;
    }
    let folder = support::case_folder();
    let case = Case::new(&folder);
    case.driver();
    let (shared, local) = layers(&case, Some(LOCAL));
    let elsewhere = case.project.join("other.bench.local.toml");
    fs::write(&elsewhere, LOCAL).unwrap();
    let mut client = Client::open(&folder);
    let mut wrong_bytes = pin(&local);
    wrong_bytes.sha256 = "0".repeat(64);
    for (told, what) in [
        (None, "no local layer sent"),
        (Some(pin(&elsewhere)), "a local layer at another place"),
        (Some(wrong_bytes), "a local layer of other bytes"),
    ] {
        let files = c::BenchFiles {
            bench_local: told,
            ..inputs(&case, shared.clone())
        };
        let refused = client.refused(c::Method::Inspect, &files);
        assert_eq!(
            refused.data.kind,
            Known::Known(c::ErrorKind::InvalidRequest),
            "{what}"
        );
        assert_eq!(
            refused.data.detail.as_deref(),
            Some(c::BENCH_LOCAL_MISMATCH),
            "{what}"
        );
    }
    let files = c::BenchFiles {
        bench_local: Some(pin(&local)),
        ..inputs(&case, shared)
    };
    let _: c::BenchObservation = client.ok(c::Method::Inspect, &files);
    let _: c::ShutdownAccepted = client.ok(c::Method::Shutdown, &c::Shutdown {});
    assert_eq!(client.child.finish().exit_code, Some(0));
}

/// A connection whose wired devices have no address opens nothing: it is refused with every such
/// device named (`<device>: 쓸 수 없음(주소 없음)`), before any lock, intent or driver process.
/// Catches the opening's own refusal of an unaddressed device left to a later step (then only the
/// first device is named), a reduced connection, and another address made up.
#[test]
fn a_connection_whose_wired_devices_have_no_address_opens_nothing() {
    if support::supervised(
        "bench_run::interactive::bench_layers::a_connection_whose_wired_devices_have_no_address_opens_nothing",
    ) {
        return;
    }
    let folder = support::case_folder();
    let case = Case::new(&folder);
    case.driver();
    fs::write(
        case.project.join("duts/rig_a.dut.toml"),
        "schema=1\nname='rig_a'\n[role.cooler]\ntype='demo.fan'\n[role.blower]\ntype='demo.fan'\n",
    )
    .unwrap();
    let shared = case.project.join("example.bench.toml");
    fs::write(
        &shared,
        "schema = 2\nname = \"example\"\n\n[device.fan]\ndriver = \"demo.fan_ascii\"\n\n[device.fan2]\ndriver = \"demo.fan_ascii\"\n\n[wiring]\ncooler = \"fan\"\nblower = \"fan2\"\n",
    )
    .unwrap();
    let files = inputs(&case, shared);
    let mut client = Client::open(&folder);
    let refused = client.refused(c::Method::Connect, &files);
    assert_eq!(
        refused.data.detail.as_deref(),
        Some("bench_request_refused"),
        "{refused:?}"
    );
    let Some(reason) = refused.data.reason.as_deref() else {
        panic!("a reason in both languages: {refused:?}");
    };
    assert_eq!(
        reason.korean,
        "fan: 쓸 수 없음(주소 없음) · fan2: 쓸 수 없음(주소 없음)"
    );
    assert_eq!(
        reason.english,
        "fan: Unavailable (no address) · fan2: Unavailable (no address)"
    );
    assert!(!client.notices.iter().any(|n| n.devices.iter().any(|d| {
        d.state == Known::Known(c::DevicePhase::Connected)
            || d.state == Known::Known(c::DevicePhase::Connecting)
    })));
    let _: c::ShutdownAccepted = client.ok(c::Method::Shutdown, &c::Shutdown {});
    assert_eq!(client.child.finish().exit_code, Some(0));
    let store = m::MachineStore::open_writer(case.root.clone()).unwrap();
    assert!(store.device_locks().unwrap().is_empty());
    assert!(store.survivors().unwrap().is_empty());
    assert!(store.bus_opens().unwrap().is_empty());
}
