use super::*;
use c::ManualCompletion as Completion;
use hbs_record::{EventBody, LineOutcome, ManualMember, ManualOutcome, ReadCause, RunFlag};
use hbs_schema::{ClockName, Source};

fn request(
    at: &c::BenchObservation,
    directory: &Path,
    kind: c::ManualKind,
    member: &str,
) -> c::ManualRequest {
    c::ManualRequest {
        session: at.session,
        revision: at.revision.unwrap(),
        at: c::ManualAt::Idle {
            output_parent: directory.to_str().unwrap().into(),
        },
        target: c::ManualTarget::Role("cooler".into()),
        kind: Known::Known(kind),
        member: member.into(),
        args: vec![],
    }
}
fn evidence(
    reply: &c::ManualResult,
    role: &str,
    member: &str,
    mutated: bool,
) -> hbs_run_store::RunRecord {
    let folder = Path::new(&reply.directory);
    let folded = hbs_run_store::fold_run(folder).unwrap();
    assert!(folded.result.complete && folded.result.tests.is_empty());
    let record = hbs_run_store::read_run(folder).unwrap();
    let EventBody::Header(header) = &record.events[0].body else {
        panic!("missing record header")
    };
    assert_eq!(
        (header.target, header.clock),
        (Source::Bench, ClockName::Engine)
    );
    assert!(
        header
            .roles
            .iter()
            .any(|r| r.role.as_str() == role && r.source == Source::Bench && r.driver.is_some())
    );
    assert_eq!(
        header
            .flags
            .iter()
            .any(|f| f == RunFlag::ManualIntervention.as_str()),
        mutated
    );
    assert!(
        header
            .inputs
            .iter()
            .any(|i| i.kind == hbs_record::InputKind::Dut)
    );
    assert!(
        header
            .inputs
            .iter()
            .any(|i| i.kind == hbs_record::InputKind::Type)
    );
    assert!(
        !header
            .inputs
            .iter()
            .any(|i| i.kind == hbs_record::InputKind::Test)
    );
    assert!(matches!(
        &record.events.last().unwrap().body,
        EventBody::Tail
    ));
    let row = record
        .events
        .iter()
        .find(|e| e.n == reply.number)
        .expect("response record number");
    let EventBody::Manual(e) = &row.body else {
        panic!("response points outside manual result")
    };
    assert_eq!(
        (e.clock, e.session, e.role.as_str()),
        (ClockName::Engine, reply.session, role)
    );
    assert!(matches!(&e.member,ManualMember::Read(n)|ManualMember::Verb(n) if n.as_str()==member));
    assert!(e.halted_token.is_none());
    record
}
#[test]
fn manual_idle_read_and_write_use_a_pinned_record_and_only_the_admitted_bytes() {
    if support::supervised(
        "bench_run::interactive::manual::manual_idle_read_and_write_use_a_pinned_record_and_only_the_admitted_bytes",
    ) {
        return;
    }
    let case = Case::new(&support::case_folder());
    case.driver();
    let peer = case.peer("manual.bytes", &[(7, b"10\n"), (18, b"STOPPED\n")]);
    let files = inputs(&case, case.bench(peer.port()));
    let root = case.folder.join("manual-runs");
    fs::create_dir(&root).unwrap();
    let mut client = Client::open(&case.folder);
    let open: c::BenchObservation = client.ok(c::Method::Connect, &files);
    let read = request(&open, &root, c::ManualKind::Read, "speed");
    let stale = c::ManualRequest {
        revision: read.revision + 1,
        ..read.clone()
    };
    client.refused(c::Method::Manual, &stale);
    let observed: c::ManualResult = client.ok(c::Method::Manual, &read);
    assert_eq!(observed.outcome, Known::Known(Completion::Done));
    let observed_record = evidence(&observed, "cooler", "speed", false);
    assert!(observed_record.events.iter().any(|r|matches!(&r.body,EventBody::Read(s) if s.cause==ReadCause::Manual && s.step.is_none() && s.role.as_str()=="cooler" && s.reading.as_str()=="speed" && s.t.is_some() && s.values.len()==1)));
    let denied: c::ManualResult = client.ok(
        c::Method::Manual,
        &request(&open, &root, c::ManualKind::Invoke, "start"),
    );
    assert_eq!(denied.outcome, Known::Known(Completion::GuardRefused));
    let denials = evidence(&denied, "cooler", "start", false);
    assert!(
        !denials
            .events
            .iter()
            .any(|e| matches!(&e.body,EventBody::Manual(m) if m.is_intervention()))
    );
    let armed: c::BenchObservation = client.ok(c::Method::Arm, &approve(&open));
    let started: c::ManualResult = client.ok(
        c::Method::Manual,
        &request(&armed, &root, c::ManualKind::Invoke, "start"),
    );
    assert_eq!(started.outcome, Known::Known(Completion::Done));
    let mutation = evidence(&started, "cooler", "start", true);
    let events: Vec<_> = mutation
        .events
        .iter()
        .filter_map(|e| {
            if let EventBody::Manual(m) = &e.body {
                Some((e.n, m))
            } else {
                None
            }
        })
        .collect();
    assert_eq!(events.len(), 2);
    assert!(events[0].0 < started.number && events[0].1.is_intervention());
    assert_eq!(events[1].0, started.number);
    assert!(matches!(
        events[1].1.outcome,
        ManualOutcome::Issued {
            outcome: LineOutcome::Done,
            ..
        }
    ));
    assert_eq!(
        fs::read_dir(&root)
            .unwrap()
            .filter_map(Result::ok)
            .filter(|entry| entry.path().join("run.jsonl").is_file())
            .count(),
        3
    );
    let closed: c::BenchObservation = client.ok(
        c::Method::CloseBench,
        &c::BenchConnection {
            session: armed.session,
        },
    );
    assert!(closed.closed);
    let _: c::ShutdownAccepted = client.ok(c::Method::Shutdown, &c::Shutdown {});
    assert_eq!(client.child.finish().exit_code, Some(0));
    peer.finish();
    let bytes = fs::read_to_string(case.folder.join("manual.bytes")).unwrap();
    assert_eq!(
        bytes.lines().skip(1).collect::<Vec<_>>(),
        ["ID?", "SPEED?", "START", "STOP", "STATE?"]
    );
}

#[test]
fn direct_manual_scope_pins_the_approved_endpoint_limits_and_preserves_project_inputs() {
    if support::supervised(
        "bench_run::interactive::manual::direct_manual_scope_pins_the_approved_endpoint_limits_and_preserves_project_inputs",
    ) {
        return;
    }
    let case = Case::new(&support::case_folder());
    case.driver();
    let peer = case.peer("direct-manual.bytes", &[(7, b"10\n"), (22, b"STOPPED\n")]);
    let path = case.bench(peer.port());
    let bench = fs::read_to_string(&path)
        .unwrap()
        .replace("cooler='fan'", "");
    fs::write(&path, &bench).unwrap();
    let profile = case.project.join("duts/rig_a.dut.toml");
    let dut = "schema=1\nname='rig_a'\n";
    fs::write(&profile, dut).unwrap();
    let mut files = inputs(&case, path.clone());
    let hand = include_str!("../../../../../fixtures/s5/control/manual-scope.transcript")
        .lines()
        .nth(1)
        .unwrap()
        .strip_prefix("> ")
        .unwrap();
    let scope = |max: &str| {
        let msg =
            Message::parse(hand.replace("\"900\"", &format!("\"{max}\"")).as_bytes()).unwrap();
        c::BenchFiles::decode(msg.field("params").unwrap())
            .unwrap()
            .value
            .manual
            .unwrap()
    };
    files.manual = Some(scope("900"));
    let mut client = Client::open(&case.folder);
    let inspected: c::BenchObservation = client.ok(c::Method::Inspect, &files);
    use c::{EvidenceKind as K, EvidenceSource as S};
    assert!(
        inspected
            .evidence
            .iter()
            .any(|r| r.kind == Known::Known(K::RoleType)
                && r.source == Known::Known(S::ManualSession)
                && r.subject.role.as_deref() == Some("aux")
                && r.subject.profile.is_none())
    );
    assert!(
        inspected
            .evidence
            .iter()
            .any(|r| r.kind == Known::Known(K::ProfileValue)
                && r.source == Known::Known(S::ManualSession)
                && r.subject.path.as_deref() == Some("limit.aux_speed.max")
                && r.subject.profile.is_none())
    );
    assert!(
        inspected.devices[0].evidence.iter().any(
            |r| r.kind == Known::Known(K::Wiring) && r.source == Known::Known(S::ManualSession)
        )
    );
    let opened: c::BenchObservation = client.ok(c::Method::Connect, &files);
    assert!(
        opened
            .channels
            .iter()
            .any(|r| r.role.as_deref() == Some("aux")
                && r.device == "fan"
                && r.channel == "ep1"
                && r.endpoint == "ep1")
    );
    let root = case.folder.join("direct-runs");
    fs::create_dir(&root).unwrap();
    let selected = scope("900").target;
    let read = c::ManualRequest {
        target: selected.clone(),
        ..request(&opened, &root, c::ManualKind::Read, "speed")
    };
    let value: c::ManualResult = client.ok(c::Method::Manual, &read);
    assert_eq!(value.outcome, Known::Known(Completion::Done));
    let record = evidence(&value, "aux", "speed", false);
    let EventBody::Header(h) = &record.events[0].body else {
        panic!()
    };
    let pinned = h
        .inputs
        .iter()
        .find(|p| p.kind == hbs_record::InputKind::ManualSession)
        .unwrap();
    assert_eq!(pinned.path, "manual-session.json");
    assert_eq!(
        hbs_run_store::read_input(&root, &pinned.input).unwrap(),
        scope("900").encode().unwrap().get().as_bytes()
    );
    let armed: c::BenchObservation = client.ok(c::Method::Arm, &approve(&opened));
    assert_eq!(armed.state, Known::Known(c::BenchPhase::Armed));
    let write = |target, speed: &str| {
        let c::ManualTarget::Endpoint { mut limits, .. } = scope(speed).target else {
            panic!()
        };
        c::ManualRequest {
            target,
            args: vec![("speed".into(), limits.remove(0).max)],
            ..request(&armed, &root, c::ManualKind::Invoke, "set_speed")
        }
    };
    client.refused(
        c::Method::Manual,
        &write(c::ManualTarget::Role("aux".into()), "850"),
    );
    client.refused(c::Method::Manual, &write(scope("999").target, "950"));
    let denied: c::ManualResult = client.ok(c::Method::Manual, &write(selected.clone(), "901"));
    assert_eq!(denied.outcome, Known::Known(Completion::GuardRefused));
    evidence(&denied, "aux", "set_speed", false);
    let issued: c::ManualResult = client.ok(c::Method::Manual, &write(selected, "850"));
    assert_eq!(issued.outcome, Known::Known(Completion::Done));
    evidence(&issued, "aux", "set_speed", true);
    let closed: c::BenchObservation = client.ok(
        c::Method::CloseBench,
        &c::BenchConnection {
            session: armed.session,
        },
    );
    assert!(closed.closed);
    let _: c::ShutdownAccepted = client.ok(c::Method::Shutdown, &c::Shutdown {});
    assert_eq!(client.child.finish().exit_code, Some(0));
    peer.finish();
    assert_eq!(fs::read_to_string(path).unwrap(), bench);
    assert_eq!(fs::read_to_string(profile).unwrap(), dut);
    let log = fs::read_to_string(case.folder.join("direct-manual.bytes")).unwrap();
    assert_eq!(
        log.lines().skip(1).collect::<Vec<_>>(),
        ["ID?", "SPEED?", "SPEED 850", "STOP", "STATE?"]
    );
}
