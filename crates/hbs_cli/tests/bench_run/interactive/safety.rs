use super::*;

fn run_request(case: &Case, req: &BenchRunRequest, generation: u64) -> c::Start {
    let test = pin(&req.run.tests[0].path);
    let dut = pin(&case.project.join("duts/rig_a.dut.toml"));
    let bytes = format!(
        "test sha256:{}\ndut sha256:{}\nregistry sha256:2d0e15924852a33722af1a1f75c30ccaefa773a3ae776605d3b83b6e4b96d4ca\n",
        test.sha256, dut.sha256
    );
    c::Start {
        bench_session: Some(generation),
        target: Known::Known(c::Target::Bench),
        tests: vec![test],
        profile_chain: vec![dut],
        input_sha256: hbs_files::digest(bytes.as_bytes()).hex().into(),
        selection: c::Selection {
            tests: vec![],
            tags: vec![],
        },
        output_parent: req.run.out.to_str().unwrap().into(),
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Position {
    Idle,
    Running,
    EndReadback,
}

fn explicit_safety(position: Position) {
    let case = Case::new(&support::case_folder());
    case.driver();
    let end = position == Position::EndReadback;
    let peer = case.peer(
        "device.bytes",
        &[
            (if end { 23 } else { 12 }, b"STOPPED\n"),
            (12, b"STOPPED\n"),
        ],
    );
    if end {
        peer.hold_reply(27);
    }
    let req = case.request(
        peer.port(),
        if end {
            START
        } else {
            "uses demo.fan cooler\n\ntest Spin\n  wait 60 s\n  cooler.start\n"
        },
        "runs",
    );
    let files = inputs(&case, req.bench.clone());
    let mut client = Client::open(&case.folder);
    let opened: c::BenchObservation = client.ok(c::Method::Connect, &files);
    let approval = approve(&opened);
    let armed: c::BenchObservation = client.ok(c::Method::Arm, &approval);
    assert_eq!(armed.state, Known::Known(c::BenchPhase::Armed));
    let session = c::BenchConnection {
        session: armed.session,
    };
    let start = run_request(&case, &req, armed.session);
    let running = if position == Position::Idle {
        None
    } else {
        let c::StartReply::Started(r) = client.ok(c::Method::Start, &start) else {
            panic!("expected a running selection")
        };
        Some(r.run)
    };
    if end {
        peer.wait_received(27); // ID?, START, release STOP, device.safe STOP, confirmation STATE?
    }
    if position == Position::Running {
        while !client
            .notices
            .iter()
            .any(|notice| notice.state == Known::Known(c::BenchPhase::Running))
        {
            client.read();
        }
    }
    let id = client.send(c::Method::MakeSafe, &session);
    if end {
        // The first control request has been consumed while the readback remains held.
        let _ = client.refused(c::Method::Keep, &session);
        peer.release_reply();
    }
    let result = client.response(id);
    let safe = c::BenchObservation::decode(result.field("result").unwrap())
        .unwrap()
        .value;
    assert_eq!(
        safe.state,
        Known::Known(c::BenchPhase::SafeConfirmed),
        "{safe:?}"
    );
    assert_eq!(safe.detail.as_deref(), Some("safety_requested"));
    assert!(safe.idle_time.is_none());
    assert_eq!(
        safe.channels[0].outcome,
        Some(Known::Known(c::ChannelOutcome::Confirmed))
    );
    if let Some(run) = running {
        while client.finished.is_empty() {
            client.read();
        }
        let ended = client.finished.pop().unwrap();
        assert_eq!(ended.run, run);
        let record = hbs_run_store::read_run(Path::new(&ended.directory)).unwrap();
        assert_eq!(record.events.iter().filter(|row| matches!(&row.body, hbs_record::EventBody::Arm(a) if a.state == hbs_record::ArmState::Disarmed && a.reason.as_ref().is_some_and(|r| r.kind == "safety_requested"))).count(), 1);
    }
    assert!(
        client
            .refused(c::Method::Keep, &session)
            .data
            .detail
            .is_some()
    );
    let permit = c::BenchPermitRequest {
        approval: approval.clone(),
        expires_utc: 4_102_444_800,
        without_watchdog: Some(true),
        test_bundle: None,
    };
    assert!(
        client
            .refused(c::Method::IssuePermit, &permit)
            .data
            .detail
            .is_some()
    );
    assert!(matches!(
        client.ok(c::Method::Start, &start),
        c::StartReply::NotStarted(_)
    ));
    let armed: c::BenchObservation = client.ok(c::Method::Arm, &approval);
    assert_eq!(armed.state, Known::Known(c::BenchPhase::Armed));
    let closed: c::BenchObservation = client.ok(c::Method::CloseBench, &session);
    assert!(closed.closed);
    let _: c::ShutdownAccepted = client.ok(c::Method::Shutdown, &c::Shutdown {});
    assert_eq!(client.child.finish().exit_code, Some(0));
    peer.finish();
    let journal = fs::read_to_string(case.folder.join("device.bytes")).unwrap();
    let lines: Vec<_> = journal.lines().skip(1).collect();
    if end {
        assert_eq!(
            lines,
            ["ID?", "START", "STOP", "STOP", "STATE?", "STOP", "STATE?"]
        );
    } else {
        assert_eq!(lines, ["ID?", "STOP", "STATE?", "STOP", "STATE?"]);
    }
}

#[test]
fn explicit_safety_during_end_readback_revokes_once() {
    if !support::supervised(
        "bench_run::interactive::safety::explicit_safety_during_end_readback_revokes_once",
    ) {
        explicit_safety(Position::EndReadback);
    }
}
#[test]
fn explicit_safety_during_run_revokes_once() {
    if !support::supervised(
        "bench_run::interactive::safety::explicit_safety_during_run_revokes_once",
    ) {
        explicit_safety(Position::Running);
    }
}
#[test]
fn explicit_safety_while_idle_revokes_once() {
    if !support::supervised(
        "bench_run::interactive::safety::explicit_safety_while_idle_revokes_once",
    ) {
        explicit_safety(Position::Idle);
    }
}

/// The adapter is still live after an acknowledged STOP whose confirmation reading
/// belongs to a group the driver does not offer. Hold its *EOF* STOP acknowledgement
/// to observe the process and the machine lock before and after completion.
#[test]
fn unconfirmed_close_keeps_the_adapter_plan_and_lock_until_its_eof_stop_finishes() {
    if support::supervised(
        "bench_run::interactive::safety::unconfirmed_close_keeps_the_adapter_plan_and_lock_until_its_eof_stop_finishes",
    ) {
        return;
    }
    use hbs_cli::MachineProcesses;
    let case = Case::new(&support::case_folder());
    case.driver();
    let pack = case.project.join(".hbstudio/packs/demo");
    let ty = pack.join("types/fan.type.toml");
    fs::write(
        &ty,
        fs::read_to_string(&ty)
            .unwrap()
            .replace("[reading.state]", "[group.feedback.reading.state]"),
    )
    .unwrap();
    let desc = pack.join("fan.driver.toml");
    let text = fs::read_to_string(&desc)
        .unwrap()
        .replace("200 ms", "2 s")
        .replace(
            "[verb.stop]\nsend = \"STOP\"",
            "[verb.stop]\nsend = \"STOP\"\nreply = \"ACK\"",
        );
    let begin = text.find("[reading.state]").unwrap();
    let end = text[begin..].find("[safe]").unwrap() + begin;
    let mut text = text;
    text.replace_range(begin..end, "");
    fs::write(&desc, text).unwrap();
    let mut diag = Vec::new();
    let enabled = hbs_cli::pack_enable(
        &hbs_cli::PackEnableRequest {
            folder: pack,
            interpreter: None,
        },
        &case.install,
        &case.root,
        &mut &b"demo\n"[..],
        &mut Vec::new(),
        &mut diag,
    );
    assert_eq!(
        enabled,
        Ok(hbs_cli::PackEnableCode::Enabled),
        "{}",
        String::from_utf8_lossy(&diag)
    );
    let peer = case.peer("eof-close.bytes", &[(5, b"ACK\n"), (5, b"ACK\n")]);
    peer.hold_reply(14);
    let files = inputs(&case, case.bench(peer.port()));
    let store = m::MachineStore::open_writer(case.root.clone()).unwrap();
    let mut client = Client::open(&case.folder);
    let open: c::BenchObservation = client.ok(c::Method::Connect, &files);
    let id = c::BenchConnection {
        session: open.session,
    };
    let armed: c::BenchObservation = client.ok(c::Method::Arm, &approve(&open));
    assert_eq!(armed.state, Known::Known(c::BenchPhase::Armed));
    let response: c::BenchObservation = client.ok(c::Method::CloseBench, &id);
    assert!(!response.closed);
    assert_eq!(
        response.state,
        Known::Known(c::BenchPhase::SafeCommanded),
        "{response:?}"
    );
    assert_eq!(
        response.channels[0].outcome,
        Some(Known::Known(c::ChannelOutcome::Commanded))
    );
    let locks = store.device_locks().unwrap();
    assert_eq!(locks.len(), 1);
    let adapter = locks[0].owner.adapters[0].process;
    assert_eq!(
        hbs_cli::SystemProcesses.observe(adapter),
        m::ProcessLife::Alive
    );
    let journal = case.folder.join("eof-close.bytes");
    let before = fs::read_to_string(&journal).unwrap();
    assert_eq!(before.lines().skip(1).collect::<Vec<_>>(), ["ID?", "STOP"]);
    assert!(store.survivors().unwrap().is_empty());
    client.child.close_input();
    peer.wait_received(14);
    assert_eq!(
        hbs_cli::SystemProcesses.observe(adapter),
        m::ProcessLife::Alive
    );
    assert_eq!(store.device_locks().unwrap(), locks);
    peer.release_reply();
    assert_eq!(client.child.finish().exit_code, Some(0));
    peer.finish();
    assert_eq!(
        fs::read_to_string(journal).unwrap().strip_prefix(&before),
        Some("STOP\n")
    );
    assert_eq!(
        hbs_cli::SystemProcesses.observe(adapter),
        m::ProcessLife::Gone
    );
    assert!(store.device_locks().unwrap().is_empty());
    assert!(store.survivors().unwrap().is_empty());
}
