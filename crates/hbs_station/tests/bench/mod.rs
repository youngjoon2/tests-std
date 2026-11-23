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
        bench: InputFile {
            path: "example.bench.toml".into(),
            sha256: "a".repeat(64),
        },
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
        Err(StationError::SessionBusy)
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
