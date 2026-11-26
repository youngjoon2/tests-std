//! FX-SAFE (FR judgment 96, FR-GAP-12; `hbs_station.md` "연결 없이 안전 상태로"): a recovery of
//! the ledger's channels goes without a bench connection, once, and only the engine's answer
//! says what came of it.
use super::*;
use hbs_station::{
    LedgerChannel, LedgerReading, RecoveredChannel, RecoveryAnswer, RecoveryReport, RecoveryRequest,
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

fn read(channels: &[LedgerChannel]) -> LedgerReading {
    LedgerReading::Read(Arc::from(channels))
}

/// The reason in English, or `None` when the recovery can go.
fn why(b: &hbs_station::BenchSnapshot, bench: Option<&str>) -> Option<String> {
    b.recovery_unavailable(bench).map(|text| text.english)
}

/// Catches "안전 상태로" that needs a connection to reach the ledger's channels, a recovery that
/// is offered before the app read any channel, one sent twice or beside another request, and an
/// answer the station rewrites: its channels, its ledger, or a connection it opens. Also
/// catches a reason that is not the present fact (FX-SAFE fix F2): not read, read and failed,
/// no channel, no channel of the bench asked for.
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
    assert_eq!(
        why(&b, None).as_deref(),
        Some("the energization ledger has not been read")
    );
    let failed = LedgerReading::Failed(Arc::new(hbs_schema::human_text!("EXAMPLE", "예시")));
    station.update(cx, |s, cx| s.note_ledger(failed, cx));
    let b = bench(cx);
    assert!(!b.can_request_safety() && b.ledger_channels().is_empty());
    assert_eq!(
        b.recovery_unavailable(None).map(|t| [t.english, t.korean]),
        Some([
            "the energization ledger could not be read: EXAMPLE".into(),
            "통전 기록부를 읽지 못함: 예시".into()
        ])
    );
    station.update(cx, |s, cx| s.note_ledger(read(&[]), cx));
    let b = bench(cx);
    assert!(!b.can_request_safety());
    assert_eq!(
        why(&b, None).as_deref(),
        Some("no channel in the energization ledger at last read")
    );
    station.update(cx, |s, cx| s.note_ledger(read(&asked().asked), cx));
    let b = bench(cx);
    assert_eq!(why(&b, Some("desk3")), None);
    assert_eq!(
        why(&b, Some("ghost")).as_deref(),
        Some("no channel of bench ghost in the energization ledger at last read")
    );
    assert_eq!(b.ledger_channels(), &asked().asked[..]);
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
    assert_eq!(b.ledger, Some(read(&asked().asked)));
    assert!(b.can_request_safety());
    station.update(cx, |s, cx| attach_bench(s, 9, port.clone(), cx));
    let b = bench(cx);
    assert_eq!(b.ledger, Some(read(&asked().asked)));
    assert_eq!(b.recovery.as_ref().unwrap().number, 1);
}

/// FX-SAFE fix F2 (b). Catches the reason `벤치가 연결되어 있음` given after the engine of that
/// connection is gone, and a recovery refused for it: while the session lives the connected
/// bench takes `bench.safe`; once it ended, the ledger's read decides.
#[gpui::test]
fn a_connection_whose_engine_is_gone_does_not_hold_back_a_recovery(cx: &mut TestAppContext) {
    let port = BenchBarrier::default();
    let station = cx.new(|cx| Station::new(None, cx));
    station.update(cx, |s, cx| attach_bench(s, 8, port.clone(), cx));
    station.update(cx, |s, cx| s.note_ledger(read(&[]), cx));
    station
        .update(cx, |s, cx| {
            s.request_bench(BenchRequest::Connect(super::files()), cx)
        })
        .unwrap();
    let Some(BenchCall::Connect(_, reply)) = port.next_call() else {
        panic!("expected connect")
    };
    reply
        .send(Ok(super::observation(
            17,
            hbs_engine_client::BenchPhase::Armed,
        )))
        .unwrap();
    cx.run_until_parked();
    let bench = |cx: &mut TestAppContext| station.read_with(cx, |s, _| s.snapshot().bench.clone());
    let b = bench(cx);
    assert_eq!(why(&b, None).as_deref(), Some("A bench is connected"));
    assert!(b.session_safety_available());
    station.update(cx, |s, cx| s.end_session(cx)).unwrap();
    let b = bench(cx);
    assert_eq!(b.connection, Some(17));
    assert!(!b.session_safety_available());
    assert_eq!(
        why(&b, None).as_deref(),
        Some("no channel in the energization ledger at last read")
    );
    station.update(cx, |s, cx| s.note_ledger(read(&asked().asked), cx));
    let b = bench(cx);
    assert!(b.recovery_available() && b.can_request_safety());
    assert_eq!(b.safety_request_unavailable_in(english), None);
}

/// FX-SAFE3. Catches a [안전 상태로] not offered while the ledger could not be read (whether an
/// earlier session left power on is then unknown), one offered before a read or for a read
/// without channels, and a reason other than the ledger's for it: without a live connection a
/// failed read is the reason, the words of `recovery_unavailable` in both languages, not
/// `Disconnected`; a recovery that waits and a bench connected in a live session keep theirs.
#[gpui::test]
fn an_unread_ledger_offers_make_safe_off_with_the_ledgers_reason(cx: &mut TestAppContext) {
    let port = BenchBarrier::default();
    let station = cx.new(|cx| Station::new(None, cx));
    station.update(cx, |s, cx| attach_bench(s, 8, port.clone(), cx));
    let bench = |cx: &mut TestAppContext| station.read_with(cx, |s, _| s.snapshot().bench.clone());
    let both = |text: Option<hbs_schema::language::LocalizedText>| {
        text.map(|text| [text.english, text.korean])
    };
    let words = |english: &str, korean: &str| Some([english.to_owned(), korean.to_owned()]);
    let disconnected = words("Disconnected", "연결 안 됨");
    let unread = words(
        "the energization ledger could not be read: EXAMPLE",
        "통전 기록부를 읽지 못함: 예시",
    );
    let b = bench(cx);
    assert!(!b.safety_offered());
    assert_eq!(both(b.make_safe_unavailable()), disconnected);
    let failed = LedgerReading::Failed(Arc::new(hbs_schema::human_text!("EXAMPLE", "예시")));
    station.update(cx, |s, cx| s.note_ledger(failed.clone(), cx));
    let b = bench(cx);
    assert!(b.safety_offered());
    assert_eq!(both(b.make_safe_unavailable()), unread);
    assert_eq!(both(b.recovery_unavailable(None)), unread);
    station.update(cx, |s, cx| s.note_ledger(read(&[]), cx));
    let b = bench(cx);
    assert!(!b.safety_offered());
    assert_eq!(both(b.make_safe_unavailable()), disconnected);
    station.update(cx, |s, cx| s.note_ledger(read(&asked().asked), cx));
    let b = bench(cx);
    assert!(b.safety_offered());
    assert_eq!(b.make_safe_unavailable(), None);
    station
        .update(cx, |s, cx| {
            s.request_bench(BenchRequest::Recover(asked()), cx)
        })
        .unwrap();
    let Some(BenchCall::Recover(_, reply)) = port.next_call() else {
        panic!("expected a recovery")
    };
    // A read that fails while the recovery waits: the wait is the reason.
    station.update(cx, |s, cx| s.note_ledger(failed.clone(), cx));
    let b = bench(cx);
    assert!(b.safety_offered());
    assert_eq!(
        both(b.make_safe_unavailable()),
        words("Awaiting engine response", "엔진 응답 대기")
    );
    reply.send(Ok(answer())).unwrap();
    cx.run_until_parked();
    assert_eq!(both(bench(cx).make_safe_unavailable()), unread);
    station
        .update(cx, |s, cx| {
            s.request_bench(BenchRequest::Connect(super::files()), cx)
        })
        .unwrap();
    let Some(BenchCall::Connect(_, reply)) = port.next_call() else {
        panic!("expected connect")
    };
    reply
        .send(Ok(super::observation(
            17,
            hbs_engine_client::BenchPhase::Armed,
        )))
        .unwrap();
    cx.run_until_parked();
    let b = bench(cx);
    assert!(b.session_safety_available() && b.safety_offered());
    assert_eq!(b.make_safe_unavailable(), None);
    station.update(cx, |s, cx| s.end_session(cx)).unwrap();
    let b = bench(cx);
    assert_eq!(b.connection, Some(17));
    assert_eq!(both(b.make_safe_unavailable()), unread);
}

/// FX-SAFE fix F1. Catches a recovery read as confirmed from `all_confirmed` alone: an answer
/// that names none, or not all, of the channels asked for is not confirmed, and those channels
/// are the unanswered ones, in the order asked.
#[gpui::test]
fn an_answer_that_leaves_a_channel_asked_for_unnamed_is_not_confirmed(cx: &mut TestAppContext) {
    let port = BenchBarrier::default();
    let station = cx.new(|cx| Station::new(None, cx));
    station.update(cx, |s, cx| attach_bench(s, 8, port.clone(), cx));
    station.update(cx, |s, cx| s.note_ledger(read(&asked().asked), cx));
    let named = |report: &RecoveryReport| report.channels.clone();
    let mut confirmed = answer();
    confirmed.all_confirmed = true;
    let mut both = confirmed.clone();
    both.channels.push(RecoveredChannel {
        channel: "2".into(),
        role: "aux".into(),
        ..confirmed.channels[0].clone()
    });
    let none = RecoveryReport {
        all_confirmed: true,
        channels: vec![],
        buses: vec![],
        faults: vec![],
    };
    for (report, unanswered, is_confirmed) in [
        (none, vec!["1", "2"], false),
        (confirmed, vec!["2"], false),
        (both, vec![], true),
    ] {
        station
            .update(cx, |s, cx| {
                s.request_bench(BenchRequest::Recover(asked()), cx)
            })
            .unwrap();
        let Some(BenchCall::Recover(_, reply)) = port.next_call() else {
            panic!("expected a recovery")
        };
        reply.send(Ok(report.clone())).unwrap();
        cx.run_until_parked();
        let recovery = station.read_with(cx, |s, _| s.snapshot().bench.recovery.clone().unwrap());
        assert_eq!(
            recovery
                .unanswered()
                .map(|c| c.channel.as_str())
                .collect::<Vec<_>>(),
            unanswered,
            "{:?}",
            named(&report)
        );
        assert_eq!(recovery.confirmed(), is_confirmed, "{:?}", named(&report));
    }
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
    station.update(cx, |s, cx| s.note_ledger(read(&asked().asked), cx));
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
