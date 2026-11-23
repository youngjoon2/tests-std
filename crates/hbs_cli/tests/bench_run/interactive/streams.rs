use super::*;
use hbs_record::EventBody;

fn run(client: &mut Client, start: &c::Start) -> hbs_run_store::RunRecord {
    let reply: c::StartReply = client.ok(c::Method::Start, start);
    let c::StartReply::Started(begun) = reply else {
        panic!("start refused: {reply:?}");
    };
    while client.finished.is_empty() {
        client.read();
    }
    let ended = client.finished.pop().unwrap();
    assert_eq!(ended.run, begun.run);
    assert!(ended.complete);
    hbs_run_store::read_run(Path::new(&ended.directory)).unwrap()
}

#[test]
fn retired_alarm_messages_never_reach_idle_or_the_next_selected_record() {
    if support::supervised(
        "bench_run::interactive::streams::retired_alarm_messages_never_reach_idle_or_the_next_selected_record",
    ) {
        return;
    }
    let case = Case::new(&support::case_folder());
    case.driver();
    let peer = case.peer(
        "stream.bytes",
        &[
            (21, b"STOPPED\n"), // ALARM ON, STOP, STATE?
            (0, b"ALARM 7 old_idle\n"),
            (7, b"ALARM 8 old_run\n10\n"), // SPEED?
            (12, b"STOPPED\n"),            // next run's end
            (12, b"STOPPED\n"),            // explicit close
        ],
    );
    peer.hold_exchange(2);
    let script = "uses demo.fan cooler\n\ntest Streams\n  id streams\n  within 20 ms\n    never cooler.alarm\n\ntest Level\n  id level\n  expect cooler.speed == 10rpm +- 1rpm\n";
    let request = case.request(peer.port(), script, "runs");
    let mut client = Client::open(&case.folder);
    let files = inputs(&case, request.bench.clone());
    let open: c::BenchObservation = client.ok(c::Method::Connect, &files);
    let armed: c::BenchObservation = client.ok(c::Method::Arm, &approve(&open));
    let id = c::BenchConnection {
        session: armed.session,
    };
    let mut start = super::safety::run_request(&case, &request, armed.session);
    start.selection.tests = vec!["streams".into()];
    let first = run(&mut client, &start);
    assert!(first.events.iter().any(
        |e| matches!(&e.body, EventBody::Subscribe(s) if s.outcome == hbs_record::LineOutcome::Done)
    ));
    assert!(
        first
            .events
            .iter()
            .any(|e| matches!(&e.body, EventBody::Mark(m) if m.mark_seq == Some(0)))
    );
    peer.release_reply();
    let keep: c::BenchObservation = client.ok(c::Method::Keep, &id);
    assert_eq!(keep.state, Known::Known(c::BenchPhase::Armed));
    let rejected = run(&mut client, &start);
    assert!(
        rejected
            .events
            .iter()
            .any(|e| matches!(&e.body, EventBody::Refused(r) if r.stage == hbs_record::RefusalStage::BenchSession
                && r.preflight.is_empty() && r.diagnostics.is_empty()
                && r.session.as_ref().is_some_and(|why| why.kind == hbs_record::BenchRefusalKind::StreamReconnectRequired && why.detail.contains("다시 연결"))))
    );
    assert!(
        !rejected
            .events
            .iter()
            .any(|e| matches!(&e.body, EventBody::Subscribe(_) | EventBody::Mark(_)))
    );
    start.selection.tests = vec!["level".into()];
    let level = run(&mut client, &start);
    assert!(level.events.iter().any(|e| matches!(&e.body, EventBody::Read(r) if r.reading.as_str() == "speed" && !r.values.is_empty())));
    assert!(!level.events.iter().any(|e| matches!(
        &e.body,
        EventBody::Stream(_) | EventBody::Subscribe(_) | EventBody::Mark(_)
    )));
    let closed: c::BenchObservation = client.ok(c::Method::CloseBench, &id);
    assert!(closed.closed);
    let _: c::ShutdownAccepted = client.ok(c::Method::Shutdown, &c::Shutdown {});
    let child = client.child.finish();
    let stderr = String::from_utf8(child.stderr).unwrap();
    assert_eq!(child.exit_code, Some(0), "{stderr}");
    assert!(stderr.contains("retired_stream_messages=2"), "{stderr}");
    peer.finish();
    let bytes = fs::read_to_string(case.folder.join("stream.bytes")).unwrap();
    assert_eq!(
        bytes.lines().skip(1).collect::<Vec<_>>(),
        [
            "ID?",
            "ALARM ON",
            "STOP",
            "STATE?",
            "SPEED?",
            "STOP",
            "STATE?",
            "STOP",
            "STATE?",
            "ALARM OFF"
        ]
    );
}
