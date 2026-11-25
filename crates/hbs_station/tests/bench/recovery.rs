//! FX-SAFE (FR judgment 96, FR-GAP-12; `hbs_station.md` "연결 없이 안전 상태로"): a recovery of
//! the ledger's channels goes without a bench connection, once, and only the engine's answer
//! says what came of it.
use super::*;
use hbs_station::{
    LedgerChannel, RecoveredChannel, RecoveryAnswer, RecoveryReport, RecoveryRequest,
};
use std::sync::Arc;

fn english(english: &'static str, _: &'static str) -> &'static str {
    english
}

fn asked() -> RecoveryRequest {
    let channel = |channel: &str, role: &str| LedgerChannel {
        bench: "desk3".into(),
        device: "psu1".into(),
        endpoint: "output".into(),
        channel: channel.into(),
        role: role.into(),
    };
    RecoveryRequest {
        bench: Arc::from("C:\\EXAMPLE\\project\\benches\\desk3.bench.toml"),
        asked: Arc::from([channel("1", "main"), channel("2", "aux")]),
    }
}

fn answer() -> RecoveryReport {
    RecoveryReport {
        all_confirmed: false,
        channels: vec![RecoveredChannel {
            bench: "desk3".into(),
            device: "psu1".into(),
            endpoint: "output".into(),
            channel: "1".into(),
            role: "main".into(),
            outcome: Some(Known::Known(hbs_station::ChannelOutcome::Confirmed)),
            settled: true,
            detail: None,
            reason: None,
        }],
        buses: vec![],
        faults: vec![],
    }
}

/// Catches "안전 상태로" that needs a connection to reach the ledger's channels, a recovery that
/// is offered before the app read any channel, one sent twice or beside another request, and an
/// answer the station rewrites: its channels, or a connection it opens.
#[gpui::test]
fn a_recovery_goes_without_a_connection_once_and_keeps_the_engines_answer(cx: &mut TestAppContext) {
    let port = BenchBarrier::default();
    let station = cx.new(|cx| Station::new(None, cx));
    station.update(cx, |s, cx| attach_bench(s, 8, port.clone(), cx));
    let bench = |cx: &mut TestAppContext| station.read_with(cx, |s, _| s.snapshot().bench.clone());
    let b = bench(cx);
    assert!(!b.can_request_safety() && !b.recovery_available());
    assert_eq!(
        b.safety_request_unavailable_in(english),
        Some("Disconnected")
    );
    station.update(cx, |s, cx| s.note_left_energized(Some(0), cx));
    assert!(!bench(cx).can_request_safety());
    station.update(cx, |s, cx| s.note_left_energized(Some(2), cx));
    let b = bench(cx);
    assert!(b.can_request_safety() && b.recovery_available() && !b.session_safety_available());
    assert_eq!(b.safety_request_unavailable_in(english), None);
    station
        .update(cx, |s, cx| {
            s.request_bench(BenchRequest::Recover(asked()), cx)
        })
        .unwrap();
    let Some(BenchCall::Recover(sent, reply)) = port.next_call() else {
        panic!("expected a recovery")
    };
    assert_eq!(
        sent.bench,
        "C:\\EXAMPLE\\project\\benches\\desk3.bench.toml"
    );
    let b = bench(cx);
    assert_eq!(b.pending, Some(hbs_station::BenchOperation::Recover));
    assert!(!b.can_request_safety());
    assert_eq!(
        b.safety_request_unavailable_in(english),
        Some("Awaiting engine response")
    );
    assert!(
        b.status_in(english)
            .ends_with("Make safe · Requested · Awaiting engine response"),
        "{}",
        b.status_in(english)
    );
    let pending = b.recovery.clone().unwrap();
    assert_eq!(
        (pending.number, &pending.answer, &pending.asked),
        (1, &RecoveryAnswer::Pending, &asked().asked)
    );
    assert_eq!(
        station.update(cx, |s, cx| s
            .request_bench(BenchRequest::Recover(asked()), cx)),
        Err(StationError::BenchPending)
    );
    assert!(port.next_call().is_none());
    reply.send(Ok(answer())).unwrap();
    cx.run_until_parked();
    let b = bench(cx);
    assert_eq!(b.pending, None);
    assert_eq!(
        b.recovery.as_ref().unwrap().answer,
        RecoveryAnswer::Answered(Arc::new(answer()))
    );
    assert_eq!(
        (b.connection, b.observation.clone(), b.stale),
        (None, None, false)
    );
    // The ledger is the app's to read again; the station does not count a channel off.
    assert_eq!(b.left_energized, Some(2));
    assert!(b.can_request_safety());
    station.update(cx, |s, cx| attach_bench(s, 9, port.clone(), cx));
    let b = bench(cx);
    assert_eq!(b.left_energized, Some(2));
    assert_eq!(b.recovery.as_ref().unwrap().number, 1);
}

/// Catches a lost answer read as a result or sent again, an engine's refusal read as a lost
/// answer (it acted on nothing), and a recovery an engine without bench control could not
/// carry read as lost.
#[gpui::test]
fn a_lost_refused_or_unsent_recovery_keeps_its_cause_and_is_not_sent_again(
    cx: &mut TestAppContext,
) {
    let port = BenchBarrier::default();
    let station = cx.new(|cx| Station::new(None, cx));
    station.update(cx, |s, cx| attach_bench(s, 8, port.clone(), cx));
    station.update(cx, |s, cx| s.note_left_energized(Some(2), cx));
    let lost = ClientError::Ended(EngineEnd::Unknown);
    let cases = [
        (lost.clone(), RecoveryAnswer::Lost(lost)),
        (
            ClientError::NotReady,
            RecoveryAnswer::NotSent(ClientError::NotReady),
        ),
        (remote(), RecoveryAnswer::Refused(remote())),
    ];
    for (number, (error, expected)) in (1..).zip(cases) {
        station
            .update(cx, |s, cx| {
                s.request_bench(BenchRequest::Recover(asked()), cx)
            })
            .unwrap();
        let Some(BenchCall::Recover(_, reply)) = port.next_call() else {
            panic!("expected a recovery")
        };
        reply.send(Err(error)).unwrap();
        cx.run_until_parked();
        let b = station.read_with(cx, |s, _| s.snapshot().bench.clone());
        let recovery = b.recovery.unwrap();
        assert_eq!(recovery.number, number);
        assert_eq!(recovery.answer, expected);
        assert_eq!(b.pending, None);
        assert!(port.next_call().is_none());
    }
    station
        .update(cx, |s, cx| {
            s.request_bench(BenchRequest::Recover(asked()), cx)
        })
        .unwrap();
    let Some(BenchCall::Recover(_, reply)) = port.next_call() else {
        panic!("expected a recovery")
    };
    drop(reply);
    cx.run_until_parked();
    let b = station.read_with(cx, |s, _| s.snapshot().bench.clone());
    assert!(matches!(
        b.recovery.unwrap().answer,
        RecoveryAnswer::Lost(ClientError::Ended(EngineEnd::Unknown))
    ));
    assert!(port.next_call().is_none());
}

/// The engine's refusal of a recovery while a bench is connected (`hbs_wire.md` 29).
fn remote() -> ClientError {
    use hbs_engine_client::{ControlErrorKind, ErrorData, ErrorObject};
    ClientError::Remote(ErrorObject {
        code: 107,
        message: "busy".into(),
        data: ErrorData {
            kind: Known::Known(ControlErrorKind::Busy),
            detail: Some("bench_connected".into()),
            reason: None,
        },
    })
}
