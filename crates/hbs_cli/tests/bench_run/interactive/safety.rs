use super::*;

/// The registry digest of the case project: the lines `pack demo 0.2.0 sha256:<demo pack>`,
/// `pack std 0.7.1 sha256:<std pack>` and `pin demo.fan 1`, sorted by their bytes. A pack digest
/// is that of its sorted lines `file <path> sha256:<file>` of the files its manifest lists.
pub(super) const REGISTRY: &str =
    "48a34e57f5c18dd25587ab8afc59caca03ca5a55f564094af93eab53a972939e";
/// [`REGISTRY`] with the demo pack of [`Case::patient_driver`], whose `fan.driver.toml` says
/// `reply_timeout = "30 s"` where the fixture says `"200 ms"` (demo pack
/// `9b0d8d478553ec46f6863804864e7f7217756222189dc31bdf0aed6705fd6b53`). Computed by hand with two
/// tools, `sha256sum` and .NET's SHA-256 in PowerShell, which both give [`REGISTRY`] for the
/// fixture as it is (package LOAD).
pub(super) const PATIENT_REGISTRY: &str =
    "b67a7f2f4972493ba73cbd2bfed0f46af5d2ac1ef3e918bf4ebf0c0a2aa2833c";

pub(super) fn run_request(case: &Case, req: &BenchRunRequest, generation: u64) -> c::Start {
    run_request_with(case, req, generation, REGISTRY)
}

/// [`run_request`] for the registry digest `registry` ([`REGISTRY`], [`PATIENT_REGISTRY`]).
pub(super) fn run_request_with(
    case: &Case,
    req: &BenchRunRequest,
    generation: u64,
    registry: &str,
) -> c::Start {
    let test = pin(&req.run.tests[0].path);
    let dut = pin(&case.project.join("duts/rig_a.dut.toml"));
    let bytes = format!(
        "test sha256:{}\ndut sha256:{}\nregistry sha256:{registry}\n",
        test.sha256, dut.sha256
    );
    c::Start {
        bench_session: Some(generation),
        target: Known::Known(c::Target::Bench),
        tests: vec![test],
        profile_chain: vec![dut],
        input_sha256: Some(hbs_files::digest(bytes.as_bytes()).hex().into()),
        test_inputs: vec![],
        selection: c::Selection {
            tests: vec![],
            tags: vec![],
        },
        output_parent: req.run.out.to_str().unwrap().into(),
        monitor: None,
        images: vec![],
        real_time: None,
        requested_by: None,
        suite: None,
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Position {
    Idle,
    Running,
    EndReadback,
}

/// The explicit safety request at `position` is answered once, confirmed by the peer's STOPPED.
///
/// The driver is the patient one ([`Case::patient_driver`], package LOAD-2): with the demo pack's
/// 200 ms a loaded machine ended the confirmation STATE? before its answer was read (for the end
/// readback the peer holds that answer while the case's request and refusal go round), and the
/// safety ended `SafeUnconfirmed`. Now the call deadline (5 s, the product's) bounds those
/// exchanges.
fn explicit_safety(position: Position) {
    let case = Case::new(&support::case_folder());
    case.patient_driver();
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
    let start = run_request_with(&case, &req, armed.session, PATIENT_REGISTRY);
    let running = if position == Position::Idle {
        None
    } else {
        let c::StartReply::Started(r) = client.ok(c::Method::Start, &start) else {
            panic!("expected a running selection")
        };
        Some(r.run)
    };
    // ID?, START, release STOP, device.safe STOP, confirmation STATE?
    let peer = if end { client.received(peer, 27) } else { peer };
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
        expires_utc: permit_expiry(),
        without_watchdog: Some(true),
        test_bundle: None,
    };
    assert!(
        client.refused(c::Method::IssuePermit, &permit).data.kind
            == Known::Known(c::ErrorKind::ArmAuthorityMissing)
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

/// FR-FNB-2 (judgment D-10): an acknowledged STOP whose confirmation reading belongs to a
/// group the driver does not offer is commanded and cannot be confirmed, the best its
/// channel can reach. [Close connection] ends there: the answer is closed, its state stays
/// `SafeCommanded` and the channel `Commanded`; the adapter ran its saved plan on EOF (the
/// second STOP) and ended before the answer, and the lock is free. Before the fix the answer
/// stayed open (`closed` false) and the lock and the adapter stayed until the control EOF.
#[test]
fn an_unconfirmable_close_ends_at_commanded_after_the_adapter_eof_plan() {
    if support::supervised(
        "bench_run::interactive::safety::an_unconfirmable_close_ends_at_commanded_after_the_adapter_eof_plan",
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
    // The peer answers the identity read and both STOPs in full: the call deadline (5 s, the
    // product's) bounds them, and the adapter's own exchange on EOF the 30 s, not a real-time
    // bound of its own (it was 2 s; package LOAD-6).
    let text = patient(&fs::read_to_string(&desc).unwrap()).replace(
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
    let files = inputs(&case, case.bench(peer.port()));
    let store = m::MachineStore::open_writer(case.root.clone()).unwrap();
    let mut client = Client::open(&case.folder);
    let open: c::BenchObservation = client.ok(c::Method::Connect, &files);
    let id = c::BenchConnection {
        session: open.session,
    };
    let armed: c::BenchObservation = client.ok(c::Method::Arm, &approve(&open));
    assert_eq!(armed.state, Known::Known(c::BenchPhase::Armed));
    let adapter = store.device_locks().unwrap()[0].owner.adapters[0].process;
    let response: c::BenchObservation = client.ok(c::Method::CloseBench, &id);
    assert!(response.closed, "{response:?}");
    assert_eq!(
        response.state,
        Known::Known(c::BenchPhase::SafeCommanded),
        "{response:?}"
    );
    assert_eq!(
        response.channels[0].outcome,
        Some(Known::Known(c::ChannelOutcome::Commanded))
    );
    let journal = case.folder.join("eof-close.bytes");
    assert_eq!(
        fs::read_to_string(&journal)
            .unwrap()
            .lines()
            .skip(1)
            .collect::<Vec<_>>(),
        ["ID?", "STOP", "STOP"]
    );
    assert_eq!(
        hbs_cli::SystemProcesses.observe(adapter),
        m::ProcessLife::Gone
    );
    assert!(store.device_locks().unwrap().is_empty());
    assert!(store.survivors().unwrap().is_empty());
    client.child.close_input();
    let finished = client.child.finish();
    assert_eq!(finished.exit_code, Some(0));
    assert!(
        !String::from_utf8_lossy(&finished.stderr).contains("idle_control_loss="),
        "the bench was closed before the control EOF"
    );
    peer.finish();
}

#[test]
fn an_unwritable_live_record_drives_safety_without_a_tail_or_another_run() {
    if support::supervised(
        "bench_run::interactive::safety::an_unwritable_live_record_drives_safety_without_a_tail_or_another_run",
    ) {
        return;
    }
    let case = Case::new(&support::case_folder());
    // The peer answers every request in full: the call deadline (5 s, the product's) bounds each
    // exchange, not the demo pack's 200 ms (package LOAD-6).
    case.patient_driver();
    let peer = case.peer("store-failure.bytes", &[(18, b"STOPPED\n")]);
    let req = case.request(
        peer.port(),
        "uses demo.fan cooler\n\ntest Interrupted\n  cooler.start\n  wait 60 s\n",
        "runs",
    );
    let files = inputs(&case, req.bench.clone());
    let mut client = Client::open(&case.folder);
    let open: c::BenchObservation = client.ok(c::Method::Connect, &files);
    let arm: c::BenchObservation = client.ok(c::Method::Arm, &approve(&open));
    let id = c::BenchConnection {
        session: arm.session,
    };
    let store = m::MachineStore::open_writer(case.root.clone()).unwrap();
    let start = run_request_with(&case, &req, id.session, PATIENT_REGISTRY);
    let c::StartReply::Started(started) = client.ok(c::Method::Start, &start) else {
        panic!("did not accept selection")
    };
    let peer = client.received(peer, 10);
    assert_eq!(store.survivors().unwrap().len(), 1);
    assert_eq!(store.device_locks().unwrap().len(), 1);
    let directory = Path::new(&started.directory);
    let file = fs::File::options()
        .read(true)
        .write(true)
        .open(directory.join("run.jsonl"))
        .unwrap();
    file.try_lock().unwrap(); // A Windows byte-range lock makes the host's next actual write fail.
    let result: c::BenchObservation = client.ok(c::Method::MakeSafe, &id);
    while client.finished.is_empty() {
        client.read();
    }
    let ended = client.finished.pop().unwrap();
    assert_eq!(ended.run, started.run);
    assert!(!ended.complete);
    assert!(result.closed);
    assert_eq!(
        result.state,
        Known::Known(c::BenchPhase::SafeUnconfirmed),
        "{result:?}"
    );
    assert!(
        result
            .detail
            .as_deref()
            .is_some_and(|s| s == "record_failed" || s == "io"),
        "{result:?}"
    );
    drop(file);
    let saved = hbs_run_store::read_run(directory).unwrap();
    assert!(
        !saved
            .events
            .iter()
            .any(|e| matches!(e.body, hbs_record::EventBody::Tail))
    );
    assert_eq!(
        client
            .refused(c::Method::Start, &start)
            .data
            .detail
            .as_deref(),
        Some("no_open_bench")
    );
    assert!(client.notices.iter().any(|r| r.session == id.session
        && r.closed
        && r.state == Known::Known(c::BenchPhase::SafeUnconfirmed)
        && r.detail.is_some()));
    let _: c::ShutdownAccepted = client.ok(c::Method::Shutdown, &c::Shutdown {});
    assert_eq!(client.child.finish().exit_code, Some(0));
    peer.finish();
    assert!(store.device_locks().unwrap().is_empty());
    let bytes = fs::read_to_string(case.folder.join("store-failure.bytes")).unwrap();
    assert_eq!(
        bytes.lines().skip(1).collect::<Vec<_>>(),
        ["ID?", "START", "STOP", "STATE?", "STOP"]
    );
}

#[test]
fn heartbeat_loss_after_an_unconfirmed_energized_run_preserves_the_surviving_channel() {
    if support::supervised(
        "bench_run::interactive::safety::heartbeat_loss_after_an_unconfirmed_energized_run_preserves_the_surviving_channel",
    ) {
        return;
    }
    let case = Case::new(&support::case_folder());
    // The confirmation reads RUNNING within the call deadline, not the demo pack's 200 ms
    // (package LOAD-2).
    case.patient_driver();
    let peer = case.peer("surviving.bytes", &[(23, b"RUNNING\n")]);
    // Counts a reconnect, which this case must not see: the restart fails before it.
    peer.close_later_connections();
    let req = case.request(peer.port(), START, "runs");
    let files = inputs(&case, req.bench.clone());
    let store = m::MachineStore::open_writer(case.root.clone()).unwrap();
    let mut client = Client::open(&case.folder);
    let open: c::BenchObservation = client.ok(c::Method::Connect, &files);
    let armed: c::BenchObservation = client.ok(c::Method::Arm, &approve(&open));
    // The ladder's safe-only restart cannot launch the driver: its program is moved aside
    // (Windows lets a running program be renamed; the connected driver keeps running and the run
    // goes through it). The restart then fails at its launch, an event, well within the engine's
    // 5 s for it, however slowly a loaded machine starts processes. First the peer refused the
    // restart's connection (about 2 s of SYN retries on Windows): the lane outlived the 5 s and
    // the late result ended the bench session as an internal error (package LOAD-2). Then the
    // peer ended the reconnect at once, but the restarted driver's own start still had to fit
    // in the 5 s (packages LOAD-5, LOAD-6).
    fs::rename(
        case.install.driver_std(),
        case.folder.join("moved-driver.exe"),
    )
    .unwrap();
    let select = run_request_with(&case, &req, armed.session, PATIENT_REGISTRY);
    let c::StartReply::Started(started) = client.ok(c::Method::Start, &select) else {
        panic!("selection refused")
    };
    while client.finished.is_empty()
        || !client
            .notices
            .iter()
            .any(|r| r.state == Known::Known(c::BenchPhase::SafeUnconfirmed))
    {
        client.read();
    }
    let previous = client
        .notices
        .iter()
        .rev()
        .find(|r| r.state == Known::Known(c::BenchPhase::SafeUnconfirmed))
        .unwrap();
    assert!(!previous.closed);
    assert_eq!(
        previous.channels[0].outcome,
        Some(Known::Known(c::ChannelOutcome::Unknown))
    );
    // The lane ended on the restart's failure at its launch, not on its deadline, and nothing
    // reconnected.
    assert!(
        previous.channels[0]
            .detail
            .as_deref()
            .is_some_and(|d| d.contains("restart_failed")),
        "{previous:?}"
    );
    assert_eq!(peer.later_connections(), 0);
    assert_eq!(client.finished[0].run, started.run);
    let before = store.survivors().unwrap();
    assert_eq!(before.len(), 1);
    assert_eq!(before[0].channel.role.as_str(), "cooler");
    assert_eq!(store.device_locks().unwrap().len(), 1);
    // Leave stdin open and stop sending heartbeats. Wait for the supervised process exit.
    // The run ended before the heartbeat expired, so its unconfirmed end is the run's own (its
    // `run.finished`); the expired heartbeat of the open bench is the engine's 2 (J73).
    let ended = client.child.finish_with_input_open();
    assert_eq!(ended.exit_code, LOST_WHILE_HELD);
    assert_eq!(
        std::str::from_utf8(&ended.stderr)
            .unwrap()
            .lines()
            .filter(|s| s.starts_with("idle_control_loss="))
            .collect::<Vec<_>>(),
        ["idle_control_loss=heartbeat_expired"]
    );
    assert!(store.device_locks().unwrap().is_empty());
    assert_eq!(store.survivors().unwrap(), before);
    peer.finish();
    assert_eq!(
        fs::read_to_string(case.folder.join("surviving.bytes"))
            .unwrap()
            .lines()
            .skip(1)
            .collect::<Vec<_>>(),
        ["ID?", "START", "STOP", "STOP", "STATE?"]
    );
}

/// ENG-LATE (judgment J128): the ladder's safe-only restart answers after the ladder gave up.
/// The peer holds the reconnect open and unanswered (`hold_later_connections`), so the restarted
/// driver's own open deadline ends the restart: that deadline (the call deadline, 5 s) starts
/// at the driver's open, which comes after the ladder asked for the restart, whose deadline is
/// the same 5 s. The failure is therefore late on the engine clock, whichever of it and the
/// ladder's wake the host passes first; no sleep and no release decide it. Before, the late
/// result was refused as an internal error (`no safe-only restart is pending`) that closed the
/// bench session (`closed`, `invalid_request`). Now the run waits for it and ends with it: the
/// record holds `restart_failed_late` with the driver's cause after the channel's unknown end,
/// the device row shows it (state unknown, the record as the source of its connection fact,
/// the bench reason `restart_failed_late`), and the bench stays open until its control ends.
/// Fix round 1 follows the next run: arming is refused before any call and "make safe" closes
/// the channel unknown (`adapter_ended`) with nothing sent and no reconnect. The slips: a late
/// result that ends the session, one the record or the screen does not show, one taken as the
/// ladder's own `restart_failed`, and a next run that sends to the ended adapter (it waited for a
/// loss that never came, then ended on a link error).
#[test]
fn a_late_restart_failure_is_recorded_shown_and_the_bench_stays_open() {
    if support::supervised(
        "bench_run::interactive::safety::a_late_restart_failure_is_recorded_shown_and_the_bench_stays_open",
    ) {
        return;
    }
    let case = Case::new(&support::case_folder());
    // RUNNING is read within the call deadline, not the demo pack's 200 ms, and the restarted
    // driver's identity query waits for the call deadline too (package LOAD-2).
    case.patient_driver();
    let peer = case.peer("late.bytes", &[(23, b"RUNNING\n")]);
    peer.hold_later_connections();
    let req = case.request(peer.port(), START, "runs");
    let files = inputs(&case, req.bench.clone());
    let store = m::MachineStore::open_writer(case.root.clone()).unwrap();
    let mut client = Client::open(&case.folder);
    let open: c::BenchObservation = client.ok(c::Method::Connect, &files);
    let armed: c::BenchObservation = client.ok(c::Method::Arm, &approve(&open));
    let select = run_request_with(&case, &req, armed.session, PATIENT_REGISTRY);
    let c::StartReply::Started(started) = client.ok(c::Method::Start, &select) else {
        panic!("selection refused")
    };
    while client.finished.is_empty()
        || !client
            .notices
            .iter()
            .any(|r| r.state == Known::Known(c::BenchPhase::SafeUnconfirmed))
    {
        client.read();
    }
    assert!(
        !client.notices.iter().any(|n| n.closed),
        "{:?}",
        client.notices.last()
    );
    assert_eq!(client.finished[0].run, started.run);
    assert_eq!(peer.later_connections(), 1);
    assert!(
        client
            .notices
            .iter()
            .any(|n| n.detail.as_deref() == Some("restart_failed_late")),
        "{:?}",
        client.notices.last()
    );
    let after = client
        .notices
        .iter()
        .rev()
        .find(|r| r.state == Known::Known(c::BenchPhase::SafeUnconfirmed))
        .unwrap();
    assert_eq!(
        after.channels[0].outcome,
        Some(Known::Known(c::ChannelOutcome::Unknown))
    );
    assert_eq!(
        after.devices[0].state,
        Known::Known(c::DevicePhase::Unknown)
    );
    assert!(
        after.devices[0].evidence.iter().any(|e| e.kind
            == Known::Known(c::EvidenceKind::ConnectionFact)
            && e.source == Known::Known(c::EvidenceSource::HostRecord)
            && e.observed == Some(c::EvidenceValue::List(vec!["restart_failed_late".into()]))
            && e.detail
                .as_deref()
                .is_some_and(|d| d.starts_with("restart_failed"))),
        "{:?}",
        after.devices[0].evidence
    );
    let record = hbs_run_store::read_run(Path::new(&started.directory)).unwrap();
    let position = |found: &dyn Fn(&hbs_record::EventBody) -> bool| {
        record.events.iter().position(|e| found(&e.body))
    };
    let unknown = position(&|b| {
        matches!(b, hbs_record::EventBody::EndState(end) if end.state == hbs_record::EndState::Unknown)
    })
    .expect("the channel's unknown end");
    let late = position(&|b| {
        matches!(b, hbs_record::EventBody::Connection(line)
            if line.action == hbs_record::ConnectionAction::RestartFailedLate
                && line.detail.as_ref().is_some_and(|d| d.kind == "restart_failed"))
    })
    .expect("the late restart failure");
    assert!(unknown < late);
    assert!(!record.events.iter().any(|e| matches!(&e.body,
        hbs_record::EventBody::Connection(line)
            if line.action == hbs_record::ConnectionAction::RestartFailed)));
    assert!(matches!(
        record.events.last().map(|e| &e.body),
        Some(hbs_record::EventBody::Tail)
    ));
    // Fix round 1: the next run. The ended connection gets nothing more: arming is refused
    // before any call, and "make safe" closes the channel unknown at once, the bench open.
    let rearmed: c::BenchObservation = client.ok(c::Method::Arm, &approve(&open));
    assert_eq!(rearmed.state, Known::Known(c::BenchPhase::Disarmed));
    assert_eq!(rearmed.detail.as_deref(), Some("safe_plan_unstored"));
    let safed: c::BenchObservation = client.ok(
        c::Method::MakeSafe,
        &c::BenchConnection {
            session: armed.session,
        },
    );
    assert!(!safed.closed, "{safed:?}");
    assert_eq!(safed.state, Known::Known(c::BenchPhase::SafeUnconfirmed));
    assert_eq!(
        safed.channels[0].outcome,
        Some(Known::Known(c::ChannelOutcome::Unknown))
    );
    assert_eq!(safed.channels[0].detail.as_deref(), Some("adapter_ended"));
    assert_eq!(peer.later_connections(), 1);
    // The bench is open: its control's end, not an internal error, ends the session.
    let ended = client.child.finish();
    assert_eq!(ended.exit_code, LOST_WHILE_HELD);
    let stderr = String::from_utf8_lossy(&ended.stderr);
    assert!(!stderr.contains("internal error"), "{stderr}");
    assert!(store.device_locks().unwrap().is_empty());
    peer.finish();
    assert_eq!(
        fs::read_to_string(case.folder.join("late.bytes"))
            .unwrap()
            .lines()
            .skip(1)
            .collect::<Vec<_>>(),
        ["ID?", "START", "STOP", "STOP", "STATE?"]
    );
}
