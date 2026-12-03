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
    // The peer answers every request in full: the call deadline (5 s, the product's) bounds each
    // exchange, not the demo pack's 200 ms (package LOAD-6).
    case.patient_driver();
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
    let mut start = super::safety::run_request_with(
        &case,
        &request,
        armed.session,
        super::safety::PATIENT_REGISTRY,
    );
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
    assert!(
        client.monitor.is_empty(),
        "earlier client did not subscribe"
    );
    let stale = client.refused(
        c::Method::Observe,
        &c::BenchConnection {
            session: id.session + 1,
        },
    );
    assert_eq!(stale.data.kind, Known::Known(c::ErrorKind::InvalidRequest));
    let subscribed: c::BenchConnection = client.ok(c::Method::Observe, &id);
    assert_eq!(subscribed, id);
    start.selection.tests = vec!["level".into()];
    let level = run(&mut client, &start);
    assert!(level.events.iter().any(|e| matches!(&e.body, EventBody::Read(r) if r.reading.as_str() == "speed" && !r.values.is_empty())));
    assert!(!level.events.iter().any(|e| matches!(
        &e.body,
        EventBody::Stream(_) | EventBody::Subscribe(_) | EventBody::Mark(_)
    )));
    let read = level
        .events
        .iter()
        .find_map(|e| match &e.body {
            EventBody::Read(r) if r.reading.as_str() == "speed" => Some(r),
            _ => None,
        })
        .unwrap();
    let field = &read.values[0];
    let speed = loop {
        if let Some(hit) = client.monitor.iter().find_map(|b| {
            b.readings
                .iter()
                .find(|r| r.reading == "speed")
                .map(|sample| (b, sample))
        }) {
            break hit;
        }
        client.read();
    };
    assert_eq!(speed.0.session, c::MonitorSession::Bench(id.session));
    assert!(speed.0.sequence > 0);
    assert_eq!(speed.0.clock, Known::Known(hbs_schema::ClockName::Engine));
    assert_eq!(
        (&*speed.1.role, &*speed.1.field),
        (read.role.as_str(), field.field.as_str())
    );
    assert_eq!(speed.1.source, Known::Known(hbs_schema::Source::Bench));
    assert_eq!(speed.1.origin, Known::Known(field.origin));
    assert_eq!(
        (speed.1.clock.clone(), speed.1.interval),
        (Known::Known(field.clock), Some(field.t))
    );
    assert!(
        matches!(&speed.1.value,Some(c::EvidenceValue::Quantity{value,unit}) if value.to_string()=="10" && unit=="rpm")
    );
    assert!(
        !client
            .monitor
            .iter()
            .flat_map(|b| &b.readings)
            .any(|r| r.reading == "alarm")
    );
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

#[test]
fn uncredited_monitor_batches_leave_a_gap_while_the_bench_finishes_and_accepts_control() {
    if support::supervised(
        "bench_run::interactive::streams::uncredited_monitor_batches_leave_a_gap_while_the_bench_finishes_and_accepts_control",
    ) {
        return;
    }
    let case = Case::new(&support::case_folder());
    // Each of the 32 reads is bounded by the call deadline, not the demo pack's 200 ms: on a
    // loaded machine some ended before the peer's answer was read and the record held fewer
    // than 32 values (package LOAD-2).
    case.patient_driver();
    let mut exchanges = vec![(7, b"10\n".as_slice()); 32];
    exchanges.extend([(12, b"STOPPED\n".as_slice()); 2]);
    let peer = case.peer("slow-monitor.bytes", &exchanges);
    let script = format!(
        "uses demo.fan cooler\n\ntest Monitor\n{}",
        "  expect cooler.speed == 10rpm +- 1rpm\n".repeat(32)
    );
    let req = case.request(peer.port(), &script, "runs");
    let mut client = Client::open(&case.folder);
    client.credit_monitor = false;
    let open: c::BenchObservation =
        client.ok(c::Method::Connect, &inputs(&case, req.bench.clone()));
    let armed: c::BenchObservation = client.ok(c::Method::Arm, &approve(&open));
    let id = c::BenchConnection {
        session: armed.session,
    };
    let _: c::BenchConnection = client.ok(c::Method::Observe, &id);
    let record = run(
        &mut client,
        &super::safety::run_request_with(&case, &req, id.session, super::safety::PATIENT_REGISTRY),
    );
    assert_eq!(record.events.iter().filter(|e|matches!(&e.body,EventBody::Read(r) if r.reading.as_str()=="speed" && !r.values.is_empty())).count(),32);
    assert_eq!(client.monitor.len(), 1);
    let first = client.monitor[0].sequence;
    client.monitor_credit(id.session, first + 1);
    let _: c::BenchObservation = client.ok(c::Method::Keep, &id);
    assert_eq!(client.monitor.len(), 1);
    client.monitor_credit(id.session, first);
    while client.monitor.len() == 1 {
        client.read();
    }
    let next = &client.monitor[1];
    assert!(next.sequence > first + 1);
    assert_eq!(next.lost, next.sequence - first - 1);
    let closed: c::BenchObservation = client.ok(c::Method::CloseBench, &id);
    assert!(closed.closed);
    let _: c::ShutdownAccepted = client.ok(c::Method::Shutdown, &c::Shutdown {});
    assert_eq!(client.child.finish().exit_code, Some(0));
    peer.finish();
}
