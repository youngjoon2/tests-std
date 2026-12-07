//! Session control over the real stdio owner and standard driver, with a scratch machine
//! store. The only socket endpoint is the testkit's scripted loopback byte peer.
use super::*;
mod bench_layers;
mod callback_faults;
mod conformance;
mod debug_faults;
mod declared_groups;
mod dll_fault;
mod exchange_faults;
mod fx_bench;
mod live;
mod manual;
mod opening;
mod packs;
mod permits;
mod person;
mod protection;
mod protection_faults;
mod recovery;
mod safety;
mod streams;
mod transcript;
use hbs_rpc::{Id, Message, MessageKind};
use hbs_testkit::Started;
use hbs_wire::{
    Known, control as c,
    device::{Body, PeerInfo},
};
const ENTRY: &str = "bench_run::interactive::control_owner";
const MARK: &str = "EXAMPLE_INTERACTIVE_OWNER";
/// The owner's code when its control ends (the end of the input, an expired heartbeat) while
/// the engine still holds an open bench connection, its opening or a run (the lead's judgment
/// J73 and its open-bench boundary, `hbs_cli.md` 22.5): the loss ended the session, not the
/// control side. A session a case ends with `bench.close` and `engine.shutdown`, or by the end
/// of its input after the bench closed, is 0.
const LOST_WHILE_HELD: Option<i64> = Some(2);
/// How long [`Client::journal_line`] waits for its line: the bound of the owner process it
/// talks to (`support::PROGRAM`), half the case's supervision (`support::LIMITS`), so that a
/// line that never comes is named before the supervisor ends the case. A test constant: it only
/// bounds a broken case (TS-14).
const JOURNAL_WAIT: Duration = support::PROGRAM.case;
#[test]
fn control_owner() {
    if !std::env::args().any(|a| a == MARK) {
        return;
    }
    let folder = std::env::current_dir().unwrap();
    let install = Install::beside(&folder.join("install/hbs.exe"));
    let code = hbs_cli::engine_at(
        &install,
        hbs_cli::engine_stdio().unwrap(),
        "example",
        &mut std::io::stderr(),
        StoreRoot::new(folder.join("machine")).unwrap(),
    )
    .unwrap();
    // The owner's exit code is the engine mode's, as `hbs.exe engine` gives it (J73), so that
    // each case says how its session ended.
    std::process::exit(i32::from(code as u8));
}
struct Client {
    child: Started,
    notices: Vec<c::BenchObservation>,
    monitor: Vec<c::MonitorUpdate>,
    finished: Vec<c::Finished>,
    debug: Vec<c::DebugChanged>,
    /// A halt's inspection again at its token (`run.debug_inspection`, FX-LIVE fix round 1).
    inspections: Vec<c::DebugInspection>,
    /// The person lines the engine asked and the ends of the askings (FX-ASK2).
    persons: Vec<c::PersonAsked>,
    person_ends: Vec<c::PersonEnded>,
    sequence: u32,
    next_heartbeat: std::time::Instant,
    credit_monitor: bool,
}
impl Client {
    fn start(folder: &Path) -> Self {
        let args = ["--exact", ENTRY, "--nocapture", "--quiet", "--skip", MARK]
            .map(std::ffi::OsString::from);
        Self {
            child: hbs_testkit::start_bounded(
                &std::env::current_exe().unwrap(),
                &args,
                folder,
                b"",
                support::PROGRAM,
            ),
            notices: Vec::new(),
            monitor: Vec::new(),
            credit_monitor: true,
            finished: Vec::new(),
            debug: Vec::new(),
            inspections: Vec::new(),
            persons: Vec::new(),
            person_ends: Vec::new(),
            sequence: 0,
            next_heartbeat: std::time::Instant::now() + Duration::from_millis(500),
        }
    }
    fn open(folder: &Path) -> Self {
        Self::open_beside(folder, &mut [])
    }
    /// [`Client::open`] while the sessions of `others` keep their leases ([`Client::read_beside`]).
    fn open_beside(folder: &Path, others: &mut [&mut Client]) -> Self {
        let mut client = Self::start(folder);
        let hello: c::Initialized = client.ok_beside(
            c::Method::Initialize,
            &c::Initialize {
                protocol: c::CONTROL_PROTOCOL,
                bench_control: Some(true),
                client: PeerInfo {
                    name: "hbstudio".into(),
                    version: "example".into(),
                },
            },
            others,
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
    /// Sends the heartbeat when it is due at `now`; when the next one is due.
    fn keep(&mut self, now: std::time::Instant) -> std::time::Instant {
        if now >= self.next_heartbeat {
            self.child.write(include_bytes!(
                "../../../../fixtures/s4/control/heartbeat.notification"
            ));
            self.next_heartbeat = now + Duration::from_millis(500);
        }
        self.next_heartbeat
    }
    fn read(&mut self) -> Message {
        self.read_beside(&mut [])
    }
    /// [`Client::read`] while the sessions of `others` keep their leases: each gets its heartbeat
    /// when it is due, as the app sends one to each engine it holds. A case that talks to a second
    /// engine while the first holds an open bench needs it: the first's lease (3 s, the product's)
    /// does not wait for the second's start and answers (package LOAD). Only this client's
    /// output is read; the output of the others waits until they read again.
    fn read_beside(&mut self, others: &mut [&mut Client]) -> Message {
        loop {
            let now = std::time::Instant::now();
            let mut until = self.keep(now);
            for other in others.iter_mut() {
                until = until.min(other.keep(now));
            }
            let Some(line) = self.child.read_line_before(until) else {
                continue;
            };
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
                    c::Method::MonitorChanged => {
                        let update = c::MonitorUpdate::decode(message.field("params").unwrap())
                            .unwrap()
                            .value;
                        if self.credit_monitor
                            && let c::MonitorSession::Bench(session) = update.session
                        {
                            self.monitor_credit(session, update.sequence);
                        }
                        self.monitor.push(update);
                    }
                    c::Method::DebugChanged => self.debug.push(
                        c::DebugChanged::decode(message.field("params").unwrap())
                            .unwrap()
                            .value,
                    ),
                    c::Method::DebugInspection => self.inspections.push(
                        c::DebugInspection::decode(message.field("params").unwrap())
                            .unwrap()
                            .value,
                    ),
                    c::Method::PersonAsked => self.persons.push(
                        c::PersonAsked::decode(message.field("params").unwrap())
                            .unwrap()
                            .value,
                    ),
                    c::Method::PersonEnded => self.person_ends.push(
                        c::PersonEnded::decode(message.field("params").unwrap())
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
    /// Waits for the journal line `matches` (`awaited` names it) at `path` while the control
    /// stays alive: a heartbeat each half second, as `read` and the app send them (FU3-ENG E2).
    /// The line is the event the case waits for; without the heartbeats a start slowed down by
    /// load ran out the engine's 3 s lease first and the case took another path. A line that
    /// never comes fails the case within [`JOURNAL_WAIT`], naming the journal and the line, before
    /// the supervisor's case limit ends it unnamed (review C-F8).
    fn journal_line(&mut self, path: &Path, awaited: &str, matches: impl Fn(&str) -> bool) {
        let until = std::time::Instant::now() + JOURNAL_WAIT;
        loop {
            match hbs_testkit::wait_for_journal_line(path, Duration::from_millis(500), &matches) {
                Ok(()) => return,
                Err(error) if error.kind() == std::io::ErrorKind::TimedOut => {
                    assert!(
                        std::time::Instant::now() < until,
                        "{}: no journal line {awaited} within {JOURNAL_WAIT:?}: {error}",
                        path.display()
                    );
                    self.child.write(include_bytes!(
                        "../../../../fixtures/s4/control/heartbeat.notification"
                    ));
                    self.next_heartbeat = std::time::Instant::now() + Duration::from_millis(500);
                }
                Err(error) => panic!(
                    "{}: waiting for the line {awaited}: {error}",
                    path.display()
                ),
            }
        }
    }
    /// Waits until `peer` received `count` bytes while the control stays alive (FU3-ENG F3): the
    /// wait goes on its own thread, whose end closes a channel, and a heartbeat goes each half
    /// second meanwhile, as `read` sends them. Before, the wait sent none: a bench or a run held
    /// by an engine slowed past 3 s lost its control first. The peer comes back, its wait done.
    fn received(
        &mut self,
        peer: hbs_testkit::LoopbackPeer,
        count: usize,
    ) -> hbs_testkit::LoopbackPeer {
        let (done, ended) = std::sync::mpsc::channel::<()>();
        let waiting = std::thread::spawn(move || {
            let _done = done;
            peer.wait_received(count);
            peer
        });
        loop {
            let now = std::time::Instant::now();
            let due = self.keep(now);
            match ended.recv_timeout(due.saturating_duration_since(now)) {
                Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {}
                Ok(()) | Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => break,
            }
        }
        waiting
            .join()
            .unwrap_or_else(|panic| std::panic::resume_unwind(panic))
    }
    /// Reads until the engine says the bench session ended itself (an observation that it
    /// closed): from then on it holds no open bench (J73).
    fn until_closed(&mut self) {
        while !self.notices.iter().any(|notice| notice.closed) {
            self.read();
        }
    }
    fn monitor_credit(&mut self, session: u64, sequence: u64) {
        let hand = include_str!("../../../../fixtures/s5/control/monitor-credit.notification")
            .replace("SESSION", &session.to_string())
            .replace("SEQUENCE", &sequence.to_string());
        self.child.write(hand.as_bytes());
    }
    fn send(&mut self, method: c::Method, body: &impl Body) -> u32 {
        self.send_raw(method, body.encode().unwrap().get())
    }
    /// [`Client::send`] of hand-written params: a body this program's codec does not write.
    fn send_raw(&mut self, method: c::Method, params: &str) -> u32 {
        self.sequence += 1;
        let id = self.sequence;
        let request = include_str!("../../../../fixtures/s4/control/interactive.request")
            .replace("REQUEST_ID", &id.to_string())
            .replace("REQUEST_METHOD", method.as_str())
            .replace("REQUEST_PARAMS", params);
        self.child.write(request.as_bytes());
        id
    }
    fn call(&mut self, method: c::Method, body: &impl Body) -> Message {
        self.call_beside(method, body, &mut [])
    }
    /// [`Client::call`] while the sessions of `others` keep their leases ([`Client::read_beside`]).
    fn call_beside(
        &mut self,
        method: c::Method,
        body: &impl Body,
        others: &mut [&mut Client],
    ) -> Message {
        let id = self.send(method, body);
        self.response_beside(id, others)
    }
    fn response(&mut self, id: u32) -> Message {
        self.response_beside(id, &mut [])
    }
    fn response_beside(&mut self, id: u32, others: &mut [&mut Client]) -> Message {
        loop {
            let msg = self.read_beside(others);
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
        self.ok_beside(method, body, &mut [])
    }
    /// [`Client::ok`] while the sessions of `others` keep their leases ([`Client::read_beside`]).
    fn ok_beside<T: Body>(
        &mut self,
        method: c::Method,
        body: &impl Body,
        others: &mut [&mut Client],
    ) -> T {
        let msg = self.call_beside(method, body, others);
        let raw = msg
            .field("result")
            .unwrap_or_else(|| panic!("unexpected rejection for {method:?}: {}", msg.raw()));
        T::decode(raw).unwrap().value
    }
    fn refused(&mut self, method: c::Method, body: &impl Body) -> c::ErrorObject {
        self.refused_beside(method, body, &mut [])
    }
    /// [`Client::refused`] while the sessions of `others` keep their leases
    /// ([`Client::read_beside`]).
    fn refused_beside(
        &mut self,
        method: c::Method,
        body: &impl Body,
        others: &mut [&mut Client],
    ) -> c::ErrorObject {
        let msg = self.call_beside(method, body, others);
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
        manual: None,
        bench: pin(&bench),
        bench_local: None,
        profile_chain: vec![pin(&case.project.join("duts/rig_a.dut.toml"))],
    }
}
fn permit_expiry() -> i64 {
    i64::try_from(
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs(),
    )
    .unwrap()
        + 3600
}
fn approve(opened: &c::BenchObservation) -> c::BenchApproval {
    c::BenchApproval {
        session: opened.session,
        fingerprint: opened.fingerprint.clone().unwrap(),
        unreadable_protection: vec![],
        unverified_safety: opened
            .devices
            .iter()
            .filter(|d| d.unverified_safety == Some(true))
            .map(|d| d.device.clone())
            .collect(),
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
    // The peer answers every request in full: the call deadline (5 s, the product's) bounds each
    // exchange, not the demo pack's 200 ms (package LOAD-6).
    case.patient_driver();
    case.verify_safety();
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
    use c::{EvidenceKind as K, EvidenceSource as S, EvidenceValue as V};
    let has = |rows: &[c::BenchEvidence],
               kind: K,
               source: S,
               requested: Option<V>,
               observed: Option<V>| {
        assert!(
            rows.iter().any(|row| row.kind == Known::Known(kind)
                && row.source == Known::Known(source)
                && row.requested == requested
                && row.observed == observed),
            "{kind:?} {source:?} {requested:?} {observed:?}: {rows:?}"
        );
    };
    has(
        &inspected.devices[0].evidence,
        K::OpenEffects,
        S::DriverDeclaration,
        Some(V::List(vec!["control_lines".into()])),
        None,
    );
    has(
        &inspected.evidence,
        K::BenchName,
        S::BenchFile,
        Some(V::Text("example".into())),
        None,
    );
    has(
        &inspected.evidence,
        K::ProfileName,
        S::Profile,
        Some(V::Text("rig_a".into())),
        None,
    );
    has(
        &inspected.evidence,
        K::Unguarded,
        S::Profile,
        Some(V::List(vec![])),
        None,
    );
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
        (Some(false), Some(false))
    );
    let rows = &connected.devices[0].evidence;
    assert!(rows.iter().any(|e| e.kind == Known::Known(K::WorstSafeMs)
        && matches!(e.observed, Some(V::Integer(n)) if n>0)));
    for kind in [K::InJob, K::Breakaway, K::KillOnClose] {
        assert!(rows.iter().any(|e| e.kind == Known::Known(kind)
            && (matches!(e.observed, Some(V::Bool(_))) || e.detail.is_some())));
    }
    has(
        &connected.evidence,
        K::EffectiveOrder,
        S::Engine,
        None,
        Some(V::List(vec!["cooler".into()])),
    );
    has(
        &connected.evidence,
        K::IdleNs,
        S::Engine,
        None,
        Some(V::Integer(300000000000)),
    );
    let id = c::BenchConnection {
        session: connected.session,
    };
    let approval = approve(&connected);
    let mut issue = c::BenchPermitRequest {
        approval: approval.clone(),
        expires_utc: permit_expiry(),
        without_watchdog: Some(true),
        test_bundle: None,
    };
    assert_eq!(
        client.refused(c::Method::IssuePermit, &issue).data.kind,
        Known::Known(c::ErrorKind::ArmAuthorityMissing)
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
    let denied = client.refused(c::Method::IssuePermit, &issue);
    assert_eq!(
        denied.data.kind,
        Known::Known(c::ErrorKind::PermitWatchdogMissing)
    );
    assert_eq!(denied.data.detail, None);
    let mut too_long = issue.clone();
    too_long.expires_utc = i64::MAX;
    let denied = client.refused(c::Method::IssuePermit, &too_long);
    assert_eq!(
        (
            denied.code,
            denied.message.as_str(),
            denied.data.kind,
            denied.data.detail
        ),
        (
            111,
            "permit_lifetime_exceeded",
            Known::Known(c::ErrorKind::PermitLifetimeExceeded),
            None
        )
    );
    issue.without_watchdog = Some(true);
    // Non-safety edits do change run input pins. They preserve the live safety binding.
    let dut = &files.profile_chain[0].path;
    let revised = fs::read_to_string(dut).unwrap() + "\n[var]\ncount=1\n";
    fs::write(dut, revised).unwrap();
    let connected_bench = fs::read_to_string(&files.bench.path).unwrap();
    let revised = connected_bench.clone() + "\n# bench comment\n";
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
    // Package UXR-W3I (ACC-7.43): the permit listed and revoked on this connection while its
    // bench is armed; the bench stays armed and the store no longer holds the permit (a permit is
    // checked when a run starts, `hbs_wire.md` "UXR-C4").
    let granted_id = granted.permit.clone().unwrap();
    let listed: c::PermitReport = client.ok(
        c::Method::PermitManage,
        &c::PermitAction {
            operation: Known::Known(c::PermitOperation::List),
            permit: None,
        },
    );
    assert!(
        listed
            .permits
            .iter()
            .any(|p| p.permit == granted_id && p.expired == Some(false)),
        "{listed:?}"
    );
    let revoked: c::PermitReport = client.ok(
        c::Method::PermitManage,
        &c::PermitAction {
            operation: Known::Known(c::PermitOperation::Revoke),
            permit: Some(granted_id.clone()),
        },
    );
    assert_eq!(revoked.revoked.as_deref(), Some(granted_id.as_str()));
    assert!(revoked.permits.iter().all(|p| p.permit != granted_id));
    assert_eq!(store.read_permit(&name(&granted_id)).unwrap(), None);
    let still: c::BenchObservation = client.ok(c::Method::Keep, &id);
    assert_eq!(still.state, Known::Known(c::BenchPhase::Armed));
    let test = pin(&req.run.tests[0].path);
    // Independent input list for this hand project: one test, one leaf, no sim or imports,
    // registry digest over the demo 0.2.0 (the patient one) and std 0.7.1 pack lines and the
    // demo.fan pin.
    let digest = hbs_files::digest(
        format!(
            "test sha256:{}\ndut sha256:{}\nregistry sha256:{}\n",
            test.sha256,
            fresh.sha256,
            safety::PATIENT_REGISTRY
        )
        .as_bytes(),
    );
    let start = c::Start {
        bench_session: Some(id.session),
        target: Known::Known(c::Target::Bench),
        tests: vec![test],
        profile_chain: vec![fresh],
        input_sha256: Some(digest.hex().into()),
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
    };
    let mut previous_generation = start.clone();
    previous_generation.bench_session = Some(id.session + 1);
    let c::StartReply::NotStarted(no_start) = client.ok(c::Method::Start, &previous_generation)
    else {
        panic!("a different session must not start the selected run");
    };
    assert!(no_start.message.contains("세대"), "{no_start:?}");
    assert!(!req.run.out.exists() || fs::read_dir(&req.run.out).unwrap().next().is_none());
    let mut stale = start.clone();
    stale.profile_chain = files.profile_chain;
    let c::StartReply::NotStarted(rejection) = client.ok(c::Method::Start, &stale) else {
        panic!("the earlier profile pins must not start a run");
    };
    assert!(rejection.message.contains("DUT 사슬"));
    // Judgment J131 (package LB-N, fix round 1): a session's run reads the bench layers its
    // connection pinned, so the bench edited since the connection (a comment) refuses the start
    // before any run folder, and the same start runs once the pinned bytes are back. The header's
    // device layers are the connection's; its inputs are then the same bytes.
    let c::StartReply::NotStarted(changed) = client.ok(c::Method::Start, &start) else {
        panic!("a bench edited since the connection must not start the run");
    };
    assert!(
        changed.message.contains("연결한 벤치 파일이 바뀌어"),
        "{changed:?}"
    );
    assert!(!req.run.out.exists() || fs::read_dir(&req.run.out).unwrap().next().is_none());
    fs::write(&files.bench.path, &connected_bench).unwrap();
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
    assert_eq!(safe.session, id.session);
    assert!(!safe.closed);
    assert_eq!(safe.state, Known::Known(c::BenchPhase::SafeConfirmed));
    assert_eq!(
        safe.channels[0].outcome,
        Some(Known::Known(c::ChannelOutcome::Confirmed))
    );
    assert_eq!(store.device_locks().unwrap().len(), 1);
    let closed: c::BenchObservation = client.ok(c::Method::CloseBench, &id);
    assert_eq!(closed.session, id.session);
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
    // The confirmation's reply is held while the lock is looked at: the demo pack's 200 ms could
    // end it first on a loaded machine. With 30 s its release ends it (package LOAD-6).
    case.patient_driver();
    let peer = case.peer("idle.bytes", &[(12, b"STOPPED\n")]);
    peer.hold_reply(16);
    let store = m::MachineStore::open_writer(case.root.clone()).unwrap();
    let files = inputs(&case, case.bench(peer.port()));
    let mut client = Client::open(&case.folder);
    let open: c::BenchObservation = client.ok(c::Method::Connect, &files);
    let arm: c::BenchObservation = client.ok(c::Method::Arm, &approve(&open));
    assert_eq!(arm.state, Known::Known(c::BenchPhase::Armed));
    let locks = store.device_locks().unwrap();
    assert_eq!(locks.len(), 1);
    if !expire {
        client.child.close_input();
    }
    // For heartbeat expiry the control pipe remains open and gets no further writes.
    peer.wait_received(16);
    assert_eq!(store.device_locks().unwrap(), locks);
    peer.release_reply();
    peer.finish();
    let ended = client.child.finish();
    let cause = if expire {
        "idle_control_loss=heartbeat_expired"
    } else {
        "idle_control_loss=eof"
    };
    let diag = std::str::from_utf8(&ended.stderr).unwrap();
    assert_eq!(
        diag.lines()
            .filter(|s| s.starts_with("idle_control_loss="))
            .collect::<Vec<_>>(),
        [cause]
    );
    // No run, but an open, armed bench: the loss drove its saved plan (J73's open-bench boundary).
    assert_eq!(
        ended.exit_code,
        LOST_WHILE_HELD,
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
    // The peer answers every request in full: the call deadline (5 s, the product's) bounds each
    // exchange, not the demo pack's 200 ms (package LOAD-6).
    case.patient_driver();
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
            expires_utc: permit_expiry(),
            without_watchdog: Some(true),
            test_bundle: None,
        },
    );
    assert!(
        refusal
            .data
            .detail
            .as_deref()
            .is_some_and(|s| s == "fingerprint_changed")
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
        safe.detail
            .as_deref()
            .is_some_and(|s| s.contains("fingerprint_changed")),
        "{safe:?}"
    );
    assert!(
        client
            .refused(c::Method::Arm, &approve(&open))
            .data
            .detail
            .as_deref()
            .is_some_and(|s| s == "reconnect_required")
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
    for (list, count, problems, exit) in [
        ("[]", 0, 0, 0),
        (
            include_str!("../../../../fixtures/s4/control/serial.candidates").trim_end(),
            1,
            0,
            0,
        ),
        (
            include_str!("../../../../fixtures/s4/control/mixed-serial.candidates").trim_end(),
            1,
            2,
            0,
        ),
        ("[]", 0, 0, 17),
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
            assert_eq!(result.issues.len(), problems, "{result:?}");
            if problems != 0 {
                for (issue, (kind, address)) in result.issues.iter().zip([
                    (c::DiscoveryIssueKind::SerialForm, "serial:EXAMPLE-INVALID"),
                    (
                        c::DiscoveryIssueKind::TransportMismatch,
                        "hid:location=EXAMPLE-HID",
                    ),
                ]) {
                    assert_eq!(
                        (
                            &issue.kind,
                            issue.address.as_deref(),
                            issue.transport.as_deref(),
                            &issue.detail
                        ),
                        (&Known::Known(kind), Some(address), Some("serial"), &None)
                    );
                }
            }
            if count == 1 {
                assert_eq!(result.candidates[0].address, "serial:location=EXAMPLE-PORT");
                assert_eq!(
                    result.candidates[0].hint.serial.as_deref(),
                    Some("EXAMPLE0001")
                );
                assert!(result.candidates[0].hint.vendor.is_none());
                // The candidate even matches the expected serial, but no device has answered ID?.
                let inspection: c::BenchObservation = client.ok(c::Method::Inspect, &files);
                assert_eq!(inspection.session, 0);
                assert_eq!(
                    inspection.devices[0].identity,
                    Known::Known(c::DeviceIdentity::Unverifiable)
                );
                assert_eq!(
                    inspection.devices[0].state,
                    Known::Known(c::DevicePhase::Disconnected)
                );
                assert!(inspection.fingerprint.is_none());
                assert!(!client.notices.iter().any(|n| {
                    n.devices
                        .iter()
                        .any(|d| d.identity == Known::Known(c::DeviceIdentity::Matched))
                }));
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
        use hbs_wire::device::Method;
        assert_eq!(
            methods,
            [Method::Initialize.as_str(), Method::DriverDiscover.as_str()],
            "{lines}"
        );
        fs::remove_file(hbs_testkit::peer::journal_path(exe)).unwrap();
        let store = m::MachineStore::open_writer(case.root.clone()).unwrap();
        assert!(store.device_locks().unwrap().is_empty());
    }
    // Replay the independent device reference with the scratch project's declared driver.
    let reference = include_str!("../../../../fixtures/s4/control/discovery.transcript");
    fs::write(hbs_testkit::peer::script_path(exe), reference).unwrap();
    let answer = client.call(c::Method::Discover, &query);
    let received = answer.field("result").unwrap();
    let expected = reference
        .lines()
        .last()
        .unwrap()
        .strip_prefix("< ")
        .unwrap();
    let device_reply = Message::parse(expected.as_bytes()).unwrap();
    assert_eq!(received.get(), device_reply.field("result").unwrap().get());
    let lines = fs::read_to_string(hbs_testkit::peer::journal_path(exe)).unwrap();
    let observed: Vec<_> = lines
        .lines()
        .filter(|line| line.starts_with('{'))
        .map(|line| hbs_wire::device::mask_transcript_line(line).unwrap())
        .collect();
    assert_eq!(
        observed,
        reference
            .lines()
            .filter_map(|line| line.strip_prefix("> "))
            .collect::<Vec<_>>()
    );
    let _: c::ShutdownAccepted = client.ok(c::Method::Shutdown, &c::Shutdown {});
    assert_eq!(client.child.finish().exit_code, Some(0));
}

#[test]
fn an_unreadable_pin_and_a_wrong_identity_never_grant_or_send_a_power_call() {
    if support::supervised(
        "bench_run::interactive::an_unreadable_pin_and_a_wrong_identity_never_grant_or_send_a_power_call",
    ) {
        return;
    }
    let case = Case::new(&support::case_folder());
    // The peer answers every request in full: the call deadline (5 s, the product's) bounds each
    // exchange, not the demo pack's 200 ms (package LOAD-6).
    case.patient_driver();
    let peer = case.peer("identity.bytes", &[(12, b"STOPPED\n")]);
    let file = case.bench(peer.port());
    let written = fs::read_to_string(&file)
        .unwrap()
        .replace("EXAMPLE0001", "EXAMPLE0002");
    fs::write(&file, written).unwrap();
    let files = inputs(&case, file);
    let store = m::MachineStore::open_writer(case.root.clone()).unwrap();
    let mut client = Client::open(&case.folder);
    let mut stale = files.clone();
    stale.bench.sha256 = "0".repeat(64);
    for method in [c::Method::Inspect, c::Method::Connect] {
        let refusal = client.refused(method, &stale);
        assert!(refusal.data.detail.as_ref().is_some_and(|v| !v.is_empty()));
        assert!(store.device_locks().unwrap().is_empty());
    }
    let opened: c::BenchObservation = client.ok(c::Method::Connect, &files);
    assert_eq!(
        opened.devices[0].identity,
        Known::Known(c::DeviceIdentity::Mismatched)
    );
    let permit = c::BenchPermitRequest {
        approval: approve(&opened),
        expires_utc: permit_expiry(),
        without_watchdog: Some(true),
        test_bundle: None,
    };
    let mismatch = client.refused(c::Method::IssuePermit, &permit);
    assert_eq!(
        mismatch.data.kind,
        Known::Known(c::ErrorKind::IdentityMismatch)
    );
    assert_eq!(mismatch.data.detail.as_deref(), Some("fan"));
    let denied: c::BenchObservation = client.ok(c::Method::Arm, &permit.approval);
    assert_ne!(denied.state, Known::Known(c::BenchPhase::Armed));
    assert!(
        denied
            .detail
            .as_deref()
            .is_some_and(|v| v.contains("identity"))
    );
    assert!(
        client
            .refused(c::Method::IssuePermit, &permit)
            .data
            .detail
            .is_some()
    );
    assert!(
        client
            .refused(
                c::Method::Keep,
                &c::BenchConnection {
                    session: opened.session
                }
            )
            .data
            .detail
            .is_some()
    );
    for method in [c::Method::Keep, c::Method::MakeSafe, c::Method::CloseBench] {
        assert!(
            client
                .refused(
                    method,
                    &c::BenchConnection {
                        session: opened.session + 1
                    }
                )
                .data
                .detail
                .as_ref()
                .is_some_and(|v| v == "stale_session")
        );
    }
    assert_eq!(store.device_locks().unwrap().len(), 1);
    assert!(store.survivors().unwrap().is_empty());
    assert!(
        !case
            .root
            .as_path()
            .join(hbs_machine_store::format::FileKind::Permits.filename())
            .exists()
    );
    let closed: c::BenchObservation = client.ok(
        c::Method::CloseBench,
        &c::BenchConnection {
            session: opened.session,
        },
    );
    assert!(closed.closed);
    assert_eq!(
        closed.channels[0].outcome,
        Some(Known::Known(c::ChannelOutcome::Confirmed))
    );
    let _: c::ShutdownAccepted = client.ok(c::Method::Shutdown, &c::Shutdown {});
    assert_eq!(client.child.finish().exit_code, Some(0));
    peer.finish();
    assert!(store.device_locks().unwrap().is_empty());
    assert_eq!(
        fs::read_to_string(case.folder.join("identity.bytes"))
            .unwrap()
            .lines()
            .skip(1)
            .collect::<Vec<_>>(),
        ["ID?", "STOP", "STATE?"]
    );
}
#[test]
fn a_wrong_safety_readback_refuses_to_close_and_keeps_the_outgoing_channel_unknown() {
    if support::supervised(
        "bench_run::interactive::a_wrong_safety_readback_refuses_to_close_and_keeps_the_outgoing_channel_unknown",
    ) {
        return;
    }
    let case = Case::new(&support::case_folder());
    // The confirmation reads RUNNING within the call deadline, not the demo pack's 200 ms
    // (package LOAD-2).
    case.patient_driver();
    let peer = case.peer("close-loss.bytes", &[(12, b"RUNNING\n")]);
    // Counts a reconnect, which this case must not see: the restart fails before it.
    peer.close_later_connections();
    let files = inputs(&case, case.bench(peer.port()));
    let store = m::MachineStore::open_writer(case.root.clone()).unwrap();
    let mut client = Client::open(&case.folder);
    let opened: c::BenchObservation = client.ok(c::Method::Connect, &files);
    use hbs_cli::MachineProcesses;
    let locked = store.device_locks().unwrap();
    assert_eq!(locked.len(), 1);
    let original = locked[0].owner.adapters[0].process;
    assert_eq!(
        hbs_cli::SystemProcesses.observe(original),
        m::ProcessLife::Alive
    );
    let armed: c::BenchObservation = client.ok(c::Method::Arm, &approve(&opened));
    assert_eq!(armed.state, Known::Known(c::BenchPhase::Armed));
    // The ladder's safe-only restart cannot launch the driver: its program is moved aside
    // (Windows lets a running program be renamed; the connected driver keeps running). The
    // restart then fails at its launch, an event, well within the engine's 5 s for it, however
    // slowly a loaded machine starts processes. Before, it launched the driver, which met the
    // end of the peer's stream (package LOAD-2); on a loaded machine that start alone outlived
    // the 5 s and the channel's cause was the readback's (`safe_unconfirmed`), not
    // `restart_failed` (package LOAD-5).
    fs::rename(
        case.install.driver_std(),
        case.folder.join("moved-driver.exe"),
    )
    .unwrap();
    let result: c::BenchObservation = client.ok(
        c::Method::CloseBench,
        &c::BenchConnection {
            session: opened.session,
        },
    );
    assert!(!result.closed, "{result:?}");
    assert_eq!(result.session, opened.session);
    assert_eq!(result.state, Known::Known(c::BenchPhase::SafeUnconfirmed));
    assert_eq!(result.channels.len(), 1);
    let ch = &result.channels[0];
    assert_eq!(ch.role.as_deref(), Some("cooler"));
    assert_eq!(ch.outcome, Some(Known::Known(c::ChannelOutcome::Unknown)));
    assert!(ch.detail.as_ref().is_some_and(|d| !d.is_empty()), "{ch:?}");
    assert_eq!(store.device_locks().unwrap(), locked);
    assert!(
        ch.detail
            .as_deref()
            .is_some_and(|v| v.contains("restart_failed")),
        "{ch:?}"
    );
    assert_eq!(peer.later_connections(), 0);
    assert_eq!(
        hbs_cli::SystemProcesses.observe(original),
        m::ProcessLife::Gone
    );
    assert!(store.survivors().unwrap().is_empty());
    assert!(
        client
            .refused(
                c::Method::Keep,
                &c::BenchConnection {
                    session: opened.session
                }
            )
            .data
            .detail
            .is_some()
    );
    let finished = client.child.finish();
    // The close was refused: the bench stays connected and its end is the end of the input.
    assert_eq!(finished.exit_code, LOST_WHILE_HELD);
    peer.finish();
    assert!(store.device_locks().unwrap().is_empty());
    assert!(store.survivors().unwrap().is_empty());
    let journal = fs::read_to_string(case.folder.join("close-loss.bytes")).unwrap();
    assert_eq!(
        journal.lines().skip(1).collect::<Vec<_>>(),
        ["ID?", "STOP", "STATE?"]
    );
}

#[test]
fn a_busy_permit_transaction_produces_no_grant_and_writes_no_device_bytes() {
    if support::supervised(
        "bench_run::interactive::a_busy_permit_transaction_produces_no_grant_and_writes_no_device_bytes",
    ) {
        return;
    }
    let case = Case::new(&support::case_folder());
    // The peer answers every request in full: the call deadline (5 s, the product's) bounds each
    // exchange, not the demo pack's 200 ms (package LOAD-6).
    case.patient_driver();
    case.verify_safety();
    let peer = case.peer("permit-refusal.bytes", &[(12, b"STOPPED\n")]);
    let files = inputs(&case, case.bench(peer.port()));
    let mut client = Client::open(&case.folder);
    let opened: c::BenchObservation = client.ok(c::Method::Connect, &files);
    let approval = approve(&opened);
    let armed: c::BenchObservation = client.ok(c::Method::Arm, &approval);
    assert_eq!(armed.state, Known::Known(c::BenchPhase::Armed));
    let kind = hbs_machine_store::format::FileKind::Permits;
    let guard = fs::File::options()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .open(
            case.root
                .as_path()
                .join(format!("{}.write-lock", kind.filename())),
        )
        .unwrap();
    guard.try_lock().unwrap();
    let issue = c::BenchPermitRequest {
        approval,
        expires_utc: permit_expiry(),
        without_watchdog: Some(true),
        test_bundle: None,
    };
    let refusal = client.refused(c::Method::IssuePermit, &issue);
    assert_eq!(refusal.data.kind, Known::Known(c::ErrorKind::Busy));
    assert!(
        refusal
            .data
            .detail
            .as_deref()
            .is_some_and(|s| !s.is_empty()),
        "{refusal:?}"
    );
    assert!(!case.root.as_path().join(kind.filename()).exists());
    let id = c::BenchConnection {
        session: armed.session,
    };
    let kept: c::BenchObservation = client.ok(c::Method::Keep, &id);
    assert_eq!(
        (kept.state, kept.permit),
        (Known::Known(c::BenchPhase::Armed), None)
    );
    assert!(client.notices.iter().all(|n| n.permit.is_none()));
    drop(guard);
    let done: c::BenchObservation = client.ok(c::Method::CloseBench, &id);
    assert!(done.closed);
    let _: c::ShutdownAccepted = client.ok(c::Method::Shutdown, &c::Shutdown {});
    assert_eq!(client.child.finish().exit_code, Some(0));
    peer.finish();
    let bytes = fs::read_to_string(case.folder.join("permit-refusal.bytes")).unwrap();
    assert_eq!(
        bytes.lines().skip(1).collect::<Vec<_>>(),
        ["ID?", "STOP", "STATE?"]
    );
    assert!(!case.root.as_path().join(kind.filename()).exists());
}

#[test]
fn incomplete_or_unresolvable_wiring_refuses_connect_before_launch_or_lock() {
    if support::supervised(
        "bench_run::interactive::incomplete_or_unresolvable_wiring_refuses_connect_before_launch_or_lock",
    ) {
        return;
    }
    let case = Case::new(&support::case_folder());
    let mut client = Client::open(&case.folder);
    let store = m::MachineStore::open_writer(case.root.clone()).unwrap();
    let sentinel = case.install.driver_std();
    fs::copy(support::built("hbs-peer.exe"), sentinel).unwrap();
    fs::write(
        hbs_testkit::peer::script_path(sentinel),
        "hbs-transcript 1 no adapter launch expected
! exit 0
",
    )
    .unwrap();
    let bench = case.bench(1);
    let base = fs::read_to_string(&bench).unwrap();
    for (line, reason) in [
        ("", "wiring_missing"),
        ("cooler='missing'", "wired_device_missing"),
        (
            "cooler='fan'\n[dut.rig_a.wiring]\ncooler='fan'",
            "wiring_duplicate",
        ),
    ] {
        fs::write(&bench, base.replace("cooler='fan'", line)).unwrap();
        let files = inputs(&case, bench.clone());
        let failure = client.refused(c::Method::Connect, &files);
        let detail = failure.data.detail.unwrap();
        assert!(!detail.is_empty() && detail.contains(reason), "{detail}");
        assert!(store.device_locks().unwrap().is_empty());
        assert!(!hbs_testkit::peer::journal_path(sentinel).exists());
    }
    let _: c::ShutdownAccepted = client.ok(c::Method::Shutdown, &c::Shutdown {});
    assert_eq!(client.child.finish().exit_code, Some(0));
}
