use super::*;

pub(super) fn protected(case: &Case, port: u16) -> c::BenchFiles {
    protected_pack(case, port, false)
}

/// [`protected`] with the pack's reply deadline raised from 1 s to 30 s, for a case whose peer
/// answers every exchange with a whole frame: the call's deadline (5 s, the product's) then
/// bounds each exchange, and the peer's bytes decide the case instead of how soon a loaded
/// machine runs the driver. Before, a loaded machine ended the identity read of the connection
/// at 1 s with one byte of its reply (`absolute exchange deadline; received_hex=44`, package
/// LOAD-5). Not for a truncated reply: the 1 s is what ends it before the engine's own deadline
/// of the arming call (`arming_deadline`, the same 5 s from an earlier instant) would.
fn patient_protected(case: &Case, port: u16) -> c::BenchFiles {
    protected_pack(case, port, true)
}

fn protected_pack(case: &Case, port: u16, patient: bool) -> c::BenchFiles {
    let project = case.project.join("hbstudio.toml");
    fs::write(
        &project,
        fs::read_to_string(&project)
            .unwrap()
            .replace("[pack]", "[pack]\n\"example.protected\" = \"=0.1.0\""),
    )
    .unwrap();
    let parent = support::in_repository("fixtures/s4/protected_supply");
    let pack = case.project.join(".hbstudio/packs/example.protected");
    fs::create_dir(&pack).unwrap();
    for f in ["pack.toml", "supply.driver.toml"] {
        fs::copy(parent.join(f), pack.join(f)).unwrap();
    }
    if patient {
        let descriptor = pack.join("supply.driver.toml");
        let text = fs::read_to_string(&descriptor).unwrap();
        let fast = "reply_timeout = \"1 s\"";
        assert_eq!(text.matches(fast).count(), 1, "{text}");
        fs::write(&descriptor, text.replace(fast, "reply_timeout = \"30 s\"")).unwrap();
    }
    let found = hbs_files::FoundPack {
        folder: pack.clone(),
        manifest: hbs_files::read_input(&pack.join("pack.toml"), None).unwrap(),
    };
    let checked = hbs_files::load_pack_test(
        case.install.packs(),
        &found,
        &type_name("example.protected"),
    );
    assert!(
        checked
            .drivers
            .iter()
            .any(|d| d.driver.id == type_name("example.protected")),
        "{:?}",
        checked.parts.packs.last().unwrap().problems
    );
    let mut diagnostics = Vec::new();
    assert_eq!(
        hbs_cli::pack_enable(
            &hbs_cli::PackEnableRequest {
                folder: pack,
                interpreter: None
            },
            &case.install,
            &case.root,
            &mut &b"example.protected\n"[..],
            &mut Vec::new(),
            &mut diagnostics
        ),
        Ok(hbs_cli::PackEnableCode::Enabled),
        "{}",
        String::from_utf8_lossy(&diagnostics)
    );
    fs::copy(
        parent.join("rig.dut.toml"),
        case.project.join("duts/rig_a.dut.toml"),
    )
    .unwrap();
    let bench = case.project.join("protected.bench.toml");
    fs::write(&bench, format!("schema=1\nname='protected'\n[device.psu]\ndriver='example.protected'\naddress='tcp:127.0.0.1:{port}'\nexpect={{serial='EXAMPLE0001'}}\n[wiring]\nmain='psu.ep1.1'\n")).unwrap();
    inputs(case, bench)
}

#[test]
fn arming_queries_health_and_writes_then_reads_each_protection_and_watchdog() {
    if support::supervised(
        "bench_run::interactive::protection::arming_queries_health_and_writes_then_reads_each_protection_and_watchdog",
    ) {
        return;
    }
    // Every byte of these device requests is independently declared here. Reading the
    // initial value, tightening it, and checking what was accepted are distinct events.
    for healthy in [false, true] {
        let root = support::case_folder().join(if healthy { "healthy" } else { "unhealthy" });
        fs::create_dir(&root).unwrap();
        let case = Case::new(&root);
        case.driver();
        let mut steps: Vec<(&str, &[u8])> =
            vec![("HEALTH?\n", if healthy { b"READY\n" } else { b"FAULT\n" })];
        if healthy {
            steps.extend([
                ("PROT?\n", b"30 5\n".as_slice()),
                ("OVP 16\nPROT?\n", b"16 5\n"),
                ("PROT?\n", b"16 5\n"),
                ("OCP 3\nPROT?\n", b"16 3\n"),
                ("WATCH?\n", b"disarmed 0\n"),
                ("ARM 2\nWATCH?\n", b"armed 2\n"),
            ]);
        }
        steps.push((
            if healthy {
                "KICK\nOFF\nOUT?\n"
            } else {
                "OFF\nOUT?\n"
            },
            b"OFF\n",
        ));
        let exchanges: Vec<_> = steps
            .iter()
            .map(|(send, reply)| (send.len(), *reply))
            .collect();
        let peer = case.peer("protection.bytes", &exchanges);
        // The peer answers every exchange with a whole frame: the call deadline (5 s, the
        // product's) bounds each, not the pack's 1 s (package LOAD-6).
        let files = patient_protected(&case, peer.port());
        let mut client = Client::open(&case.folder);
        let open: c::BenchObservation = client.ok(c::Method::Connect, &files);
        assert!(
            open.devices
                .iter()
                .flat_map(|d| &d.evidence)
                .all(|e| e.kind != Known::Known(c::EvidenceKind::SoftwareOnly))
        );
        let mut approval = approve(&open);
        approval.unverified_safety = vec!["psu".into()];
        let result: c::BenchObservation = client.ok(c::Method::Arm, &approval);
        if healthy {
            assert_eq!(
                result.state,
                Known::Known(c::BenchPhase::Armed),
                "{result:?}"
            );
        } else {
            assert_eq!(result.state, Known::Known(c::BenchPhase::Disarmed));
            assert!(
                result
                    .detail
                    .as_deref()
                    .is_some_and(|s| s.contains("health_unconfirmed"))
            );
        }
        let done: c::BenchObservation = client.ok(
            c::Method::CloseBench,
            &c::BenchConnection {
                session: open.session,
            },
        );
        assert!(done.closed, "{done:?}");
        let _: c::ShutdownAccepted = client.ok(c::Method::Shutdown, &c::Shutdown {});
        assert_eq!(client.child.finish().exit_code, Some(0));
        peer.finish();
        let device = fs::read_to_string(root.join("protection.bytes")).unwrap();
        let (_, bytes) = device.split_once('\n').unwrap();
        assert_eq!(
            bytes,
            format!(
                "ID?\n{}",
                steps.iter().map(|(send, _)| *send).collect::<String>()
            )
        );
        let store = m::MachineStore::open_writer(case.root.clone()).unwrap();
        assert!(store.device_locks().unwrap().is_empty() && store.survivors().unwrap().is_empty());
    }
}

#[test]
fn a_limit_without_device_protection_names_the_software_only_bound() {
    if support::supervised(
        "bench_run::interactive::protection::a_limit_without_device_protection_names_the_software_only_bound",
    ) {
        return;
    }
    let case = Case::new(&support::case_folder());
    // The peer answers every request in full: the call deadline (5 s, the product's) bounds each
    // exchange, not the demo pack's 200 ms (package LOAD-6).
    case.patient_driver();
    let peer = case.peer("no-protection.bytes", &[(12, b"STOPPED\n")]);
    let dut = case.project.join("duts/rig_a.dut.toml");
    fs::write(
        &dut,
        fs::read_to_string(&dut).unwrap()
            + "\n[role.cooler.limits]\nspeed='fan_speed'\n[limit.fan_speed]\nmax='3000 rpm'\n",
    )
    .unwrap();
    let mut client = Client::open(&case.folder);
    let files = inputs(&case, case.bench(peer.port()));
    let open: c::BenchObservation = client.ok(c::Method::Connect, &files);
    let rows = &open.devices[0].evidence;
    let limits = rows
        .iter()
        .filter(|e| e.kind == Known::Known(c::EvidenceKind::SoftwareOnly))
        .collect::<Vec<_>>();
    assert_eq!(limits.len(), 1);
    assert_eq!(limits[0].subject.role.as_deref(), Some("cooler"));
    assert_eq!(limits[0].subject.path.as_deref(), Some("limit.fan_speed"));
    assert_eq!(limits[0].observed, Some(c::EvidenceValue::Bool(true)));
    let close: c::BenchObservation = client.ok(
        c::Method::CloseBench,
        &c::BenchConnection {
            session: open.session,
        },
    );
    assert!(close.closed);
    let _: c::ShutdownAccepted = client.ok(c::Method::Shutdown, &c::Shutdown {});
    assert_eq!(client.child.finish().exit_code, Some(0));
    peer.finish();
}

#[test]
fn safety_requested_while_arming_cancels_the_device_exchange_before_safing() {
    if support::supervised(
        "bench_run::interactive::protection::safety_requested_while_arming_cancels_the_device_exchange_before_safing",
    ) {
        return;
    }
    let case = Case::new(&support::case_folder());
    case.driver();
    // A silent device never confirms what happened to the interrupted protection read.
    let peer = case.peer("arm-interrupted.bytes", &[(8, b"READY\n"), (6, b"")]);
    let awaiting = b"ID?\nHEALTH?\nPROT?\n".len();
    // The protection read is held until the safety request cancels it: the pack's 1 s would end
    // it first when a loaded machine is slow to deliver that request. With 30 s the arming
    // call's deadline (5 s, the product's) bounds it (package LOAD-6).
    let files = patient_protected(&case, peer.port());
    let mut client = Client::open(&case.folder);
    let open: c::BenchObservation = client.ok(c::Method::Connect, &files);
    let id = c::BenchConnection {
        session: open.session,
    };
    let mut approval = approve(&open);
    approval.unverified_safety = vec!["psu".into()];
    let arm = client.send(c::Method::Arm, &approval);
    let peer = client.received(peer, awaiting);
    let safe = client.send(c::Method::MakeSafe, &id);
    // The interrupted arm and the safety request are outstanding together.
    // A response may also arrive while we are observing the phase transition.
    let mut replies = std::collections::BTreeMap::new();
    while replies.len() < 2 {
        let message = client.read();
        if let MessageKind::Response { id, .. } = &message.kind {
            let Id::Number(number) = id else {
                panic!("unexpected response id {id:?}")
            };
            let id = number.parse::<u32>().unwrap();
            assert!(id == arm || id == safe, "unexpected reply {id}");
            assert!(
                replies.insert(id, message).is_none(),
                "duplicate reply {id}"
            );
        }
    }
    assert!(
        client
            .notices
            .iter()
            .any(|r| r.state == Known::Known(c::BenchPhase::MakingSafe))
    );
    let interrupted = replies.remove(&arm).unwrap();
    let rejected = c::BenchObservation::decode(interrupted.field("result").unwrap())
        .unwrap()
        .value;
    assert_eq!(rejected.state, Known::Known(c::BenchPhase::MakingSafe));
    assert!(
        rejected
            .detail
            .as_deref()
            .is_some_and(|why| why.contains("arming_interrupted")),
        "{rejected:?}"
    );
    let answer = replies.remove(&safe).unwrap();
    let ended = c::BenchObservation::decode(answer.field("result").unwrap())
        .unwrap()
        .value;
    assert_eq!(
        ended.state,
        Known::Known(c::BenchPhase::SafeUnconfirmed),
        "{ended:?}"
    );
    assert_eq!(
        ended.channels[0].outcome,
        Some(Known::Known(c::ChannelOutcome::Unknown))
    );
    assert!(
        ended.idle_time.is_none()
            && client
                .notices
                .iter()
                .all(|r| r.state != Known::Known(c::BenchPhase::Armed))
    );
    client.refused(c::Method::Keep, &id);
    // Disarmed, but the bench is still connected when the input ends.
    client.child.close_input();
    assert_eq!(client.child.finish().exit_code, LOST_WHILE_HELD);
    peer.finish();
    let raw = fs::read_to_string(case.folder.join("arm-interrupted.bytes")).unwrap();
    assert_eq!(
        raw.lines().skip(1).collect::<Vec<_>>(),
        ["ID?", "HEALTH?", "PROT?", "OFF"]
    );
}

const ARM_BYTES: [(&str, &[u8]); 7] = [
    ("HEALTH?\n", b"READY\n"),
    ("PROT?\n", b"30 5\n"),
    ("OVP 16\nPROT?\n", b"16 5\n"),
    ("PROT?\n", b"16 5\n"),
    ("OCP 3\nPROT?\n", b"16 3\n"),
    ("WATCH?\n", b"disarmed 0\n"),
    ("ARM 2\nWATCH?\n", b"armed 2\n"),
];

/// Each turn is a physical reply boundary, including a write followed by its independent
/// read when the descriptor does not declare any reply to the write itself.
fn device_read_fault(label: &str, at: usize, reply: &[u8], restoration: bool) {
    let root = support::case_folder().join(label);
    fs::create_dir(&root).unwrap();
    let case = Case::new(&root);
    case.driver();
    let mut steps = ARM_BYTES[..=at].to_vec();
    steps[at].1 = reply;
    // A complete bad frame has an exchange boundary. Respond to each bounded
    // rollback and to the independent end-state check on that same connection.
    // A truncated reply times out (the pack's 1 s, the stall the case is about) and only the
    // saved EOF off is writable there.
    let framed = reply.ends_with(b"\n");
    if framed {
        if at == 6 {
            steps.push(("ARM 2\nWATCH?\n", b"armed 2\n"));
        }
        if at >= 4 {
            steps.push(("OCP 3\nPROT?\n", b"16 3\n"));
        }
        if at >= 2 {
            steps.push(("OVP 16\nPROT?\n", b"16 3\n"));
        }
        steps.push(("OFF\nOUT?\n", b"OFF\n"));
    }
    let exchanges = steps
        .iter()
        .map(|(request, reply)| (request.len(), *reply))
        .collect::<Vec<_>>();
    let peer = case.peer("device.bytes", &exchanges);
    let files = if framed {
        patient_protected(&case, peer.port())
    } else {
        protected(&case, peer.port())
    };
    let mut client = Client::open(&case.folder);
    let open: c::BenchObservation = client.ok(c::Method::Connect, &files);
    let mut approval = approve(&open);
    approval.unverified_safety = vec!["psu".into()];
    let result: c::BenchObservation = client.ok(c::Method::Arm, &approval);
    assert_ne!(
        result.state,
        Known::Known(c::BenchPhase::Armed),
        "{label}: {result:?}"
    );
    if restoration {
        assert_eq!(
            result.detail.as_deref(),
            Some("protection_unconfirmed"),
            "{label}: {result:?}"
        );
    }
    assert!(result.idle_time.is_none() && result.permit.is_none());
    assert!(
        client
            .notices
            .iter()
            .all(|r| r.state != Known::Known(c::BenchPhase::Armed))
    );
    let session = c::BenchConnection {
        session: open.session,
    };
    client.refused(c::Method::Keep, &session);
    assert!(
        result
            .channels
            .iter()
            .all(|ch| ch.outcome != Some(Known::Known(c::ChannelOutcome::Confirmed)))
    );
    // Never armed, but the bench is still connected when the input ends.
    client.child.close_input();
    assert_eq!(client.child.finish().exit_code, LOST_WHILE_HELD);
    peer.finish();
    let bytes = fs::read_to_string(root.join("device.bytes")).unwrap();
    let (_, data) = bytes.split_once('\n').unwrap();
    let expected = "ID?\n".to_owned()
        + &steps
            .iter()
            .map(|(request, _)| *request)
            .collect::<String>();
    let expected = if framed { expected } else { expected + "OFF\n" };
    assert_eq!(data, expected, "{label}");
    assert!(
        !data.lines().any(|l| matches!(l, "ON" | "KICK")),
        "{label}: {data}"
    );
}

#[test]
fn malformed_protection_and_watchdog_readback_frames_cannot_authorize_the_resident_bench() {
    if support::supervised(
        "bench_run::interactive::protection::malformed_protection_and_watchdog_readback_frames_cannot_authorize_the_resident_bench",
    ) {
        return;
    }
    for (label, at, bad) in [
        ("ovp-short", 2, b"16 ".as_slice()),
        ("ovp-extra", 2, b"16 5 EXTRA\n"),
        ("ocp-short", 4, b"16 "),
        ("ocp-extra", 4, b"16 3 EXTRA\n"),
        ("watchdog-short", 6, b"armed "),
        ("watchdog-extra", 6, b"armed 2 EXTRA\n"),
    ] {
        device_read_fault(label, at, bad, false);
    }
}
#[test]
fn malformed_initial_health_protection_and_watchdog_bytes_cannot_supply_previous_settings() {
    if support::supervised(
        "bench_run::interactive::protection::malformed_initial_health_protection_and_watchdog_bytes_cannot_supply_previous_settings",
    ) {
        return;
    }
    for (label, at, bad) in [
        ("health-short", 0, b"REA".as_slice()),
        ("health-extra", 0, b"READY EXTRA\n"),
        ("ovp-prior", 1, b"30\n"),
        ("ocp-prior", 3, b"16 EXTRA EXTRA\n"),
        ("watchdog-prior", 5, b"disarmed\n"),
    ] {
        device_read_fault(label, at, bad, false);
    }
}
#[test]
fn out_of_range_device_bytes_restore_each_protection_before_refusing_arm() {
    if support::supervised(
        "bench_run::interactive::protection::out_of_range_device_bytes_restore_each_protection_before_refusing_arm",
    ) {
        return;
    }
    for (label, at, bad) in [
        ("ovp-high", 2, b"17 5\n".as_slice()),
        ("ocp-high", 4, b"16 4\n"),
        ("watchdog-long", 6, b"armed 60\n"),
    ] {
        device_read_fault(label, at, bad, true);
    }
}
