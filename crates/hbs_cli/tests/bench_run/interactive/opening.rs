use super::*;
use hbs_wire::device;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Fault {
    Refused,
    Silent,
    ChildExit,
    ControlEof,
}

pub(super) fn method_of(line: &str) -> Option<device::Method> {
    let MessageKind::Request { method, .. } = Message::parse(line.as_bytes()).ok()?.kind else {
        return None;
    };
    device::Method::parse(&method)
}

fn driver_fault(
    case: &Case,
    client: &mut Client,
    files: &c::BenchFiles,
    discovery: bool,
    fault: Fault,
) {
    let exe = case.install.driver_std();
    let log = hbs_testkit::peer::journal_path(exe);
    let method = if discovery {
        device::Method::DriverDiscover
    } else {
        device::Method::DeviceOpen
    };
    let template = include_str!("../../../../../fixtures/s4/control/opening-fault.peer");
    let (_, suffix) = template.split_once("> REQUEST\n").unwrap();
    let first = template.lines().take(3).collect::<Vec<_>>().join("\n");
    let tail = match fault {
        Fault::Refused => suffix.trim_end(),
        Fault::Silent | Fault::ControlEof => "! hold",
        Fault::ChildExit => "! exit 19",
    };
    let script = format!("{first}\n> {}\n{tail}\n", method.as_str())
        .replace("HOST_VERSION", env!("CARGO_PKG_VERSION"))
        .replace("PACK_DIGEST", f::trust_demo_v2().entries[0].digest.hex());
    fs::write(hbs_testkit::peer::script_path(exe), script).unwrap();
    let id = if discovery {
        let _: c::BenchObservation = client.ok(c::Method::Inspect, files);
        client.send(
            c::Method::Discover,
            &c::DiscoveryQuery {
                driver: "demo.fan_ascii".into(),
                transport: "serial".into(),
            },
        )
    } else {
        client.send(c::Method::Connect, files)
    };
    hbs_testkit::wait_for_journal_line(&log, Duration::from_secs(10), |s| {
        method_of(s) == Some(method)
    })
    .unwrap();
    let store = m::MachineStore::open_writer(case.root.clone()).unwrap();
    if fault == Fault::ControlEof {
        let locks = store.device_locks().unwrap();
        assert_eq!(locks.len(), usize::from(!discovery));
        client.child.close_input();
    } else {
        let reply = client.response(id);
        let rejection = c::ErrorObject::decode(
            reply
                .field("error")
                .unwrap_or_else(|| panic!("{fault:?}: {}", reply.raw())),
        )
        .unwrap()
        .value;
        let reason = rejection.data.detail.unwrap();
        match fault {
            Fault::Refused => assert!(reason.contains("EXAMPLE_REFUSAL"), "{reason}"),
            Fault::Silent => assert!(reason.contains("기한"), "{reason}"),
            Fault::ChildExit => assert!(
                reason.contains("출력이 닫혔다")
                    || reason.contains("19")
                    || reason.contains("종료")
                    || reason.contains("상실"),
                "{reason}"
            ),
            Fault::ControlEof => unreachable!(),
        }
        assert!(store.device_locks().unwrap().is_empty());
        let _: c::ShutdownAccepted = client.ok(c::Method::Shutdown, &c::Shutdown {});
    }
}

fn opening_faults(discovery: bool) {
    let folder = support::case_folder();
    for fault in [
        Fault::Refused,
        Fault::Silent,
        Fault::ChildExit,
        Fault::ControlEof,
    ] {
        let root = folder.join(format!("{fault:?}"));
        fs::create_dir(&root).unwrap();
        let case = Case::new(&root);
        let exe = case.install.driver_std();
        fs::copy(support::built("hbs-peer.exe"), exe).unwrap();
        let files = inputs(&case, case.bench(1));
        let mut client = Client::open(&case.folder);
        driver_fault(&case, &mut client, &files, discovery, fault);
        assert_eq!(client.child.finish().exit_code, Some(0), "{fault:?}");
        let received = fs::read_to_string(hbs_testkit::peer::journal_path(exe)).unwrap();
        assert_eq!(
            received.lines().filter_map(method_of).collect::<Vec<_>>(),
            [
                device::Method::Initialize,
                if discovery {
                    device::Method::DriverDiscover
                } else {
                    device::Method::DeviceOpen
                }
            ],
            "{received}"
        );
        let store = m::MachineStore::open_writer(case.root.clone()).unwrap();
        assert!(store.device_locks().unwrap().is_empty() && store.survivors().unwrap().is_empty());
    }
}

#[test]
fn discovery_refusal_silence_exit_and_control_eof_never_open_equipment() {
    if !support::supervised(
        "bench_run::interactive::opening::discovery_refusal_silence_exit_and_control_eof_never_open_equipment",
    ) {
        opening_faults(true);
    }
}
#[test]
fn connect_refusal_silence_exit_and_control_eof_never_install_a_plan_or_arm() {
    if !support::supervised(
        "bench_run::interactive::opening::connect_refusal_silence_exit_and_control_eof_never_install_a_plan_or_arm",
    ) {
        opening_faults(false);
    }
}

#[test]
fn a_competing_connect_preserves_the_first_owners_lock_and_device() {
    if support::supervised(
        "bench_run::interactive::opening::a_competing_connect_preserves_the_first_owners_lock_and_device",
    ) {
        return;
    }
    let case = Case::new(&support::case_folder());
    case.driver();
    let peer = case.peer("owned.bytes", &[(12, b"STOPPED\n")]);
    let files = inputs(&case, case.bench(peer.port()));
    let store = m::MachineStore::open_writer(case.root.clone()).unwrap();
    let mut first = Client::open(&case.folder);
    let open: c::BenchObservation = first.ok(c::Method::Connect, &files);
    let locks = store.device_locks().unwrap();
    assert_eq!(locks.len(), 1);
    let mut second = Client::open(&case.folder);
    let why = second
        .refused(c::Method::Connect, &files)
        .data
        .detail
        .unwrap();
    assert!(why.contains(&locks[0].owner.session), "{why}");
    assert_eq!(store.device_locks().unwrap(), locks);
    let _: c::ShutdownAccepted = second.ok(c::Method::Shutdown, &c::Shutdown {});
    assert_eq!(second.child.finish().exit_code, Some(0));
    let closed: c::BenchObservation = first.ok(
        c::Method::CloseBench,
        &c::BenchConnection {
            session: open.session,
        },
    );
    assert!(closed.closed);
    let _: c::ShutdownAccepted = first.ok(c::Method::Shutdown, &c::Shutdown {});
    assert_eq!(first.child.finish().exit_code, Some(0));
    peer.finish();
    let bytes = fs::read_to_string(case.folder.join("owned.bytes")).unwrap();
    assert_eq!(
        bytes.lines().skip(1).collect::<Vec<_>>(),
        ["ID?", "STOP", "STATE?"]
    );
    assert!(store.device_locks().unwrap().is_empty() && store.survivors().unwrap().is_empty());
}
