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
