//! Session control over the real stdio owner and standard driver, with a scratch machine
//! store. The only socket endpoint is the testkit's scripted loopback byte peer.
use super::*;
use hbs_rpc::{Id, Message, MessageKind};
use hbs_testkit::Started;
use hbs_wire::{
    Known, control as c,
    device::{Body, PeerInfo},
};
const ENTRY: &str = "bench_run::interactive::control_owner";
const MARK: &str = "EXAMPLE_INTERACTIVE_OWNER";
#[test]
fn control_owner() {
    if !std::env::args().any(|a| a == MARK) {
        return;
    }
    let folder = std::env::current_dir().unwrap();
    let install = Install::beside(&folder.join("install/hbs.exe"));
    hbs_cli::engine_at(
        &install,
        hbs_cli::engine_stdio().unwrap(),
        "example",
        &mut std::io::stderr(),
        StoreRoot::new(folder.join("machine")).unwrap(),
    )
    .unwrap();
}
struct Client {
    child: Started,
    notices: Vec<c::BenchObservation>,
    finished: Vec<c::Finished>,
    sequence: u32,
}
impl Client {
    fn open(folder: &Path) -> Self {
        let args = ["--exact", ENTRY, "--nocapture", "--quiet", "--skip", MARK]
            .map(std::ffi::OsString::from);
        let mut client = Self {
            child: hbs_testkit::start_bounded(
                &std::env::current_exe().unwrap(),
                &args,
                folder,
                b"",
                support::PROGRAM,
            ),
            notices: Vec::new(),
            finished: Vec::new(),
            sequence: 0,
        };
        let hello: c::Initialized = client.ok(
            c::Method::Initialize,
            &c::Initialize {
                protocol: c::CONTROL_PROTOCOL,
                client: PeerInfo {
                    name: "hbstudio".into(),
                    version: "example".into(),
                },
            },
        );
        assert_eq!(
            hello.targets,
            vec![
                Known::Known(c::Target::Simulated),
                Known::Known(c::Target::Bench)
            ]
        );
        client
    }
    fn read(&mut self) -> Message {
        loop {
            let line = self.child.read_line();
            if !line.starts_with(b"{") {
                continue;
            }
            let message = Message::parse(&line).unwrap();
            if let MessageKind::Notification { method } = &message.kind {
                match c::Method::parse(method).unwrap() {
                    c::Method::BenchChanged => self.notices.push(
                        c::BenchObservation::decode(message.field("params").unwrap())
                            .unwrap()
                            .value,
                    ),
                    c::Method::Finished => self.finished.push(
                        c::Finished::decode(message.field("params").unwrap())
                            .unwrap()
                            .value,
                    ),
                    c::Method::Progress => {
                        assert!(
                            !c::Progress::decode(message.field("params").unwrap())
                                .unwrap()
                                .value
                                .frames
                                .is_empty()
                        );
                    }
                    other => panic!("unexpected notification {other:?}"),
                }
            }
            return message;
        }
    }
    fn call(&mut self, method: c::Method, body: &impl Body) -> Message {
        self.sequence += 1;
        let id = self.sequence;
        let request = include_str!("../../../../fixtures/s4/control/interactive.request")
            .replace("REQUEST_ID", &id.to_string())
            .replace("REQUEST_METHOD", method.as_str())
            .replace("REQUEST_PARAMS", body.encode().unwrap().get());
        self.child.write(request.as_bytes());
        loop {
            let msg = self.read();
            if let MessageKind::Response {
                id: Id::Number(number),
                ..
            } = &msg.kind
            {
                assert_eq!(number, &id.to_string());
                return msg;
            }
        }
    }
    fn ok<T: Body>(&mut self, method: c::Method, body: &impl Body) -> T {
        let msg = self.call(method, body);
        let raw = msg
            .field("result")
            .unwrap_or_else(|| panic!("unexpected rejection for {method:?}: {}", msg.raw()));
        T::decode(raw).unwrap().value
    }
    fn refused(&mut self, method: c::Method, body: &impl Body) -> c::ErrorObject {
        let msg = self.call(method, body);
        c::ErrorObject::decode(
            msg.field("error")
                .unwrap_or_else(|| panic!("expected refusal: {}", msg.raw())),
        )
        .unwrap()
        .value
    }
}
fn pin(path: &Path) -> c::InputFile {
    c::InputFile {
        path: path.to_str().unwrap().into(),
        sha256: hbs_files::digest(&fs::read(path).unwrap()).hex().into(),
    }
}
fn inputs(case: &Case, bench: PathBuf) -> c::BenchFiles {
    c::BenchFiles {
        bench: pin(&bench),
        profile_chain: vec![pin(&case.project.join("duts/rig_a.dut.toml"))],
    }
}
fn approve(opened: &c::BenchObservation) -> c::BenchApproval {
    c::BenchApproval {
        session: opened.session,
        fingerprint: opened.fingerprint.clone().unwrap(),
        unreadable_protection: vec![],
        unverified_safety: vec!["fan".into()],
    }
}
#[test]
fn only_human_approval_issues_a_pinned_permit_and_the_same_open_bench_checks_every_end() {
    if support::supervised(
        "bench_run::interactive::only_human_approval_issues_a_pinned_permit_and_the_same_open_bench_checks_every_end",
    ) {
        return;
    }
    let case = Case::new(&support::case_folder());
    case.driver();
    let peer = case.peer(
        "session.bytes",
        &[(23, b"STOPPED\n"), (12, b"STOPPED\n"), (12, b"STOPPED\n")],
    );
    let req = case.request(
        peer.port(),
        "uses demo.fan cooler\n\ntest Spin\n  repeat $dut.var.count\n    cooler.start\n",
        "runs",
    );
    let files = inputs(&case, req.bench);
    let mut client = Client::open(&case.folder);
    let inspected: c::BenchObservation = client.ok(c::Method::Inspect, &files);
    assert!(inspected.fingerprint.is_none() && inspected.channels.is_empty());
    assert_eq!(inspected.devices[0].unverified_safety, None);
    assert!(
        inspected.devices[0]
            .evidence
            .iter()
            .any(|e| e.label == "열기 효과"
                && e.requested.as_deref() == Some("control_lines")
                && e.observed.is_none())
    );
    for (label, value) in [
        ("벤치", "example"),
        ("DUT 프로필", "rig_a"),
        ("허용한 unguarded 동작", "없음"),
    ] {
        assert!(
            inspected
                .evidence
                .iter()
                .any(|e| e.label == label && e.requested.as_deref() == Some(value))
        );
    }
    assert_eq!(
        inspected.devices[0].state,
        Known::Known(c::DevicePhase::Disconnected)
    );
    let store = m::MachineStore::open_writer(case.root.clone()).unwrap();
    assert!(store.device_locks().unwrap().is_empty());
    let connected: c::BenchObservation = client.ok(c::Method::Connect, &files);
    assert_eq!(connected.state, Known::Known(c::BenchPhase::Disarmed));
    assert_eq!(
        connected.fingerprint.as_deref(),
        Some(hbs_files::digest(FINGERPRINT.as_bytes()).hex())
    );
    assert_eq!(
        connected.devices[0].identity,
        Known::Known(c::DeviceIdentity::Matched)
    );
    assert_eq!(
        (
            connected.devices[0].unreadable_protection,
            connected.devices[0].unverified_safety
        ),
        (Some(false), Some(true))
    );
    assert!(connected.devices[0].evidence.iter().any(|e| {
        e.label == "최악의 안전화 시간"
            && e.observed
                .as_ref()
                .is_some_and(|text| text.ends_with(" ms"))
    }));
    assert!(
        connected
            .evidence
            .iter()
            .any(|e| e.label == "실제 안전 순서" && e.observed.as_deref() == Some("cooler"))
    );
    assert!(
        connected
            .evidence
            .iter()
            .any(|e| e.label == "유휴 한계" && e.observed.as_deref() == Some("300000000000 ns"))
    );
    let id = c::BenchConnection {
        session: connected.session,
    };
    let approval = approve(&connected);
    let mut issue = c::BenchPermitRequest {
        approval: approval.clone(),
        expires_utc: 4_102_444_800,
        without_watchdog: Some(true),
        test_bundle: None,
    };
    assert_eq!(
        client.refused(c::Method::IssuePermit, &issue).data.kind,
        Known::Known(c::ErrorKind::InvalidRequest)
    );
    let mut wrong = approval.clone();
    wrong.fingerprint = "b".repeat(64);
    let denied: c::BenchObservation = client.ok(c::Method::Arm, &wrong);
    assert_eq!(denied.state, Known::Known(c::BenchPhase::Disarmed));
    assert!(denied.detail.unwrap().contains("fingerprint_mismatch"));
    let armed: c::BenchObservation = client.ok(c::Method::Arm, &approval);
    assert_eq!(armed.state, Known::Known(c::BenchPhase::Armed));
    let clock = armed
        .idle_time
        .expect("engine clock of the human-approved idle bench");
    assert!(clock.deadline_ns > clock.observed_ns);
    assert!(clock.deadline_ns - clock.observed_ns <= hbs_engine::IDLE_LIMIT_MS * 1_000_000);
    let kept: c::BenchObservation = client.ok(c::Method::Keep, &id);
    assert!(kept.revision > armed.revision);
    issue.without_watchdog = None;
    assert!(
        client
            .refused(c::Method::IssuePermit, &issue)
            .data
            .detail
            .unwrap()
            .contains("permit_watchdog_missing")
    );
    issue.without_watchdog = Some(true);
    // Non-safety edits do change run input pins. They preserve the live safety binding.
    let dut = &files.profile_chain[0].path;
    let revised = fs::read_to_string(dut).unwrap() + "\n[var]\ncount=1\n";
    fs::write(dut, revised).unwrap();
    let revised = fs::read_to_string(&files.bench.path).unwrap() + "\n# bench comment\n";
    fs::write(&files.bench.path, revised).unwrap();
    let fresh = pin(Path::new(dut));
    assert_ne!(fresh.sha256, files.profile_chain[0].sha256);
    let granted: c::BenchObservation = client.ok(c::Method::IssuePermit, &issue);
    let grant = store
        .read_permit(&name(granted.permit.as_deref().unwrap()))
        .unwrap()
        .unwrap();
    assert_eq!(
        grant.binding.safety_digest,
        hbs_files::digest(FINGERPRINT.as_bytes())
    );
    assert_eq!(
        (grant.binding.bench, grant.binding.profile),
        (name("example"), name("rig_a"))
    );
    assert_eq!(grant.expires_utc, issue.expires_utc);
    assert!(grant.without_watchdog);
    assert_eq!(
        grant.binding.identities[0].reported,
        hbs_bench::ReportedIdentity::Fields(vec![("serial".into(), "EXAMPLE0001".into())])
    );
    let test = pin(&req.run.tests[0].path);
    // Independent input list for this hand project: one test, one leaf, no sim or imports,
    // registry digest taken from the frozen demo run header.
    let digest=hbs_files::digest(format!("test sha256:{}\ndut sha256:{}\nregistry sha256:2d0e15924852a33722af1a1f75c30ccaefa773a3ae776605d3b83b6e4b96d4ca\n",test.sha256,fresh.sha256).as_bytes());
    let start = c::Start {
        bench_session: Some(id.session),
        target: Known::Known(c::Target::Bench),
        tests: vec![test],
        profile_chain: vec![fresh],
        input_sha256: digest.hex().into(),
        selection: c::Selection {
            tests: vec![],
            tags: vec![],
        },
        output_parent: req.run.out.to_str().unwrap().into(),
    };
    let mut stale = start.clone();
    stale.profile_chain = files.profile_chain;
    let c::StartReply::NotStarted(rejection) = client.ok(c::Method::Start, &stale) else {
        panic!("the earlier profile pins must not start a run");
    };
    assert!(rejection.message.contains("DUT 사슬"));
    let c::StartReply::Started(started) = client.ok(c::Method::Start, &start) else {
        panic!("armed session did not start");
    };
    assert_eq!(started.target, Known::Known(c::Target::Bench));
    while client.finished.is_empty() {
        client.read();
    }
    let ended = client.finished.pop().unwrap();
    assert_eq!(ended.run, started.run);
    assert_eq!(ended.exit_code, 0);
    assert!(ended.complete);
    let recorded = hbs_run_store::read_run(Path::new(&ended.directory)).unwrap();
    assert!(recorded.events.iter().any(|e|matches!(&e.body,hbs_record::EventBody::Header(header) if header.bench.as_ref().is_some_and(|b|b.devices[0].state==hbs_record::IdentityLabel::Matched) && header.roles.iter().all(|r|r.source==hbs_schema::Source::Bench && r.driver.as_deref()==Some("demo.fan_ascii")))));
    issue.test_bundle = Some(digest.hex().into());
    let pinned: c::BenchObservation = client.ok(c::Method::IssuePermit, &issue);
    assert_eq!(
        store
            .read_permit(&name(pinned.permit.as_deref().unwrap()))
            .unwrap()
            .unwrap()
            .binding
            .test_bundle,
        Some(digest)
    );
    let safe: c::BenchObservation = client.ok(c::Method::MakeSafe, &id);
    assert!(!safe.closed);
    assert_eq!(safe.state, Known::Known(c::BenchPhase::SafeConfirmed));
    assert_eq!(
        safe.channels[0].outcome,
        Some(Known::Known(c::ChannelOutcome::Confirmed))
    );
    assert_eq!(store.device_locks().unwrap().len(), 1);
    let closed: c::BenchObservation = client.ok(c::Method::CloseBench, &id);
    assert!(
        closed.closed,
        "{closed:#?} · {:?}",
        fs::read_to_string(case.folder.join("session.bytes"))
    );
    assert_eq!(closed.state, Known::Known(c::BenchPhase::SafeConfirmed));
    assert_eq!(
        closed.channels[0].outcome,
        Some(Known::Known(c::ChannelOutcome::Confirmed))
    );
    assert!(store.device_locks().unwrap().is_empty());
    let _: c::ShutdownAccepted = client.ok(c::Method::Shutdown, &c::Shutdown {});
    assert_eq!(client.child.finish().exit_code, Some(0));
    peer.finish();
    let bytes = fs::read_to_string(case.folder.join("session.bytes")).unwrap();
    assert_eq!(
        bytes.lines().skip(1).collect::<Vec<_>>(),
        [
            "ID?", "START", "STOP", "STOP", "STATE?", "STOP", "STATE?", "STOP", "STATE?"
        ]
    );
}

/// When there is no running test the engine still owns this bench. Closing the control
/// pipe or allowing its heartbeat lease to expire must execute the saved plan before
/// releasing the device lock; there is no test record to stand in for the byte journal.
fn idle_loss(case_name: &str, expire: bool) {
    if support::supervised(case_name) {
        return;
    }
    let case = Case::new(&support::case_folder());
    case.driver();
    let peer = case.peer("idle.bytes", &[(12, b"STOPPED\n")]);
    let files = inputs(&case, case.bench(peer.port()));
    let mut client = Client::open(&case.folder);
    let open: c::BenchObservation = client.ok(c::Method::Connect, &files);
    let arm: c::BenchObservation = client.ok(c::Method::Arm, &approve(&open));
    assert_eq!(arm.state, Known::Known(c::BenchPhase::Armed));
    let ended = if expire {
        // Keep control stdin open while waiting for the independent device socket to close.
        // Only the engine's idle heartbeat deadline can initiate this safing round.
        peer.finish();
        client.child.finish()
    } else {
        let ended = client.child.finish();
        peer.finish();
        ended
    };
    assert_eq!(
        ended.exit_code,
        Some(0),
        "{}",
        String::from_utf8_lossy(&ended.stderr)
    );
    let journal = fs::read_to_string(case.folder.join("idle.bytes")).unwrap();
    assert_eq!(
        journal.lines().skip(1).collect::<Vec<_>>(),
        ["ID?", "STOP", "STATE?"]
    );
    let store = m::MachineStore::open_writer(case.root).unwrap();
    assert!(store.device_locks().unwrap().is_empty() && store.survivors().unwrap().is_empty());
}
#[test]
fn idle_control_eof_drives_the_full_saved_plan_before_releasing_the_lock() {
    idle_loss(
        "bench_run::interactive::idle_control_eof_drives_the_full_saved_plan_before_releasing_the_lock",
        false,
    );
}
#[test]
fn idle_heartbeat_loss_drives_the_full_saved_plan_before_releasing_the_lock() {
    idle_loss(
        "bench_run::interactive::idle_heartbeat_loss_drives_the_full_saved_plan_before_releasing_the_lock",
        true,
    );
}
#[test]
fn changed_idle_limit_revokes_the_open_arming_without_issuing_a_grant() {
    if support::supervised(
        "bench_run::interactive::changed_idle_limit_revokes_the_open_arming_without_issuing_a_grant",
    ) {
        return;
    }
    let case = Case::new(&support::case_folder());
    case.driver();
    let peer = case.peer("changed.bytes", &[(12, b"STOPPED\n"), (12, b"STOPPED\n")]);
    let files = inputs(&case, case.bench(peer.port()));
    let mut client = Client::open(&case.folder);
    let open: c::BenchObservation = client.ok(c::Method::Connect, &files);
    let approval = approve(&open);
    let _: c::BenchObservation = client.ok(c::Method::Arm, &approval);
    let bytes = fs::read_to_string(&files.profile_chain[0].path)
        .unwrap()
        .replace("[role.cooler]", "idle_limit = '20 s'\n[role.cooler]");
    fs::write(&files.profile_chain[0].path, bytes).unwrap();
    let refusal = client.refused(
        c::Method::IssuePermit,
        &c::BenchPermitRequest {
            approval,
            expires_utc: 4_102_444_800,
            without_watchdog: Some(true),
            test_bundle: None,
        },
    );
    assert!(
        refusal
            .data
            .detail
            .as_deref()
            .is_some_and(|s| s.contains("안전 지문"))
    );
    while !client
        .notices
        .iter()
        .any(|r| r.state == Known::Known(c::BenchPhase::SafeConfirmed))
    {
        client.read();
    }
    let safe = client
        .notices
        .iter()
        .find(|r| r.state == Known::Known(c::BenchPhase::SafeConfirmed))
        .unwrap();
    assert!(safe.fingerprint.is_none());
    assert!(
        client
            .refused(c::Method::Arm, &approve(&open))
            .data
            .detail
            .as_deref()
            .is_some_and(|s| s.contains("재연결"))
    );
    let store = m::MachineStore::open_writer(case.root.clone()).unwrap();
    assert!(
        !case
            .root
            .as_path()
            .join(hbs_machine_store::format::FileKind::Permits.filename())
            .exists()
    );
    assert_eq!(store.device_locks().unwrap().len(), 1);
    let closed: c::BenchObservation = client.ok(
        c::Method::CloseBench,
        &c::BenchConnection {
            session: open.session,
        },
    );
    assert!(closed.closed);
    let _: c::ShutdownAccepted = client.ok(c::Method::Shutdown, &c::Shutdown {});
    assert_eq!(client.child.finish().exit_code, Some(0));
    peer.finish();
    assert_eq!(
        fs::read_to_string(case.folder.join("changed.bytes"))
            .unwrap()
            .lines()
            .skip(1)
            .collect::<Vec<_>>(),
        ["ID?", "STOP", "STATE?", "STOP", "STATE?"]
    );
}

#[test]
fn inventory_returns_only_supplied_candidates_and_exposes_a_failed_driver_exit() {
    if support::supervised(
        "bench_run::interactive::inventory_returns_only_supplied_candidates_and_exposes_a_failed_driver_exit",
    ) {
        return;
    }
    let case = Case::new(&support::case_folder());
    let exe = case.install.driver_std();
    fs::copy(support::built("hbs-peer.exe"), exe).unwrap();
    let query = c::DiscoveryQuery {
        driver: "demo.fan_ascii".into(),
        transport: "serial".into(),
    };
    let pack = f::trust_demo_v2().entries.remove(0).digest;
    let mut client = Client::open(&case.folder);
    let files = inputs(&case, case.bench(1));
    let _: c::BenchObservation = client.ok(c::Method::Inspect, &files);
    for (list, count, exit) in [
        ("[]", 0, 0),
        (
            include_str!("../../../../fixtures/s4/control/serial.candidates").trim_end(),
            1,
            0,
        ),
        ("[]", 0, 17),
    ] {
        let script = include_str!("../../../../fixtures/s4/control/inventory.peer")
            .replace("HOST_VERSION", env!("CARGO_PKG_VERSION"))
            .replace("PACK_DIGEST", pack.hex())
            .replace("CANDIDATES", list)
            .replace("EXIT_CODE", &exit.to_string());
        fs::write(hbs_testkit::peer::script_path(exe), script).unwrap();
        if exit == 0 {
            let result: c::DiscoveryResult = client.ok(c::Method::Discover, &query);
            assert_eq!(result.candidates.len(), count);
            if count == 1 {
                assert_eq!(result.candidates[0].address, "serial:EXAMPLE-PORT");
                assert_eq!(
                    result.candidates[0].hint.serial.as_deref(),
                    Some("EXAMPLE0001")
                );
                assert!(result.candidates[0].hint.vendor.is_none());
            }
        } else {
            let denied = client.refused(c::Method::Discover, &query);
            assert!(
                denied
                    .data
                    .detail
                    .as_deref()
                    .is_some_and(|s| s.contains("17")),
                "{denied:?}"
            );
        }
        let lines = fs::read_to_string(hbs_testkit::peer::journal_path(exe)).unwrap();
        let methods: Vec<_> = lines
            .lines()
            .filter_map(|line| {
                let msg = Message::parse(line.as_bytes()).ok()?;
                match msg.kind {
                    MessageKind::Request { method, .. } => Some(method),
                    _ => None,
                }
            })
            .collect();
        assert_eq!(methods, ["initialize", "driver.discover"], "{lines}");
        fs::remove_file(hbs_testkit::peer::journal_path(exe)).unwrap();
        let store = m::MachineStore::open_writer(case.root.clone()).unwrap();
        assert!(store.device_locks().unwrap().is_empty());
    }
    let _: c::ShutdownAccepted = client.ok(c::Method::Shutdown, &c::Shutdown {});
    assert_eq!(client.child.finish().exit_code, Some(0));
}
