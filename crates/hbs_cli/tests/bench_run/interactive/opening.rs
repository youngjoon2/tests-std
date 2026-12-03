use super::*;
use hbs_wire::device;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Fault {
    Refused,
    Silent,
    ChildExit,
    ControlEof,
}

pub(super) fn assert_first_failure(report: &c::BenchObservation, fault: Fault, device: &str) {
    let row = report.devices.iter().find(|d| d.device == device).unwrap();
    let items = row
        .evidence
        .iter()
        .filter(|e| e.kind == Known::Known(c::EvidenceKind::FirstExchangeFailure))
        .collect::<Vec<_>>();
    assert_eq!(
        items.len(),
        1,
        "{fault:?} {device}: {items:?}; {:?}",
        report.detail
    );
    let (kind, raw) = match fault {
        Fault::Refused => ("rejected", Some("EXAMPLE_REFUSAL")),
        Fault::Silent => ("deadline", None),
        Fault::ChildExit => ("stdout_closed", None),
        Fault::ControlEof => panic!("no control reply after EOF"),
    };
    assert_eq!(
        (items[0].observed.as_ref(), items[0].detail.as_deref()),
        (Some(&c::EvidenceValue::Text(kind.into())), raw),
        "{fault:?} {items:?}"
    );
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
    client.journal_line(&log, method.as_str(), |s| method_of(s) == Some(method));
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
            Fault::Silent => assert_eq!(reason, "deadline"),
            Fault::ChildExit => assert_eq!(reason, "stdout_closed"),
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
        // A refused opening ends with `engine.shutdown` (0). The end of the input during a
        // discovery cuts off no connection (0); during a connection's opening, whose device
        // lock is taken, it does (J73's open-bench boundary).
        let code = if fault == Fault::ControlEof && !discovery {
            LOST_WHILE_HELD
        } else {
            Some(0)
        };
        assert_eq!(client.child.finish().exit_code, code, "{fault:?}");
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

/// The second engine's connect to a device the first holds is refused with the first's session,
/// and the first keeps its lock and its device until it closes the bench itself.
///
/// While the case starts the second engine and waits for its answers, the first holds an open
/// bench: its lease (3 s, the product's) goes on, so it gets its heartbeat beside the second's
/// (`Client::read_beside`, package LOAD). Before, it got none until the case turned back to it;
/// on a loaded machine the second's start and answers took longer than 3 s, the first lost its
/// control, made the bench safe and released the lock, and the second then opened the device (its
/// connect failed on the peer, which takes one connection) or the first's stdout ended before its
/// close. The second ends after the first closed the bench: from then on the first holds nothing.
///
/// The case is not about the demo pack's 200 ms reply deadline: the peer answers the identity
/// read and the close's readback in full. With the patient driver the call's deadline (5 s, the
/// product's) bounds them. Before, a loaded machine ended the first's identity read at 200 ms
/// (`absolute exchange deadline`) and its connect was refused (package LOAD-5).
#[test]
fn a_competing_connect_preserves_the_first_owners_lock_and_device() {
    if support::supervised(
        "bench_run::interactive::opening::a_competing_connect_preserves_the_first_owners_lock_and_device",
    ) {
        return;
    }
    let case = Case::new(&support::case_folder());
    case.patient_driver();
    let peer = case.peer("owned.bytes", &[(12, b"STOPPED\n")]);
    let files = inputs(&case, case.bench(peer.port()));
    let store = m::MachineStore::open_writer(case.root.clone()).unwrap();
    let mut first = Client::open(&case.folder);
    let open: c::BenchObservation = first.ok(c::Method::Connect, &files);
    let locks = store.device_locks().unwrap();
    assert_eq!(locks.len(), 1);
    let mut second = Client::open_beside(&case.folder, &mut [&mut first]);
    let why = second
        .refused_beside(c::Method::Connect, &files, &mut [&mut first])
        .data
        .detail
        .unwrap();
    assert!(why.contains(&locks[0].owner.session), "{why}");
    assert_eq!(store.device_locks().unwrap(), locks);
    let _: c::ShutdownAccepted =
        second.ok_beside(c::Method::Shutdown, &c::Shutdown {}, &mut [&mut first]);
    let closed: c::BenchObservation = first.ok(
        c::Method::CloseBench,
        &c::BenchConnection {
            session: open.session,
        },
    );
    assert!(closed.closed);
    assert_eq!(second.child.finish().exit_code, Some(0));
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

fn bus_case(case: &Case, port: u16) -> c::BenchFiles {
    fs::write(
        case.project.join("duts/rig_a.dut.toml"),
        "schema=1\nname='rig_a'\n[role.bus]\ntype='can'\n",
    )
    .unwrap();
    inputs(case, super::super::commands::can_bench(case, port))
}

#[test]
fn bus_on_is_recorded_before_the_byte_reply_and_only_an_independent_off_read_clears_it() {
    if support::supervised(
        "bench_run::interactive::opening::bus_on_is_recorded_before_the_byte_reply_and_only_an_independent_off_read_clears_it",
    ) {
        return;
    }
    let case = Case::new(&support::case_folder());
    case.driver();
    let digest = super::super::commands::install_loopback_can(&case);
    let log = case.folder.join("can.bytes");
    let peer = hbs_testkit::loopback_peer(
        vec![hbs_testkit::Exchange {
            receive: 2,
            reply: b"?\r".to_vec(),
        }],
        &log,
        Duration::from_secs(20),
    );
    let files = bus_case(&case, peer.port());
    peer.hold_reply(2);
    let mut client = Client::open(&case.folder);
    let id = client.send(c::Method::Connect, &files);
    let peer = client.received(peer, 2);
    let store = m::MachineStore::open_writer(case.root.clone()).unwrap();
    let entries = store.bus_opens().unwrap();
    assert_eq!(entries.len(), 1);
    let entry = &entries[0];
    assert_eq!(entry.device.as_str(), "controller");
    assert_eq!(entry.pack_digest, digest);
    assert_eq!(entry.roles, [(name("bus"), None)]);
    assert!(store.survivors().unwrap().is_empty());
    assert_eq!(store.device_locks().unwrap()[0].owner, entry.owner);
    peer.release_reply();
    assert!(client.response(id).field("error").is_some());
    let _: c::ShutdownAccepted = client.ok(c::Method::Shutdown, &c::Shutdown {});
    assert_eq!(client.child.finish().exit_code, Some(0));
    peer.finish();
    assert!(fs::read(&log).unwrap().ends_with(b"\nO\r"));
    assert_eq!(store.bus_opens().unwrap(), entries);
    assert!(store.device_locks().unwrap().is_empty());
    let bench_path = PathBuf::from(&files.bench.path);
    let original = fs::read_to_string(&bench_path).unwrap();
    fs::write(
        &bench_path,
        original.replace(entry.address.as_str(), "tcp:127.0.0.1:1"),
    )
    .unwrap();
    let wrong = hbs_cli::safe(
        &hbs_cli::SafeRequest {
            bench: bench_path.clone(),
        },
        &case.install,
        &case.root,
        &mut Vec::new(),
        &mut Vec::new(),
    );
    assert_eq!(wrong, Ok(SafeCode::Unconfirmed));
    assert_eq!(store.bus_opens().unwrap(), entries);
    fs::write(&bench_path, original).unwrap();
    let mut stale = entry.clone();
    stale.owner.session.push_str("-old");
    assert!(store.settle_bus_open(&stale).is_err());
    let exe = case.install.driver_std();
    fs::copy(support::built("hbs-peer.exe"), exe).unwrap();
    let journal = hbs_testkit::peer::journal_path(exe);
    let script = include_str!("../../../../../fixtures/s4/control/bus-open-recovery.peer")
        .replace("PACK_DIGEST", digest.hex());
    for (observed, expected) in [("on", SafeCode::Unconfirmed), ("off", SafeCode::Confirmed)] {
        let mut lines = script.replace("BUS_STATE", observed);
        if observed == "on" {
            lines.truncate(lines.find("> device.close").unwrap());
            lines.push_str("! hold\n");
        }
        fs::write(hbs_testkit::peer::script_path(exe), lines).unwrap();
        let mut err = Vec::new();
        let mut out = Vec::new();
        let response = hbs_cli::safe(
            &hbs_cli::SafeRequest {
                bench: PathBuf::from(&files.bench.path),
            },
            &case.install,
            &case.root,
            &mut out,
            &mut err,
        );
        assert_eq!(
            response,
            Ok(expected),
            "{} {}",
            String::from_utf8_lossy(&out),
            String::from_utf8_lossy(&err)
        );
        assert_eq!(store.bus_opens().unwrap().is_empty(), observed == "off");
        let bytes = fs::read_to_string(&journal).unwrap();
        let requests = bytes
            .lines()
            .filter(|l| !l.starts_with("# "))
            .collect::<Vec<_>>();
        let methods = requests
            .iter()
            .filter_map(|line| method_of(line))
            .collect::<Vec<_>>();
        assert_eq!(
            methods[..3],
            [
                device::Method::Initialize,
                device::Method::DeviceOpen,
                device::Method::DeviceInvoke
            ]
        );
        assert_eq!(
            &methods[3..],
            if observed == "off" {
                &[device::Method::DeviceClose][..]
            } else {
                &[][..]
            }
        );
        let open = Message::parse(requests[1].as_bytes()).unwrap();
        assert_eq!(
            device::DeviceOpen::decode(open.field("params").unwrap())
                .unwrap()
                .value
                .mode,
            Known::Known(device::OpenMode::SafeOnly)
        );
        let call = Message::parse(requests[2].as_bytes()).unwrap();
        assert_eq!(
            device::Invoke::decode(call.field("params").unwrap())
                .unwrap()
                .value
                .verb,
            "state"
        );
        fs::rename(
            &journal,
            case.folder.join(format!("recovery-{observed}.journal")),
        )
        .unwrap();
    }
}
#[test]
fn accepted_bus_open_stays_recorded_until_the_live_bus_off_readback() {
    if support::supervised(
        "bench_run::interactive::opening::accepted_bus_open_stays_recorded_until_the_live_bus_off_readback",
    ) {
        return;
    }
    let case = Case::new(&support::case_folder());
    case.driver();
    super::super::commands::install_loopback_can(&case);
    let log = case.folder.join("can-close.bytes");
    let exchanges = [(2, &b"\r"[..]), (2, &b"\r"[..]), (2, &b"fC6--0\r"[..])]
        .into_iter()
        .map(|(receive, reply)| hbs_testkit::Exchange {
            receive,
            reply: reply.into(),
        })
        .collect();
    let peer = hbs_testkit::loopback_peer(exchanges, &log, Duration::from_secs(20));
    let files = bus_case(&case, peer.port());
    let mut client = Client::open(&case.folder);
    let opened: c::BenchObservation = client.ok(c::Method::Connect, &files);
    let store = m::MachineStore::open_writer(case.root.clone()).unwrap();
    assert_eq!(store.bus_opens().unwrap().len(), 1);
    let closed: c::BenchObservation = client.ok(
        c::Method::CloseBench,
        &c::BenchConnection {
            session: opened.session,
        },
    );
    assert!(
        closed.closed
            && closed.channels[0].outcome == Some(Known::Known(c::ChannelOutcome::Confirmed)),
        "{closed:?}"
    );
    assert!(store.bus_opens().unwrap().is_empty());
    let _: c::ShutdownAccepted = client.ok(c::Method::Shutdown, &c::Shutdown {});
    assert_eq!(client.child.finish().exit_code, Some(0));
    peer.finish();
    assert!(fs::read(&log).unwrap().ends_with(b"\nO\rC\rf\r"));
}
