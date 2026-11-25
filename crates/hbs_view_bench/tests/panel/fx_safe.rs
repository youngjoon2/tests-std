//! FX-SAFE (FR judgment 96, FR-GAP-12; `hbs_view_bench.md` "연결 없이 안전 상태로"): the
//! ledger's rows are the action that makes their bench safe without a connection, and the
//! engine's answer is shown as it came while the rows stay those of the station's last ledger
//! read (the panel's own, or the assembly's after the answer).
use super::*;
use hbs_station::{
    BenchRequest, ClientError, LedgerChannel, LedgerReading, RecoveredChannel, RecoveryReport,
    RecoveryRequest,
    fixtures::{BenchBarrier, BenchCall, attach_bench},
};
use std::{cell::RefCell, rc::Rc};

const LEDGER: &[u8] = include_bytes!("../../../../fixtures/s9/safe/energize.json");
const BENCH: &str = "C:\\EXAMPLE\\project\\benches\\desk3.bench.toml";
const ENERGIZED: [&str; 2] = [
    "통전 가능성 남음|벤치 desk3 · 장비 psu1 · 끝점 output · 채널 1 · 역할 main",
    "통전 가능성 남음|벤치 desk3 · 장비 psu1 · 끝점 output · 채널 2 · 역할 aux",
];

fn ledger_channel(bench: &str, device: &str, channel: &str, role: &str) -> LedgerChannel {
    LedgerChannel {
        bench: bench.into(),
        device: device.into(),
        endpoint: "output".into(),
        channel: channel.into(),
        role: role.into(),
    }
}

fn asked() -> RecoveryRequest {
    RecoveryRequest {
        bench: Arc::from(BENCH),
        asked: Arc::from([
            ledger_channel("desk3", "psu1", "1", "main"),
            ledger_channel("desk3", "psu1", "2", "aux"),
        ]),
    }
}

/// The engine's answer of `fixtures/s9/safe/recover.transcript`.
fn answer() -> RecoveryReport {
    let channel = |channel: &str, role: &str, outcome, settled| RecoveredChannel {
        bench: "desk3".into(),
        device: "psu1".into(),
        endpoint: "output".into(),
        channel: channel.into(),
        role: role.into(),
        outcome: Some(Known::Known(outcome)),
        settled,
        detail: None,
        reason: None,
    };
    RecoveryReport {
        all_confirmed: false,
        channels: vec![
            channel("1", "main", ChannelOutcome::Confirmed, true),
            channel("2", "aux", ChannelOutcome::Failed, false),
        ],
        buses: vec![],
        faults: vec![],
    }
}

/// The painted rows as `<label>|<detail>`, after the pending work.
fn rows(visual: &mut VisualTestContext, panel: &Entity<BenchPanel>) -> Vec<String> {
    visual.run_until_parked();
    visual.update(|w, cx| {
        w.draw(cx).clear(cx);
        panel
            .read(cx)
            .frame(cx)
            .rows
            .iter()
            .map(|r| {
                format!(
                    "{}|{}",
                    r.label.as_deref().unwrap_or(""),
                    r.detail.as_deref().unwrap_or("")
                )
            })
            .collect()
    })
}

struct Opened<'a> {
    station: Entity<Station>,
    port: BenchBarrier,
    panel: Entity<BenchPanel>,
    visual: &'a mut VisualTestContext,
}

/// A panel over a station with a hand-driven engine and the two-channel hand ledger, which the
/// panel reads when it is made.
fn opened<'a>(cx: &'a mut TestAppContext, name: &str) -> Opened<'a> {
    let folder = hbs_testkit::scratch_dir(name);
    std::fs::write(folder.join("energize.json"), LEDGER).unwrap();
    let root = hbs_workspace::StoreRoot::new(folder).unwrap();
    let port = BenchBarrier::default();
    let station = cx.new(|cx| Station::new(None, cx));
    station.update(cx, |s, cx| attach_bench(s, 8, port.clone(), cx));
    let model = station.clone();
    let (panel, visual) = cx.add_window_view(|w, cx| {
        let look = cx.new(|cx| UiAppearance::defaults(w, cx));
        look.update(cx, |a, cx| a.set_language(hbs_ui::UiLanguage::Korean, cx));
        BenchPanel::new(model, Some(Ok(root)), look, 0, cx)
    });
    Opened {
        station,
        port,
        panel,
        visual,
    }
}

/// Activates the `통전 가능성 남음` row of `channel` with Enter.
fn activate(visual: &mut VisualTestContext, panel: &Entity<BenchPanel>, channel: &LedgerChannel) {
    let tree = visual.update(|_, cx| panel.read(cx).tree.clone());
    let id = crate::rows::energize_id(channel);
    visual.update(|w, cx| {
        tree.update(cx, |t, cx| t.select(&id, cx)).unwrap();
        w.focus(&tree.focus_handle(cx), cx);
    });
    visual.simulate_keystrokes("enter");
}

/// Catches a ledger row that does nothing when activated, names another bench or sends a
/// request itself; a panel read the station is not given (FX-SAFE fix F2: the availability
/// and the channels of "안전 상태로" then come from another read than the rows); an answer whose
/// words are not the engine's (a failed channel shown as confirmed, a cleared entry not said);
/// and rows counted down from the answer (fix F3): after the answer they stay the last read's
/// until a read says otherwise, and then they are exactly that read's, whoever read it (here a
/// channel of bench `lab2` that no answer named, and its row asks for `lab2`).
#[gpui::test]
fn a_ledger_row_asks_for_its_bench_and_the_rows_are_the_stations_last_read(
    cx: &mut TestAppContext,
) {
    let Opened {
        station,
        port,
        panel,
        visual,
        ..
    } = opened(cx, "bench-ledger-safe");
    assert_eq!(rows(visual, &panel), ENERGIZED);
    assert_eq!(
        station.read_with(visual, |s, _| s.snapshot().bench.ledger.clone()),
        Some(LedgerReading::Read(asked().asked))
    );
    let asked_for = Rc::new(RefCell::new(Vec::new()));
    let sink = asked_for.clone();
    visual.update(|_, cx| {
        cx.subscribe(&panel, move |_, event: &LedgerSafe, _| {
            sink.borrow_mut().push(event.clone())
        })
        .detach()
    });
    activate(visual, &panel, &asked().asked[1]);
    assert_eq!(
        *asked_for.borrow(),
        [LedgerSafe {
            bench: "desk3".into()
        }]
    );
    assert!(
        port.next_call().is_none(),
        "the panel sent a request itself"
    );
    station
        .update(visual, |s, cx| {
            s.request_bench(BenchRequest::Recover(asked()), cx)
        })
        .unwrap();
    let Some(BenchCall::Recover(_, reply)) = port.next_call() else {
        panic!("expected a recovery")
    };
    let pending = rows(visual, &panel);
    assert_eq!(
        pending[0],
        format!("연결 없이 안전 상태로|벤치 파일 {BENCH} · 요청됨 · 엔진 응답 대기")
    );
    assert_eq!(&pending[1..], ENERGIZED);
    reply.send(Ok(answer())).unwrap();
    let answered = [
        format!("연결 없이 안전 상태로|벤치 파일 {BENCH} · 안전 미확인"),
        "확인됨|벤치 desk3 · 장비 psu1 · 끝점 output · 채널 1 · 역할 main · 엔진이 기록부 항목을 지움".into(),
        "실패|벤치 desk3 · 장비 psu1 · 끝점 output · 채널 2 · 역할 aux".into(),
    ];
    assert_eq!(
        rows(visual, &panel),
        [&answered[..], &ENERGIZED.map(String::from)[..]].concat()
    );
    let read_after = [
        ledger_channel("desk3", "psu1", "2", "aux"),
        ledger_channel("lab2", "psu9", "1", "main"),
    ];
    station.update(visual, |s, cx| {
        s.note_ledger(LedgerReading::Read(Arc::from(read_after.clone())), cx)
    });
    assert_eq!(
        rows(visual, &panel),
        [
            &answered[..],
            &[
                String::from(ENERGIZED[1]),
                "통전 가능성 남음|벤치 lab2 · 장비 psu9 · 끝점 output · 채널 1 · 역할 main".into()
            ][..]
        ]
        .concat()
    );
    activate(visual, &panel, &read_after[1]);
    assert_eq!(
        asked_for.borrow().last(),
        Some(&LedgerSafe {
            bench: "lab2".into()
        })
    );
}

/// FX-SAFE fix F1. Catches an answer that names none, or not all, of the channels asked for
/// shown as `안전(확인됨)` because its `all_confirmed` is true, or with those channels left
/// unsaid: each is `알 수 없음` with why, after the channels the engine named.
#[gpui::test]
fn channels_asked_for_that_the_answer_does_not_name_are_unknown_and_nothing_is_confirmed(
    cx: &mut TestAppContext,
) {
    let Opened {
        station,
        port,
        panel,
        visual,
        ..
    } = opened(cx, "bench-ledger-unmatched");
    let unnamed = |channel: &str, role: &str| {
        format!(
            "알 수 없음|벤치 desk3 · 장비 psu1 · 끝점 output · 채널 {channel} · 역할 {role} · 쓸 수 없음(엔진의 답에 이 채널의 결과 없음)"
        )
    };
    let none = RecoveryReport {
        all_confirmed: true,
        channels: vec![],
        buses: vec![],
        faults: vec![],
    };
    let mut first = answer();
    first.all_confirmed = true;
    first.channels.truncate(1);
    for (report, lines) in [
        (none, vec![unnamed("1", "main"), unnamed("2", "aux")]),
        (
            first,
            vec![
                "확인됨|벤치 desk3 · 장비 psu1 · 끝점 output · 채널 1 · 역할 main · 엔진이 기록부 항목을 지움".into(),
                unnamed("2", "aux"),
            ],
        ),
    ] {
        station
            .update(visual, |s, cx| {
                s.request_bench(BenchRequest::Recover(asked()), cx)
            })
            .unwrap();
        let Some(BenchCall::Recover(_, reply)) = port.next_call() else {
            panic!("expected a recovery")
        };
        reply.send(Ok(report)).unwrap();
        assert_eq!(
            rows(visual, &panel),
            [
                &[format!("연결 없이 안전 상태로|벤치 파일 {BENCH} · 안전 미확인")][..],
                &lines[..],
                &ENERGIZED.map(String::from)[..],
            ]
            .concat()
        );
    }
}

/// Catches a lost answer shown as a result (a channel confirmed or failed with no answer) or
/// as nothing: each channel asked for is `알 수 없음` with the loss, and the ledger, read
/// again, still holds both.
#[gpui::test]
fn a_lost_answer_leaves_every_channel_unknown_and_the_ledger_as_it_is(cx: &mut TestAppContext) {
    let Opened {
        station,
        port,
        panel,
        visual,
        ..
    } = opened(cx, "bench-ledger-lost");
    station
        .update(visual, |s, cx| {
            s.request_bench(BenchRequest::Recover(asked()), cx)
        })
        .unwrap();
    let Some(BenchCall::Recover(_, reply)) = port.next_call() else {
        panic!("expected a recovery")
    };
    reply
        .send(Err(ClientError::Ended(hbs_station::EngineEnd::Unknown)))
        .unwrap();
    let lost = rows(visual, &panel);
    assert!(
        lost[0].starts_with(&format!(
            "연결 없이 안전 상태로|벤치 파일 {BENCH} · 알 수 없음 · 응답을 잃음: "
        )),
        "{lost:?}"
    );
    for (row, channel) in lost[1..3]
        .iter()
        .zip(["채널 1 · 역할 main", "채널 2 · 역할 aux"])
    {
        assert!(
            row.starts_with("알 수 없음|벤치 desk3 · 장비 psu1 · 끝점 output · ")
                && row.contains(channel)
                && row.contains("응답을 잃음: "),
            "{row}"
        );
    }
    assert_eq!(&lost[3..], ENERGIZED);
    assert!(port.next_call().is_none());
}
