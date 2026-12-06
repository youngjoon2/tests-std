//! Package FX-WIZ2 (FR judgment 96 on the FX-WIZ request 3): the palette's bench rows, the bench
//! panel's buttons and the bench page's buttons give one reason for a bench state, the one of
//! `hbs_view_bench::BenchAction::unavailable`. Through the assembly, windowless, the station's
//! snapshot published by hand (no device, no port, no process).

use std::collections::BTreeSet;
use std::sync::Arc;

use gpui::TestAppContext;
use hbs_station::{BenchOperation, BenchSnapshot, DeviceIdentity};
use hbs_ui::UiLanguage;
use hbs_view_bench::BenchAction;

use super::{BENCH_MORE, bench_project, click, is_drawn, observation};
use crate::scenario::palette_query;
use crate::support::AppHarness;

/// The palette command and the corresponding control in the Bench panel.
enum Control {
    Button(&'static str),
    More(&'static str),
    SafetyReason,
}

const ROWS: [(&str, BenchAction, Control); 9] = [
    (
        "벤치: 벤치 설정",
        BenchAction::Setup,
        Control::More("벤치 설정…"),
    ),
    (
        "벤치: 탐색",
        BenchAction::Discover,
        Control::Button("bench-discover"),
    ),
    (
        "벤치: 사전 점검 시작",
        BenchAction::Preflight,
        Control::More("사전 점검 시작"),
    ),
    (
        "벤치: 연결",
        BenchAction::Connect,
        Control::Button("bench-connect"),
    ),
    ("벤치: 무장", BenchAction::Arm, Control::Button("bench-arm")),
    (
        "벤치: 무장 유지",
        BenchAction::Keep,
        Control::More("무장 유지"),
    ),
    (
        "벤치: 안전 상태로",
        BenchAction::MakeSafe,
        Control::SafetyReason,
    ),
    (
        "벤치: 무인 실행 허가",
        BenchAction::IssuePermit,
        Control::More("무인 실행 허가"),
    ),
    (
        "벤치: 연결 닫기",
        BenchAction::Close,
        Control::More("연결 닫기"),
    ),
];

/// The bench page's buttons and the panel's action each asks for.
const PAGE: [(&str, BenchAction); 3] = [
    ("bench-page-discover", BenchAction::Discover),
    ("bench-page-identify", BenchAction::Preflight),
    ("bench-page-connect", BenchAction::Connect),
];

/// The reason of the palette's row `title`; `None` for an enabled row.
fn palette_reason(h: &mut AppHarness, title: &str) -> Option<String> {
    let picker = palette_query(h, title);
    let found = h.read(|_, cx| {
        picker
            .read(cx)
            .items()
            .iter()
            .find(|item| item.label.as_ref() == title)
            .map(|item| item.disabled_reason.as_ref().map(|r| r.to_string()))
    });
    h.main_window().key("escape");
    h.settle();
    match found {
        Some(reason) => reason,
        None => panic!("no palette row {title}"),
    }
}

/// What makes a bench state of the test from the snapshot the station starts with.
type Make<'a> = dyn Fn(&mut BenchSnapshot) + 'a;

/// `쓸 수 없음(<reason>)` of `action` in `bench`'s state, as the bench panel words it.
fn panel_words(action: BenchAction, bench: &BenchSnapshot) -> Option<String> {
    action.unavailable(bench).map(|reason| {
        let reason = reason.text(UiLanguage::Korean);
        format!("쓸 수 없음({reason})")
    })
}

/// For a bench disconnected, waiting for a reply, in an unknown state, connected, connected
/// while making safe, and disconnected with an energization ledger that could not be read:
/// every palette row's reason is `BenchAction::unavailable`'s for its action, and the panel's
/// and the page's off buttons say the same words. Catches a reason the palette works out apart
/// from the panel's (FX-WIZ's `bench_reason`): a reason worded or judged there differently from
/// the panel's function shows a different row here. The states cover each of the function's
/// reasons; that of `안전 상태로` for the unread ledger is the station's one judgment with the
/// store's words (FX-SAFE3 fix F1), not `연결 안 됨`.
#[gpui::test]
fn the_palette_the_panel_and_the_page_give_the_bench_panels_one_reason(cx: &mut TestAppContext) {
    let (scratch, mut h, _peer) = bench_project(cx, "fx-wiz2-reasons");
    crate::start::open(&mut h, &scratch.project_path("settings.bench.toml"));
    h.settle();
    let station = h.read(|a, _| a.models().station().unwrap().clone());
    let base = h.read(|_, cx| (*station.read(cx).snapshot()).clone());
    let connected = |bench: &mut BenchSnapshot| {
        bench.connection = Some(41);
        bench.observation = Some(Arc::new(observation(41, DeviceIdentity::Matched)));
    };
    let states: [(&str, &Make<'_>); 6] = [
        ("disconnected", &|_: &mut BenchSnapshot| {}),
        ("waiting", &|bench: &mut BenchSnapshot| {
            bench.pending = Some(BenchOperation::Preflight)
        }),
        ("unknown", &|bench: &mut BenchSnapshot| bench.stale = true),
        ("connected", &connected),
        ("making safe", &|bench: &mut BenchSnapshot| {
            connected(bench);
            bench.pending = Some(BenchOperation::MakeSafe);
        }),
        ("ledger unread", &|bench: &mut BenchSnapshot| {
            bench.ledger = Some(hbs_station::LedgerReading::Failed(Arc::new(
                hbs_schema::human_text!("EXAMPLE", "예시"),
            )))
        }),
    ];
    let mut reasons = BTreeSet::new();
    for (state, make) in states {
        let mut snapshot = base.clone();
        make(&mut snapshot.bench);
        station.update(&mut h.cx, |s, cx| {
            hbs_station::fixtures::publish(s, snapshot.clone(), cx)
        });
        h.settle();
        // The state published is the station's still: every surface reads this one.
        let bench = h.read(|_, cx| station.read(cx).snapshot().bench.clone());
        assert_eq!(
            (bench.connection, bench.pending.is_some(), bench.stale),
            (
                snapshot.bench.connection,
                snapshot.bench.pending.is_some(),
                snapshot.bench.stale
            ),
            "{state}"
        );
        for (title, action, button) in ROWS {
            let words = panel_words(action, &bench);
            assert_eq!(
                palette_reason(&mut h, title),
                words,
                "{state}: palette {title}"
            );
            let Some(words) = words else {
                continue;
            };
            reasons.insert(words.clone());
            let selector = match button {
                Control::Button(id) => format!("{id}-unavailable:{words}"),
                Control::SafetyReason => hbs_ui::text_selector(&format!("안전 상태로 · {words}")),
                Control::More(title) => {
                    click(&mut h, BENCH_MORE);
                    let selector = format!("menu-note:{title}:{words}");
                    assert!(
                        is_drawn(&mut h, &selector),
                        "{state}: Bench menu {selector}"
                    );
                    h.main_window().key("escape");
                    h.settle();
                    continue;
                }
            };
            assert!(is_drawn(&mut h, &selector), "{state}: panel {selector}");
        }
        for (id, action) in PAGE {
            if let Some(words) = panel_words(action, &bench) {
                let selector = format!("{id}-unavailable:{words}");
                assert!(is_drawn(&mut h, &selector), "{state}: page {selector}");
            }
        }
    }
    // Every reason the panel's function gives was met in some state.
    assert_eq!(
        reasons,
        BTreeSet::from(
            [
                "벤치 요청의 응답을 기다리는 중",
                "현재 벤치 상태를 확인할 수 없음",
                "벤치가 연결되어 있음",
                "연결 안 됨",
                "현재 벤치 상태에서는 할 수 없음",
                "엔진 응답 대기",
                "통전 기록부를 읽지 못함: 예시",
            ]
            .map(|reason| format!("쓸 수 없음({reason})"))
        )
    );
    drop(h);
    scratch.finish();
}
