//! FX-SAFE (FR judgment 96, FR-GAP-12; `hbs_view_bench.md` "연결 없이 안전 상태로"): the
//! ledger's rows are the action that makes their bench safe without a connection, and the
//! engine's answer is shown as it came while the ledger is read again for what is left.
use super::*;
use hbs_station::{
    BenchRequest, ClientError, LedgerChannel, RecoveredChannel, RecoveryReport, RecoveryRequest,
    fixtures::{BenchBarrier, BenchCall, attach_bench},
};
use std::{cell::RefCell, rc::Rc};

const LEDGER: &[u8] = include_bytes!("../../../../fixtures/s9/safe/energize.json");
const AFTER: &[u8] = include_bytes!("../../../../fixtures/s9/safe/energize-after.json");
const BENCH: &str = "C:\\EXAMPLE\\project\\benches\\desk3.bench.toml";
const ENERGIZED: [&str; 2] = [
    "통전 가능성 남음|벤치 desk3 · 장비 psu1 · 끝점 output · 채널 1 · 역할 main",
    "통전 가능성 남음|벤치 desk3 · 장비 psu1 · 끝점 output · 채널 2 · 역할 aux",
];

fn asked() -> RecoveryRequest {
    let channel = |channel: &str, role: &str| LedgerChannel {
        bench: "desk3".into(),
        device: "psu1".into(),
        endpoint: "output".into(),
        channel: channel.into(),
        role: role.into(),
    };
    RecoveryRequest {
        bench: Arc::from(BENCH),
        asked: Arc::from([channel("1", "main"), channel("2", "aux")]),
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
    ledger: std::path::PathBuf,
    panel: Entity<BenchPanel>,
    visual: &'a mut VisualTestContext,
}

/// A panel over a station with a hand-driven engine and the two-channel hand ledger.
fn opened<'a>(cx: &'a mut TestAppContext, name: &str) -> Opened<'a> {
    let folder = hbs_testkit::scratch_dir(name);
    let ledger = folder.join("energize.json");
    std::fs::write(&ledger, LEDGER).unwrap();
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
        ledger,
        panel,
        visual,
    }
}

/// Catches a ledger row that does nothing when activated, names another bench or sends a
/// request itself; an answer whose words are not the engine's (a failed channel shown as
/// confirmed, a cleared entry not said); and a ledger counted down from the answer instead of
/// read again. The stand-in engine here clears the confirmed entry from the file before it
/// answers, as the engine does; only that read can drop its row.
#[gpui::test]
fn a_ledger_row_asks_for_its_bench_and_the_answer_is_shown_and_the_ledger_read_again(
    cx: &mut TestAppContext,
) {
    let Opened {
        station,
        port,
        ledger,
        panel,
        visual,
    } = opened(cx, "bench-ledger-safe");
    assert_eq!(rows(visual, &panel), ENERGIZED);
    let asked_for = Rc::new(RefCell::new(Vec::new()));
    let sink = asked_for.clone();
    visual.update(|_, cx| {
        cx.subscribe(&panel, move |_, event: &LedgerSafe, _| {
            sink.borrow_mut().push(event.clone())
        })
        .detach()
    });
    let tree = visual.update(|_, cx| panel.read(cx).tree.clone());
    let id = visual.update(|_, cx| crate::rows::energize_id(&panel.read(cx).ledger[1]));
    visual.update(|w, cx| {
        tree.update(cx, |t, cx| t.select(&id, cx)).unwrap();
        w.focus(&tree.focus_handle(cx), cx);
    });
    visual.simulate_keystrokes("enter");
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
    std::fs::write(&ledger, AFTER).unwrap();
    reply.send(Ok(answer())).unwrap();
    assert_eq!(
        rows(visual, &panel),
        [
            format!("연결 없이 안전 상태로|벤치 파일 {BENCH} · 안전 미확인"),
            "확인됨|벤치 desk3 · 장비 psu1 · 끝점 output · 채널 1 · 역할 main · 엔진이 기록부 항목을 지움".into(),
            "실패|벤치 desk3 · 장비 psu1 · 끝점 output · 채널 2 · 역할 aux".into(),
            ENERGIZED[1].into(),
        ]
    );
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
