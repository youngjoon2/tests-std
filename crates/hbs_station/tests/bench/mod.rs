mod ledger_order;
mod permits;
mod recovery;

use gpui::{AppContext, TestAppContext};
use hbs_engine_client::{
    BenchFiles, BenchObservation, BenchPhase, ClientError, EngineEnd, InputFile, Known,
};
use hbs_station::{
    BenchRequest, Station, StationError,
    fixtures::{BenchBarrier, BenchCall, attach_bench},
};

fn files() -> BenchFiles {
    BenchFiles {
        manual: None,
        bench: InputFile {
            path: "example.bench.toml".into(),
            sha256: "a".repeat(64),
        },
        bench_local: None,
        profile_chain: vec![InputFile {
            path: "example.dut.toml".into(),
            sha256: "b".repeat(64),
        }],
    }
}

fn observation(id: u64, state: BenchPhase) -> BenchObservation {
    BenchObservation {
        idle_time: None,
        session: id,
        revision: None,
        closed: false,
        state: Known::Known(state),
        fingerprint: None,
        devices: Vec::new(),
        channels: Vec::new(),
        evidence: Vec::new(),
        permit: None,
        detail: None,
    }
}

#[gpui::test]
fn a_superseded_arm_answer_cannot_replace_safety_or_retry_a_lost_response(cx: &mut TestAppContext) {
    let port = BenchBarrier::default();
    let station = cx.new(|cx| Station::new(None, cx));
    station.update(cx, |s, cx| attach_bench(s, 8, port.clone(), cx));
    let before = station.read_with(cx, |s, _| s.snapshot());
    station
        .update(cx, |s, cx| {
            s.request_bench(BenchRequest::Connect(files()), cx)
        })
        .unwrap();
    let Some(BenchCall::Connect(inputs, reply)) = port.next_call() else {
        panic!("expected connect")
    };
    assert_eq!(inputs, files());
    assert!(station.read_with(cx, |s, _| s.snapshot().bench.observation.is_none()));
    reply
        .send(Ok(observation(17, BenchPhase::Disarmed)))
        .unwrap();
    cx.run_until_parked();
    assert_eq!(before.bench.connection, None);
    assert_eq!(
        station.read_with(cx, |s, _| s.snapshot().bench.connection),
        Some(17)
    );
    let approval = hbs_station::BenchApproval {
        session: 17,
        fingerprint: "a".repeat(64),
        unreadable_protection: vec![],
        unverified_safety: vec!["relay".into()],
    };
    station
        .update(cx, |s, cx| {
            s.request_bench(BenchRequest::Arm(approval.clone()), cx)
        })
        .unwrap();
    let Some(BenchCall::Arm(seen, late)) = port.next_call() else {
        panic!("expected arm")
    };
    assert_eq!(seen, approval);
    assert_eq!(
        station.update(cx, |s, cx| s.request_bench(BenchRequest::Keep, cx)),
        Err(StationError::BenchPending)
    );
    station
        .update(cx, |s, cx| s.request_bench(BenchRequest::MakeSafe, cx))
        .unwrap();
    let Some(BenchCall::MakeSafe(input, safe)) = port.next_call() else {
        panic!("expected safety")
    };
    assert_eq!(input.session, 17);
    drop(safe);
    cx.run_until_parked();
    late.send(Ok(observation(17, BenchPhase::Armed))).unwrap();
    cx.run_until_parked();
    let snapshot = station.read_with(cx, |s, _| s.snapshot());
    assert!(snapshot.bench.stale);
    assert_eq!(
        snapshot.bench.error.as_deref(),
        Some(&hbs_station::BenchFault::Client(ClientError::Ended(
            EngineEnd::Unknown
        )))
    );
    assert_eq!(
        snapshot.bench.observation.as_deref(),
        Some(&observation(17, BenchPhase::Disarmed))
    );
    assert!(port.next_call().is_none());
}

#[gpui::test]
fn a_late_safe_confirmation_after_host_replacement_cannot_close_the_new_connection(
    cx: &mut TestAppContext,
) {
    let port = BenchBarrier::default();
    let station = cx.new(|cx| Station::new(None, cx));
    station.update(cx, |s, cx| attach_bench(s, 8, port.clone(), cx));
    station
        .update(cx, |s, cx| {
            s.request_bench(BenchRequest::Connect(files()), cx)
        })
        .unwrap();
    let Some(BenchCall::Connect(_, answer)) = port.next_call() else {
        panic!("connect")
    };
    answer.send(Ok(observation(17, BenchPhase::Armed))).unwrap();
    cx.run_until_parked();
    station
        .update(cx, |s, cx| s.request_bench(BenchRequest::MakeSafe, cx))
        .unwrap();
    let Some(BenchCall::MakeSafe(request, late)) = port.next_call() else {
        panic!("safety")
    };
    assert_eq!(request.session, 17);
    let next = BenchBarrier::default();
    station.update(cx, |s, cx| attach_bench(s, 9, next.clone(), cx));
    station
        .update(cx, |s, cx| {
            s.request_bench(BenchRequest::Connect(files()), cx)
        })
        .unwrap();
    let Some(BenchCall::Connect(_, reply)) = next.next_call() else {
        panic!("replacement connect")
    };
    reply
        .send(Ok(observation(18, BenchPhase::Disarmed)))
        .unwrap();
    cx.run_until_parked();
    late.send(Ok(observation(17, BenchPhase::SafeConfirmed)))
        .unwrap();
    cx.run_until_parked();
    let snapshot = station.read_with(cx, |s, _| s.snapshot());
    assert_eq!(snapshot.bench.connection, Some(18));
    assert_eq!(
        snapshot.bench.observation.as_deref(),
        Some(&observation(18, BenchPhase::Disarmed))
    );
    assert!(snapshot.bench.pending.is_none() && snapshot.bench.error.is_none());
    assert!(port.next_call().is_none() && next.next_call().is_none());
}

#[gpui::test]
fn a_manual_request_needs_a_current_position_and_a_lost_answer_never_changes_measurements(
    cx: &mut TestAppContext,
) {
    use hbs_station::monitor::{ManualAt, ManualKind, ManualRequest, ManualTarget};
    let port = BenchBarrier::default();
    let station = cx.new(|cx| Station::new(None, cx));
    station.update(cx, |s, cx| attach_bench(s, 3, port.clone(), cx));
    let send = |req, cx: &mut TestAppContext| station.update(cx, |s, cx| s.request_bench(req, cx));
    send(BenchRequest::Connect(files()), cx).unwrap();
    let Some(BenchCall::Connect(_, reply)) = port.next_call() else {
        panic!("connect")
    };
    let mut observed = observation(7, BenchPhase::Disarmed);
    observed.revision = Some(2);
    reply.send(Ok(observed)).unwrap();
    cx.run_until_parked();
    let mut req = ManualRequest {
        session: 7,
        revision: 2,
        at: ManualAt::Idle {
            output_parent: "example/runs".into(),
        },
        target: ManualTarget::Role("main".into()),
        kind: Known::Known(ManualKind::Invoke),
        member: "set".into(),
        args: vec![],
    };
    assert!(send(BenchRequest::Manual(Box::new(req.clone())), cx).is_err());
    req.kind = Known::Known(ManualKind::Read);
    req.member = "speed".into();
    req.revision = 1;
    assert_eq!(
        send(BenchRequest::Manual(Box::new(req.clone())), cx),
        Err(StationError::BenchDataStale)
    );
    req.revision = 2;
    let idle = req.at.clone();
    req.at = ManualAt::Halted {
        run: "example".into(),
        token: 4,
    };
    assert!(send(BenchRequest::Manual(Box::new(req.clone())), cx).is_err());
    assert!(port.next_call().is_none());
    send(BenchRequest::Observe, cx).unwrap();
    let Some(BenchCall::Observe(id, reply)) = port.next_call() else {
        panic!("monitor subscription")
    };
    assert_eq!(id.session, 7);
    reply.send(Ok(id)).unwrap();
    cx.run_until_parked();
    send(BenchRequest::Observe, cx).unwrap();
    assert!(port.next_call().is_none());
    req.at = idle;
    send(BenchRequest::Manual(Box::new(req.clone())), cx).unwrap();
    let Some(BenchCall::Manual(actual, lost)) = port.next_call() else {
        panic!("manual read")
    };
    assert_eq!(actual, req);
    drop(lost);
    cx.run_until_parked();
    let snapshot = station.read_with(cx, |s, _| s.snapshot());
    assert!(
        snapshot.bench.stale
            && snapshot.bench.last_manual.is_none()
            && snapshot.bench.monitor.batches.is_empty()
    );
    assert_eq!(
        snapshot.bench.observation.as_ref().unwrap().state,
        Known::Known(BenchPhase::Disarmed)
    );
    assert!(port.next_call().is_none());
}
#[gpui::test]
fn a_close_from_previous_wiring_cannot_confirm_the_same_channel_on_its_replacement(
    cx: &mut TestAppContext,
) {
    let port = BenchBarrier::default();
    let station = cx.new(|cx| Station::new(None, cx));
    station.update(cx, |s, cx| attach_bench(s, 8, port.clone(), cx));
    station
        .update(cx, |s, cx| {
            s.request_bench(BenchRequest::Connect(files()), cx)
        })
        .unwrap();
    let Some(BenchCall::Connect(_, answer)) = port.next_call() else {
        panic!("connect")
    };
    answer.send(Ok(observation(17, BenchPhase::Armed))).unwrap();
    cx.run_until_parked();
    station
        .update(cx, |s, cx| s.request_bench(BenchRequest::Close, cx))
        .unwrap();
    let Some(BenchCall::CloseBench(request, late)) = port.next_call() else {
        panic!("close")
    };
    assert_eq!(request.session, 17);
    let next = BenchBarrier::default();
    station.update(cx, |s, cx| attach_bench(s, 9, next.clone(), cx));
    let mut replacement = files();
    replacement.bench.path = "second.bench.toml".into();
    replacement.bench.sha256 = "c".repeat(64);
    station
        .update(cx, |s, cx| {
            s.request_bench(BenchRequest::Connect(replacement.clone()), cx)
        })
        .unwrap();
    let Some(BenchCall::Connect(actual, reply)) = next.next_call() else {
        panic!("replacement connect")
    };
    assert_eq!(actual, replacement);
    let mut current = observation(18, BenchPhase::Disarmed);
    current.channels.push(hbs_engine_client::BenchChannel {
        device: "second".into(),
        endpoint: "out".into(),
        channel: "1".into(),
        role: Some("main".into()),
        outcome: None,
        detail: None,
    });
    reply.send(Ok(current.clone())).unwrap();
    cx.run_until_parked();
    let mut old = observation(17, BenchPhase::SafeConfirmed);
    old.closed = true;
    let mut channel = current.channels[0].clone();
    channel.device = "first".into();
    channel.outcome = Some(Known::Known(hbs_engine_client::ChannelOutcome::Confirmed));
    old.channels.push(channel);
    late.send(Ok(old)).unwrap();
    cx.run_until_parked();
    let snapshot = station.read_with(cx, |s, _| s.snapshot());
    assert_eq!(snapshot.bench.connection, Some(18));
    assert_eq!(snapshot.bench.observation.as_deref(), Some(&current));
    assert!(snapshot.bench.pending.is_none() && snapshot.bench.error.is_none());
    assert!(port.next_call().is_none() && next.next_call().is_none());
}

/// FX-WIZ: a discovery's answer belongs to its query. The snapshot names the query of the last
/// discovery; a new query drops the answer of the one before until it is answered (no answer is
/// not an empty list), and a refused discovery leaves it unanswered with the fault. Catches a
/// list shown under a query it does not answer (the bench panel, the page and the wizard read
/// this), and the old list kept as the new query's answer.
#[gpui::test]
fn a_discovery_answer_belongs_to_its_query_and_a_new_query_drops_the_old_answer(
    cx: &mut TestAppContext,
) {
    use hbs_station::{DiscoveryCandidate, DiscoveryHint, DiscoveryQuery};
    let port = BenchBarrier::default();
    let station = cx.new(|cx| Station::new(None, cx));
    station.update(cx, |s, cx| attach_bench(s, 5, port.clone(), cx));
    let query = |transport: &str| DiscoveryQuery {
        driver: "demo.fan_ascii".into(),
        transport: transport.into(),
    };
    station
        .update(cx, |s, cx| {
            s.request_bench(BenchRequest::Discover(query("serial")), cx)
        })
        .unwrap();
    let snapshot = station.read_with(cx, |s, _| s.snapshot());
    assert_eq!(snapshot.bench.discovery, Some(query("serial")));
    assert!(snapshot.bench.candidates.is_none());
    let Some(BenchCall::Discover(asked, reply)) = port.next_call() else {
        panic!("discovery")
    };
    assert_eq!(asked, query("serial"));
    let found = DiscoveryCandidate {
        address: "serial:usb=FFFF:0001:EXAMPLE0001".into(),
        hint: DiscoveryHint::default(),
    };
    reply
        .send(Ok(hbs_station::fixtures::DiscoveryResult {
            candidates: vec![found.clone()],
            issues: vec![],
        }))
        .unwrap();
    cx.run_until_parked();
    let snapshot = station.read_with(cx, |s, _| s.snapshot());
    assert_eq!(snapshot.bench.discovery, Some(query("serial")));
    assert_eq!(snapshot.bench.candidates.as_deref(), Some(&[found][..]));
    station
        .update(cx, |s, cx| {
            s.request_bench(BenchRequest::Discover(query("tcp")), cx)
        })
        .unwrap();
    let snapshot = station.read_with(cx, |s, _| s.snapshot());
    assert_eq!(snapshot.bench.discovery, Some(query("tcp")));
    assert!(snapshot.bench.candidates.is_none() && snapshot.bench.discovery_issues.is_empty());
    let Some(BenchCall::Discover(_, refused)) = port.next_call() else {
        panic!("second discovery")
    };
    refused
        .send(Err(ClientError::Ended(EngineEnd::Unknown)))
        .unwrap();
    cx.run_until_parked();
    let snapshot = station.read_with(cx, |s, _| s.snapshot());
    assert_eq!(snapshot.bench.discovery, Some(query("tcp")));
    assert!(snapshot.bench.candidates.is_none() && snapshot.bench.error.is_some());
    assert!(port.next_call().is_none());
}

/// Package LB-G (ADR 0057): the files a preflight and a connection send carry this PC's local
/// layer as the model read it, by its path and digest right after the bench file, and carry no
/// local layer when the bench's folder has none. Catches the local layer left out (the engine
/// then refuses the bench with `bench_local_mismatch`), sent in place of the bench file or with
/// another digest, and a member sent for a layer that is not there.
#[gpui::test]
fn the_files_sent_carry_the_local_layer_the_model_read(cx: &mut TestAppContext) {
    use std::path::Path;
    let bench = Path::new("benches/desk3.bench.toml");
    let local = Path::new("benches/desk3.bench.local.toml");
    let dut = Path::new("ecu_a.dut.toml");
    let (shared_digest, local_digest, dut_digest) =
        ("a".repeat(64), "c".repeat(64), "b".repeat(64));
    let layered = Station::bench_files(
        (bench, &shared_digest),
        Some((local, &local_digest)),
        &[(dut, &dut_digest)],
    )
    .unwrap();
    assert_eq!(
        layered.bench,
        InputFile {
            path: "benches/desk3.bench.toml".into(),
            sha256: shared_digest.clone(),
        }
    );
    assert_eq!(
        layered.bench_local,
        Some(InputFile {
            path: "benches/desk3.bench.local.toml".into(),
            sha256: local_digest.clone(),
        })
    );
    let alone = Station::bench_files((bench, &shared_digest), None, &[(dut, &dut_digest)]).unwrap();
    assert_eq!(alone.bench_local, None);
    assert_eq!(alone.bench, layered.bench);
    // What the station sends is those files, for a preflight and for a connection.
    let port = BenchBarrier::default();
    let station = cx.new(|cx| Station::new(None, cx));
    station.update(cx, |s, cx| attach_bench(s, 5, port.clone(), cx));
    station
        .update(cx, |s, cx| {
            s.request_bench(BenchRequest::Preflight(layered.clone()), cx)
        })
        .unwrap();
    let Some(BenchCall::Inspect(sent, reply)) = port.next_call() else {
        panic!("preflight")
    };
    assert_eq!(sent, layered);
    reply
        .send(Ok(observation(1, BenchPhase::Disarmed)))
        .unwrap();
    cx.run_until_parked();
    station
        .update(cx, |s, cx| {
            s.request_bench(BenchRequest::Connect(layered.clone()), cx)
        })
        .unwrap();
    let Some(BenchCall::Connect(sent, _)) = port.next_call() else {
        panic!("connection")
    };
    assert_eq!(sent.bench_local, layered.bench_local);
}
