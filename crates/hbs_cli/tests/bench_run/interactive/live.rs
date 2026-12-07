//! FX-LIVE fix round 1 (the review's F1, F2 and F5): the inspection of a bench debug halt over
//! the real `hbs.exe engine` owner, with the real standard driver and the loopback replay peer
//! for the fan, and for the target the debugger pack `fixtures/s5/debugger/native-rsp` whose
//! driver is the replay peer of `fixtures/s9/live/probe.peer` (no equipment, no port).
use super::*;
use hbs_machine_store::read::TrustEntry;
use hbs_record::{EventBody, ReadCause};
use hbs_rpc::{Message, MessageKind};

/// The fan's pair held by line 4, and a failure at line 5 (the peer answers 10 rpm).
const TEST: &str =
    "uses demo.fan cooler\n\ntest Held\n  cooler.start\n  expect cooler.speed == 30rpm +- 1rpm\n";

/// The debugger pack `example.rsp` in the case's project, its driver the replay peer of
/// `probe.peer`, trusted and pinned. Gives the driver, beside which the peer keeps its journal.
fn target_pack(case: &Case) -> PathBuf {
    let pack = case.project.join(".hbstudio/packs/example.rsp");
    fs::create_dir(&pack).unwrap();
    let fixture = support::in_repository("fixtures/s5/debugger");
    fs::copy(fixture.join("native-rsp/pack.toml"), pack.join("pack.toml")).unwrap();
    fs::copy(fixture.join("target-layout.toml"), pack.join("target.toml")).unwrap();
    let exe = pack.join("debugger.exe");
    fs::copy(support::built("hbs-peer.exe"), &exe).unwrap();
    let digest = hbs_files::executable_pack::Files::for_install(&pack)
        .unwrap()
        .digest;
    fs::write(
        hbs_testkit::peer::script_path(&exe),
        include_str!("../../../../../fixtures/s9/live/probe.peer")
            .replace("PACK_DIGEST", digest.hex()),
    )
    .unwrap();
    // The demo pack as the case admitted it (the patient one).
    let mut trust = case.trust();
    trust.entries.push(TrustEntry {
        pack: type_name("example.rsp"),
        version: hbs_bench::Version::parse("1.0.0").unwrap(),
        place: hbs_catalog::PackPlace::Project,
        digest,
        development_folder: None,
        listed_files: None,
        interpreter: None,
    });
    f::write_trust(&case.root, &trust).unwrap();
    let project = case.project.join("hbstudio.toml");
    fs::write(
        &project,
        fs::read_to_string(&project)
            .unwrap()
            .replace("[pack]", "[pack]\n'example.rsp' = '=1.0.0'"),
    )
    .unwrap();
    exe
}

/// The verbs of the device calls the host sent to the replay peer at `exe`, in order.
fn invoked(exe: &Path) -> Vec<String> {
    fs::read_to_string(hbs_testkit::peer::journal_path(exe))
        .unwrap()
        .lines()
        .filter_map(|l| {
            let message = Message::parse(l.as_bytes()).ok()?;
            if !matches!(&message.kind, MessageKind::Request{method,..} if method==hbs_wire::device::Method::DeviceInvoke.as_str())
            {
                return None;
            }
            Some(
                hbs_wire::device::Invoke::decode(message.field("params").unwrap())
                    .unwrap()
                    .value
                    .verb,
            )
        })
        .collect()
}

/// A manual call of `member` of `role` at the halt `token` of `run`, at the bench's revision now.
fn at_halt(
    client: &Client,
    run: &str,
    token: u64,
    role: &str,
    kind: c::ManualKind,
    member: &str,
) -> c::ManualRequest {
    let now = client.notices.last().unwrap();
    c::ManualRequest {
        session: now.session,
        revision: now.revision.unwrap(),
        at: c::ManualAt::Halted {
            run: run.into(),
            token,
        },
        target: c::ManualTarget::Role(role.into()),
        kind: Known::Known(kind),
        member: member.into(),
        args: Vec::new(),
        values: None,
    }
}

/// A bench run held at its failure, with a person's calls at the halt:
/// - F1: the target's `state` read at idle before the run is not this run's: at the halt the
///   target is unread. The manual read at the halt is in the run's record and counts.
/// - F2: the manual stop of the fan ends the pair the test holds; the halt's inspection again
///   comes at the halt's token without it, and after the read with the target's state. The
///   continue with the halt's token is taken.
/// - F5: the target's state is the bench's (`source` bench), through the bench host's position
///   (`bench/drive.rs`).
///
/// The slips: an idle read shown as the run's (F1), the halt's first inspection kept after the
/// calls (F2), a bench value with the source `simulated` (F5), and a halt's inspection again at
/// another token or sent with nothing changed.
#[test]
fn a_bench_halts_inspection_follows_the_calls_at_it_and_holds_only_this_runs_reads() {
    if support::supervised(
        "bench_run::interactive::live::a_bench_halts_inspection_follows_the_calls_at_it_and_holds_only_this_runs_reads",
    ) {
        return;
    }
    let case = Case::new(&support::case_folder());
    // The peer answers every request in full: the call deadline (5 s, the product's) bounds each
    // exchange, not the demo pack's 200 ms (package LOAD-6).
    case.patient_driver();
    let probe = target_pack(&case);
    fs::write(
        case.project.join("duts/rig_a.dut.toml"),
        "schema=1\nname='rig_a'\n[role.cooler]\ntype='demo.fan'\n[role.probe]\ntype='debugger'\nsafe='halt'\n",
    )
    .unwrap();
    let peer = case.peer(
        "live.bytes",
        &[
            // START, then the expect's SPEED?: the failure.
            (13, b"10\n"),
            // The manual STOP at the halt, then the end's safe STOP and STATE?.
            (17, b"STOPPED\n"),
            // The explicit close: STOP and STATE?.
            (12, b"STOPPED\n"),
        ],
    );
    let req = case.request(peer.port(), TEST, "runs");
    fs::write(
        &req.bench,
        format!(
            "schema=1\nname='example'\n[device.fan]\ndriver='demo.fan_ascii'\naddress='tcp:127.0.0.1:{}'\nexpect={{serial='EXAMPLE0001'}}\n[device.debug]\ndriver='example.rsp'\naddress='tcp:127.0.0.1:4308'\n[wiring]\ncooler='fan'\nprobe='debug'\n",
            peer.port()
        ),
    )
    .unwrap();
    let mut client = Client::open(&case.folder);
    let opened: c::BenchObservation =
        client.ok(c::Method::Connect, &inputs(&case, req.bench.clone()));
    // F1: the target's state read at idle, before the run.
    let idle = case.folder.join("idle");
    fs::create_dir(&idle).unwrap();
    let before: c::ManualResult = client.ok(
        c::Method::Manual,
        &c::ManualRequest {
            session: opened.session,
            revision: opened.revision.unwrap(),
            at: c::ManualAt::Idle {
                output_parent: idle.to_str().unwrap().into(),
            },
            target: c::ManualTarget::Role("probe".into()),
            kind: Known::Known(c::ManualKind::Read),
            member: "state".into(),
            args: Vec::new(),
            values: None,
        },
    );
    assert_eq!(before.outcome, Known::Known(c::ManualCompletion::Done));
    let armed: c::BenchObservation = client.ok(c::Method::Arm, &approve(&opened));
    assert_eq!(
        armed.state,
        Known::Known(c::BenchPhase::Armed),
        "{:?}",
        armed.detail
    );
    let mut start = super::safety::run_request(&case, &req, armed.session);
    let debug = |start: c::Start| c::DebugStart {
        start,
        breakpoints: Vec::new(),
        pause_on_failure: true,
        inspect: Some(true),
        values: None,
    };
    // The run's input digest names the registry of this project (the target's pack among its
    // packs); the engine's refusal gives the one it computed, and the start goes with it.
    let run = match client.ok(c::Method::DebugStart, &debug(start.clone())) {
        c::StartReply::Started(run) => run,
        c::StartReply::NotStarted(c::NotStarted {
            reason:
                c::RefusalData::DigestMismatch {
                    expected, actual, ..
                },
            ..
        }) => {
            let sent = start.input_sha256.clone().unwrap();
            start.input_sha256 = Some(if expected == sent { actual } else { expected });
            let reply: c::StartReply = client.ok(c::Method::DebugStart, &debug(start));
            let c::StartReply::Started(run) = reply else {
                panic!("{reply:?}")
            };
            run
        }
        other => panic!("{other:?}"),
    };
    let failure = Known::Known(c::DebugState::AtFailure);
    while !client.debug.iter().any(|d| d.state == failure) {
        client.read();
    }
    let halt = client
        .debug
        .iter()
        .find(|d| d.state == failure)
        .unwrap()
        .clone();
    let first = halt.inspection.clone().unwrap();
    assert_eq!(
        first
            .held
            .iter()
            .map(|h| (
                h.kind.clone(),
                h.role.as_str(),
                h.pair.as_deref(),
                h.release.as_deref(),
                h.by.clone(),
                h.step.as_ref().map(|s| s.line)
            ))
            .collect::<Vec<_>>(),
        [(
            Known::Known(c::HeldKind::Pair),
            "cooler",
            Some("running"),
            Some("stop"),
            Known::Known(c::HeldBy::Test),
            Some(4)
        )],
        "{first:?}"
    );
    let unread = c::TargetEntry {
        role: "probe".into(),
        outcome: None,
        state: None,
    };
    assert_eq!(
        first.targets,
        std::slice::from_ref(&unread),
        "F1: the idle read"
    );
    while !client
        .notices
        .iter()
        .any(|n| n.state == Known::Known(c::BenchPhase::Paused))
    {
        client.read();
    }
    // F2: the manual stop at the halt ends the test's pair.
    let request = at_halt(
        &client,
        &run.run,
        halt.token,
        "cooler",
        c::ManualKind::Invoke,
        "stop",
    );
    let stopped: c::ManualResult = client.ok(c::Method::Manual, &request);
    assert_eq!(stopped.outcome, Known::Known(c::ManualCompletion::Done));
    while client.inspections.is_empty() {
        client.read();
    }
    let without = client.inspections[0].clone();
    assert_eq!(
        (without.run.as_str(), without.token),
        (run.run.as_str(), halt.token)
    );
    assert!(without.inspection.held.is_empty(), "{without:?}");
    assert_eq!(without.inspection.targets, [unread]);
    // F1 and F5: the manual read at the halt is this run's, and the bench's.
    let request = at_halt(
        &client,
        &run.run,
        halt.token,
        "probe",
        c::ManualKind::Read,
        "state",
    );
    let read: c::ManualResult = client.ok(c::Method::Manual, &request);
    assert_eq!(read.outcome, Known::Known(c::ManualCompletion::Done));
    while client.inspections.len() < 2 {
        client.read();
    }
    let with = client.inspections[1].clone();
    assert_eq!(with.token, halt.token);
    let [target] = &with.inspection.targets[..] else {
        panic!("{with:?}")
    };
    let state = target.state.as_ref().unwrap();
    assert_eq!(
        (
            target.role.as_str(),
            target.outcome.clone(),
            state.reading.as_str(),
            state.source.clone(),
            state.clock.clone()
        ),
        (
            "probe",
            Some(Known::Known(c::ManualCompletion::Done)),
            "state",
            Known::Known(hbs_schema::Source::Bench),
            // The answer's own clock, the driver's (`probe.peer`), as the record has it.
            Known::Known(hbs_schema::ClockName::Adapter)
        ),
        "{with:?}"
    );
    assert_eq!(
        state.value,
        Some(c::EvidenceValue::Text("halted".into())),
        "{with:?}"
    );
    // The halt's token is still the run's: the continue with it is taken.
    let _: c::StopRequested = client.ok(
        c::Method::DebugControl,
        &c::DebugControl {
            run: run.run.clone(),
            token: halt.token,
            operation: Known::Known(c::DebugOperation::Continue),
            breakpoints: None,
        },
    );
    while client.finished.is_empty() {
        client.read();
    }
    assert_eq!(client.inspections.len(), 2, "{:?}", client.inspections);
    let tokens: Vec<_> = client.debug.iter().map(|d| d.token).collect();
    assert!(tokens.windows(2).all(|w| w[0] < w[1]), "{tokens:?}");
    let ended = client.finished.pop().unwrap();
    assert!(ended.complete, "{ended:?}");
    // F1: the run's record has no read of the target before its halt; its first is the manual
    // read at the halt.
    let record = hbs_run_store::read_run(Path::new(&ended.directory)).unwrap();
    let paused = record
        .events
        .iter()
        .position(|e| matches!(&e.body, EventBody::Pause(_)))
        .unwrap();
    let reads: Vec<_> = record
        .events
        .iter()
        .enumerate()
        .filter_map(|(at, e)| match &e.body {
            EventBody::Read(r) if r.role.as_str() == "probe" => Some((at > paused, r.cause)),
            _ => None,
        })
        .collect();
    assert_eq!(reads.first(), Some(&(true, ReadCause::Manual)), "{reads:?}");
    let closed: c::BenchObservation = client.ok(
        c::Method::CloseBench,
        &c::BenchConnection {
            session: armed.session,
        },
    );
    assert!(closed.closed);
    let _: c::ShutdownAccepted = client.ok(c::Method::Shutdown, &c::Shutdown {});
    let child = client.child.finish();
    assert_eq!(
        child.exit_code,
        Some(0),
        "{}",
        String::from_utf8_lossy(&child.stderr)
    );
    peer.finish();
    let bytes = fs::read_to_string(case.folder.join("live.bytes")).unwrap();
    assert_eq!(
        bytes.lines().skip(1).collect::<Vec<_>>(),
        [
            "ID?", "START", "SPEED?", "STOP", "STOP", "STATE?", "STOP", "STATE?"
        ]
    );
    // The target's driver was asked for its state at idle, at the halt and after each safing:
    // nothing was read for the inspections.
    assert_eq!(invoked(&probe), ["state", "state", "state", "state"]);
}
