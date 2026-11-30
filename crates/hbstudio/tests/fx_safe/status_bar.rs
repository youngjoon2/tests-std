//! Package FX-SAFE2 (the FX-DOC2 finding, FX-SAFE goal 2; `hbstudio.md` "연결 없이 안전 상태로"):
//! the status bar's [안전 상태로] without a bench connection. While the station's last ledger
//! read holds channels the button is drawn, its look and reason are the bench panel's and
//! Ctrl+Shift+F12's (`safety_request_unavailable_in`, which without a connection is
//! `recovery_unavailable`'s), and a press goes on FX-SAFE's way (`bench.recover`). Without
//! channels and without a connection it is not drawn.

use super::{
    ANSWERED, CHANNEL_1, CHANNEL_2, LEDGER, PROMPT, States, check_journal, ledger, notices,
    open_project, overlay, scratch, supervisor,
};
use crate::support::{AppHarness, ScratchApp};
use gpui::{Modifiers, TestAppContext};
use hbs_station::{
    BenchOperation, ChannelOutcome, Known, RecoveredChannel, RecoveryAnswer, RecoveryReport,
    SessionEnd,
    fixtures::{BenchBarrier, BenchCall, attach_bench},
};
use std::fs;

/// The status bar's safety button (`hbs_shell`'s fixed first item).
const SAFE: &str = "shell-safe-first";
/// The button drawn off while a recovery waits for the engine, with the reason.
const OFF_AWAITING: &str = "bench-safe-unavailable:쓸 수 없음(엔진 응답 대기)";
/// The button drawn off with the reason a connected bench's `bench.safe` gives without one.
const OFF_DISCONNECTED: &str = "bench-safe-unavailable:쓸 수 없음(연결 안 됨)";

/// Whether the main window, drawn once more, has `selector`.
fn drawn(h: &mut AppHarness, selector: &'static str) -> bool {
    let mut main = h.main_window();
    main.draw();
    main.cx.debug_bounds(selector).is_some()
}

/// Draws the main window and presses the status bar's [안전 상태로] where it was drawn.
fn click_safe(h: &mut AppHarness) {
    let mut main = h.main_window();
    main.draw();
    let button = main
        .cx
        .debug_bounds(SAFE)
        .expect("the status bar draws no [안전 상태로]");
    main.cx.simulate_click(button.center(), Modifiers::none());
}

/// Catches a status bar that draws [안전 상태로] only for a connection (or an unconfirmed earlier
/// one) while an earlier session left channels in the ledger, and a press of it that needs a
/// connection or goes another way than `hbs safe --bench`'s: with no connection at all the
/// button is drawn at start and after a project opened, drawn enabled, and its press sends the
/// hand transcript's `bench.recover` for the ledger's channels of `desk3`. Before FX-SAFE2 the
/// button was not drawn.
#[gpui::test]
async fn without_a_connection_the_status_bar_makes_the_ledgers_channels_safe(
    cx: &mut TestAppContext,
) {
    if supervisor(
        "fx_safe::status_bar::without_a_connection_the_status_bar_makes_the_ledgers_channels_safe",
    ) {
        return;
    }
    let (scratch, inputs, program) = scratch("fx-safe2-status", ANSWERED);
    cx.executor().allow_parking();
    let mut h = AppHarness::start(cx, inputs).unwrap();
    h.settle();
    assert_eq!(overlay(&h).as_deref(), Some(PROMPT));
    let station = h.read(|a, _| a.models().station().unwrap().clone());
    let snap = station.read_with(&h.cx, |s, _| s.snapshot());
    assert_eq!(
        (snap.bench.connection, snap.bench.window_close_target()),
        (None, None)
    );
    assert_eq!(ledger(&h), ["desk3 1", "desk3 2"]);
    assert!(drawn(&mut h, SAFE), "no button at start");
    crate::scenario::press(&mut h, "escape");
    open_project(&mut h, &scratch);
    crate::scenario::press(&mut h, "escape");
    h.settle();
    assert_eq!(overlay(&h), None);
    assert!(drawn(&mut h, SAFE));
    assert!(!drawn(&mut h, OFF_DISCONNECTED) && !drawn(&mut h, OFF_AWAITING));
    let states = States::watch(&mut h);
    click_safe(&mut h);
    let answer = states.answer(&h).await;
    assert!(matches!(answer, RecoveryAnswer::Answered(_)), "{answer:?}");
    h.settle();
    let bench = scratch.project_path("benches/desk3.bench.toml");
    let recovery = station.read_with(&h.cx, |s, _| s.snapshot().bench.recovery.clone().unwrap());
    assert_eq!(recovery.bench.to_string(), bench.display().to_string());
    assert_eq!(
        recovery
            .asked
            .iter()
            .map(|c| (c.bench.as_str(), c.channel.as_str()))
            .collect::<Vec<_>>(),
        [("desk3", "1"), ("desk3", "2")]
    );
    assert_eq!(
        notices(&h).last().map(String::as_str),
        Some(
            format!(
                "연결 없이 안전 상태로 · 벤치 파일 {} · 안전 미확인; 확인됨 · {CHANNEL_1} · 엔진이 기록부 항목을 지움; 실패 · {CHANNEL_2}",
                bench.display()
            )
            .as_str()
        )
    );
    let snap = station.read_with(&h.cx, |s, _| s.snapshot());
    assert_eq!(
        (snap.bench.connection, &snap.bench.observation),
        (None, &None)
    );
    station
        .update(&mut h.cx, |s, cx| s.end_session(cx))
        .unwrap();
    assert_eq!(states.exit(&h).await, SessionEnd::Exited { code: 0 });
    check_journal(&program, ANSWERED);
    drop(h);
    scratch.finish();
}

/// The engine's answer confirming and clearing both channels of `desk3`.
pub(super) fn cleared() -> RecoveryReport {
    let channel = |channel: &str, role: &str| RecoveredChannel {
        bench: "desk3".into(),
        device: "psu1".into(),
        endpoint: "output".into(),
        channel: channel.into(),
        role: role.into(),
        outcome: Some(Known::Known(ChannelOutcome::Confirmed)),
        settled: true,
        detail: None,
        reason: None,
    };
    RecoveryReport {
        all_confirmed: true,
        channels: vec![channel("1", "main"), channel("2", "aux")],
        buses: vec![],
        faults: vec![],
    }
}

/// Catches a button drawn without channels and without a connection, one that stays after the
/// ledger read again holds none, and one drawn enabled (or with another reason than the bench
/// panel's and Ctrl+Shift+F12's) while a recovery waits for the engine; also a press that sends
/// a second recovery beside it. The engine is a hand barrier (no process): the app starts with
/// an empty ledger and no button, the bench panel's read finds `desk3`'s channels and the
/// button is drawn, its press sends one `bench.recover` and the button is off with
/// `쓸 수 없음(엔진 응답 대기)`, the reason `recovery_unavailable` gives; the engine answers after
/// clearing the file, and the read after the answer takes the button away.
#[gpui::test]
fn without_channels_there_is_no_button_and_while_a_recovery_waits_it_is_off(
    cx: &mut TestAppContext,
) {
    let scratch = ScratchApp::new("fx-safe2-off");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    let inputs = crate::support::engine::install(&scratch);
    let file = scratch.root().join("station/energize.json");
    let mut h = AppHarness::start(cx, inputs).unwrap();
    h.settle();
    assert!(ledger(&h).is_empty());
    assert!(!drawn(&mut h, SAFE), "a button without channels");
    open_project(&mut h, &scratch);
    assert_eq!(overlay(&h), None);
    assert!(!drawn(&mut h, SAFE));
    scratch.write(&file, LEDGER);
    let mut main = h.main_window();
    let shell = h.read(|a, _| a.shell().unwrap());
    main.update(|window, cx| {
        shell.update(cx, |shell, cx| {
            shell.run_command("hbstudio.bench.read_ledger", window, cx)
        })
    })
    .unwrap();
    h.settle();
    assert_eq!(ledger(&h), ["desk3 1", "desk3 2"]);
    assert!(drawn(&mut h, SAFE) && !drawn(&mut h, OFF_AWAITING));
    let station = h.read(|a, _| a.models().station().unwrap().clone());
    let peer = BenchBarrier::default();
    station.update(&mut h.cx, |s, cx| attach_bench(s, 1, peer.clone(), cx));
    h.settle();
    click_safe(&mut h);
    h.settle();
    let Some(BenchCall::Recover(sent, reply)) = peer.next_call() else {
        panic!("the press sent no recovery")
    };
    let bench = scratch.project_path("benches/desk3.bench.toml");
    assert_eq!(sent.bench, bench.display().to_string());
    let b = station.read_with(&h.cx, |s, _| s.snapshot().bench.clone());
    assert_eq!(
        (b.connection, b.pending),
        (None, Some(BenchOperation::Recover))
    );
    // The one judgment: the station's reason, the bench panel's button, the status bar's.
    assert_eq!(
        b.recovery_unavailable(None).map(|t| t.korean),
        Some("엔진 응답 대기".to_owned())
    );
    assert_eq!(
        hbs_view_bench::BenchAction::MakeSafe
            .unavailable(&b)
            .map(|p| p.korean.to_string()),
        Some("엔진 응답 대기".to_owned())
    );
    assert!(drawn(&mut h, SAFE));
    assert!(drawn(&mut h, OFF_AWAITING), "drawn enabled while it waits");
    let off = "안전 상태로 · 쓸 수 없음(엔진 응답 대기)";
    click_safe(&mut h);
    h.settle();
    assert_eq!(notices(&h).last().map(String::as_str), Some(off));
    crate::scenario::press(&mut h, "ctrl-shift-f12");
    h.settle();
    let said = notices(&h);
    assert_eq!(said.iter().filter(|n| *n == off).count(), 2, "{said:?}");
    assert!(peer.next_call().is_none(), "a second recovery was sent");
    fs::remove_file(&file).unwrap();
    assert!(reply.send(Ok(cleared())).is_ok());
    h.settle();
    assert!(ledger(&h).is_empty());
    assert!(!drawn(&mut h, SAFE), "the button stayed");
    drop(h);
    scratch.finish();
}
