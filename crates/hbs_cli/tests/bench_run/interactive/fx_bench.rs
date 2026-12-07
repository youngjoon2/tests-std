//! FX-BENCH fix round (the review's F1): the bench host answers only a wait the engine still
//! has (`Engine::waiting_until`). A person's stop and a pause withdraw the engine's wait without
//! an effect; a stream message that comes afterwards is recorded and answers no wait. The real
//! `hbs.exe engine` host with the real standard driver and the loopback replay peer. Each test
//! names the old behaviour it catches.
use super::*;
use hbs_record::EventBody;

const STOPPED: &str = "uses demo.fan cooler

test Stopped
  cooler.start
    within 10 min
      expect cooler.alarm.code == 7
  teardown
    expect cooler.state == stopped
";

/// The run folder's record once a line of it holds every word of `words` (values only: the
/// record's member names are `hbs_wire`'s), the control kept alive meanwhile (`journal_line`).
fn reached(client: &mut Client, directory: &str, words: &[&str]) {
    let awaited = format!("holding {words:?}");
    client.journal_line(&Path::new(directory).join("run.jsonl"), &awaited, |line| {
        words.iter().all(|word| line.contains(word))
    });
}

/// A person's stop during the ten-minute window withdraws the engine's wait. The cleanup reads
/// `state`, and the peer answers it with an alarm line first: a stream message comes while the
/// cleanup's call is outstanding. The host records the message and answers no wait, the call is
/// answered, and the run ends with its cleanup, its end safing, its end state and its tail. The
/// host of the first round kept a copy of the window's wait and answered it at the message: the
/// engine refused the time (`no wait is outstanding`), the run broke off (`IncompleteBench`) and
/// nothing of the cleanup or the end was recorded.
#[test]
fn a_message_after_a_stop_answers_no_withdrawn_wait() {
    if support::supervised(
        "bench_run::interactive::fx_bench::a_message_after_a_stop_answers_no_withdrawn_wait",
    ) {
        return;
    }
    let case = Case::new(&support::case_folder());
    // The peer answers every request in full: the call deadline (5 s, the product's) bounds each
    // exchange, not the demo pack's 200 ms (package LOAD-6).
    case.patient_driver();
    let peer = case.peer(
        "stopped.bytes",
        &[
            // ALARM ON, START, then the cleanup's STATE?
            (22, b"ALARM 7 overspeed\nSTOPPED\n"),
            // The end: the release's STOP, the safe STOP and STATE?
            (17, b"STOPPED\n"),
            // The explicit close: STOP and STATE?
            (12, b"STOPPED\n"),
        ],
    );
    let req = case.request(peer.port(), STOPPED, "runs");
    let mut client = Client::open(&case.folder);
    let open: c::BenchObservation =
        client.ok(c::Method::Connect, &inputs(&case, req.bench.clone()));
    let armed: c::BenchObservation = client.ok(c::Method::Arm, &approve(&open));
    let id = c::BenchConnection {
        session: armed.session,
    };
    let start = super::safety::run_request_with(
        &case,
        &req,
        armed.session,
        super::safety::PATIENT_REGISTRY,
    );
    let reply: c::StartReply = client.ok(c::Method::Start, &start);
    let c::StartReply::Started(run) = reply else {
        panic!("start refused: {reply:?}");
    };
    // The window is open once the answer of `cooler.start` (its action line) is in the record:
    // the engine's next effect is the wait of its window.
    reached(&mut client, &run.directory, &["cooler.start", "done"]);
    let _: c::StopRequested = client.ok(
        c::Method::Stop,
        &c::Stop {
            run: run.run.clone(),
        },
    );
    while client.finished.is_empty() {
        client.read();
    }
    let ended = client.finished.pop().unwrap();
    assert!(ended.complete, "{ended:?}");
    let record = hbs_run_store::read_run(Path::new(&ended.directory)).unwrap();
    let kinds: Vec<&EventBody> = record.events.iter().map(|e| &e.body).collect();
    assert!(
        kinds.iter().any(|b| matches!(b, EventBody::Stop(_))),
        "{kinds:#?}"
    );
    assert!(
        kinds.iter().any(|b| matches!(b, EventBody::Stream(_))),
        "{kinds:#?}"
    );
    assert!(
        kinds.iter().any(|b| matches!(b, EventBody::Verdict(v)
            if v.verdict == hbs_schema::Verdict::Pass && v.step.path.contains(&hbs_schema::ScopeSeg::Teardown))),
        "{kinds:#?}"
    );
    assert!(
        kinds.iter().any(|b| matches!(b, EventBody::EndState(s)
            if s.state == hbs_record::EndState::Confirmed)),
        "{kinds:#?}"
    );
    assert!(matches!(kinds.last(), Some(EventBody::Tail)), "{kinds:#?}");
    let closed: c::BenchObservation = client.ok(c::Method::CloseBench, &id);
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
    let bytes = fs::read_to_string(case.folder.join("stopped.bytes")).unwrap();
    assert_eq!(
        bytes.lines().skip(1).collect::<Vec<_>>(),
        [
            "ID?",
            "ALARM ON",
            "START",
            "STATE?",
            "STOP",
            "STOP",
            "STATE?",
            "STOP",
            "STATE?",
            "ALARM OFF"
        ]
    );
}

const PAUSED: &str = "uses demo.fan cooler

test Paused
  cooler.start
    within 10 min
      expect cooler.alarm.code == 7
";

/// A debug pause during the ten-minute window withdraws the engine's wait. While the run is
/// paused the device sends an alarm (the peer holds it until the pause is seen): the host records
/// the message and answers no wait. After the resume the run ends with its end safing, its end
/// state and its tail. The host of the first round answered the withdrawn wait at the message:
/// the engine refused it and the run broke off while paused, before the message's line was even
/// written (the record ends at the pause line).
#[test]
fn a_message_during_a_pause_answers_no_withdrawn_wait() {
    if support::supervised(
        "bench_run::interactive::fx_bench::a_message_during_a_pause_answers_no_withdrawn_wait",
    ) {
        return;
    }
    let case = Case::new(&support::case_folder());
    // The peer answers every request in full: the call deadline (5 s, the product's) bounds each
    // exchange, not the demo pack's 200 ms (package LOAD-6).
    case.patient_driver();
    let peer = case.peer(
        "paused.bytes",
        &[
            // ALARM ON, START: no answer.
            (15, b""),
            // The alarm, held until the run is paused.
            (0, b"ALARM 7 overspeed\n"),
            // The end: the release's STOP, the safe STOP and STATE?
            (17, b"STOPPED\n"),
            // The explicit close: STOP and STATE?
            (12, b"STOPPED\n"),
        ],
    );
    peer.hold_exchange(2);
    let req = case.request(peer.port(), PAUSED, "runs");
    let mut client = Client::open(&case.folder);
    let open: c::BenchObservation =
        client.ok(c::Method::Connect, &inputs(&case, req.bench.clone()));
    let armed: c::BenchObservation = client.ok(c::Method::Arm, &approve(&open));
    let id = c::BenchConnection {
        session: armed.session,
    };
    let debug = c::DebugStart {
        start: super::safety::run_request_with(
            &case,
            &req,
            armed.session,
            super::safety::PATIENT_REGISTRY,
        ),
        breakpoints: Vec::new(),
        pause_on_failure: false,
        inspect: None,
        values: None,
    };
    let reply: c::StartReply = client.ok(c::Method::DebugStart, &debug);
    let c::StartReply::Started(run) = reply else {
        panic!("start refused: {reply:?}");
    };
    reached(&mut client, &run.directory, &["cooler.start", "done"]);
    while client.debug.is_empty() {
        client.read();
    }
    let control = |client: &Client, operation| c::DebugControl {
        run: run.run.clone(),
        token: client.debug.last().unwrap().token,
        operation: Known::Known(operation),
        breakpoints: None,
    };
    let pause = control(&client, c::DebugOperation::Pause);
    let _: c::StopRequested = client.ok(c::Method::DebugControl, &pause);
    while !client
        .debug
        .iter()
        .any(|d| d.state == Known::Known(c::DebugState::Paused))
    {
        client.read();
    }
    peer.release_reply();
    reached(&mut client, &run.directory, &["overspeed"]);
    let resume = control(&client, c::DebugOperation::Continue);
    let _: c::StopRequested = client.ok(c::Method::DebugControl, &resume);
    while client.finished.is_empty() {
        client.read();
    }
    let ended = client.finished.pop().unwrap();
    assert!(ended.complete, "{ended:?}");
    let record = hbs_run_store::read_run(Path::new(&ended.directory)).unwrap();
    let kinds: Vec<&EventBody> = record.events.iter().map(|e| &e.body).collect();
    for action in [
        hbs_record::PauseAction::Paused,
        hbs_record::PauseAction::Resumed,
    ] {
        assert!(
            kinds
                .iter()
                .any(|b| matches!(b, EventBody::Pause(p) if p.action == action)),
            "{kinds:#?}"
        );
    }
    assert!(
        kinds.iter().any(|b| matches!(b, EventBody::Stream(_))),
        "{kinds:#?}"
    );
    assert!(
        kinds.iter().any(|b| matches!(b, EventBody::EndState(s)
            if s.state == hbs_record::EndState::Confirmed)),
        "{kinds:#?}"
    );
    assert!(matches!(kinds.last(), Some(EventBody::Tail)), "{kinds:#?}");
    let closed: c::BenchObservation = client.ok(c::Method::CloseBench, &id);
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
}
