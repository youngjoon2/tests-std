//! Package FX-SAFE3 (FX-SAFE2's requests 1 and 3; `hbstudio.md` "연결 없이 안전 상태로"): the
//! settings window draws [안전 상태로] when the status bar does, with the same look, reason and
//! press; and a ledger that could not be read keeps the button in both windows, off with the
//! station's reason (`recovery_unavailable`'s `통전 기록부를 읽지 못함: <글>`), until a read finds
//! channels (on) or none (gone).

use super::status_bar::cleared;
use super::{
    ANSWERED, CHANNEL_1, CHANNEL_2, LEDGER, PROMPT, States, check_journal, ledger, notices,
    open_project, overlay, panel, scratch, supervisor,
};
use crate::support::{AppHarness, ScratchApp, WindowDriver};
use gpui::{Focusable, Modifiers, TestAppContext};
use hbs_station::{
    BenchObservation, BenchPhase, Known, LedgerReading, RecoveryAnswer, SessionEnd,
    fixtures::{BenchBarrier, BenchCall, attach_bench, publish},
};
use std::{fs, sync::Arc};

/// The status bar's [안전 상태로] (`hbs_shell`'s fixed first item).
const SAFE: &str = "shell-safe-first";
/// The settings window's [안전 상태로]: the label of its button.
const SETTINGS_SAFE: &str = "settings-bench-safe-label";
/// A ledger cut off after its first bytes, written by hand: the store cannot read it.
const BROKEN: &[u8] = b"{\"store_revision\":1,\"intentions\":[";

fn leak(text: String) -> &'static str {
    Box::leak(text.into_boxed_str())
}

/// Whether the main window has `main` and the settings window has `settings`, each drawn once
/// more.
fn both(h: &mut AppHarness, main: &'static str, settings: &'static str) -> [bool; 2] {
    let mut window = h.main_window();
    window.draw();
    let in_main = window.cx.debug_bounds(main).is_some();
    let mut window = h.settings_window();
    window.draw();
    [in_main, window.cx.debug_bounds(settings).is_some()]
}

/// Draws `window` and presses where it drew `selector`.
fn click(mut window: WindowDriver, selector: &'static str) {
    window.draw();
    let at = window
        .cx
        .debug_bounds(selector)
        .unwrap_or_else(|| panic!("nothing drawn at {selector}"));
    window.cx.simulate_click(at.center(), Modifiers::none());
}

/// Opens the settings window from the main window (`ctrl-,`).
fn open_settings(h: &mut AppHarness) {
    h.main_window().draw();
    h.main_window().key("ctrl-,");
    h.settle();
}

/// Shows the bench panel in the main window.
fn show_bench_panel(h: &mut AppHarness) {
    let shell = h.read(|a, _| a.shell().unwrap().clone());
    h.main_window()
        .update(|w, cx| {
            shell.update(cx, |s, cx| {
                s.activate_panel("hbstudio.panel.bench", true, w, cx)
            })
        })
        .unwrap();
    h.settle();
}

/// The reason of the palette's row `title`; `None` for an enabled row.
fn palette_reason(h: &mut AppHarness, title: &str) -> Option<String> {
    let picker = crate::scenario::palette_query(h, title);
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
    found.unwrap_or_else(|| panic!("no palette row {title}"))
}

/// Catches a settings window that draws [안전 상태로] only beside bench state words (a
/// connection, a stale or changed observation, a waiting recovery) while the status bar draws
/// it for the ledger's channels, and a press of it that goes another way than the status bar's:
/// with the ledger's channels, no connection and no state words, the settings window opened
/// after start draws it enabled as the status bar does, and its press sends the hand
/// transcript's `bench.recover` for `desk3`'s channels. Before FX-SAFE3 the settings window
/// drew no button.
#[gpui::test]
async fn the_settings_window_makes_the_ledgers_channels_safe_as_the_status_bar_does(
    cx: &mut TestAppContext,
) {
    if supervisor(
        "fx_safe::settings::the_settings_window_makes_the_ledgers_channels_safe_as_the_status_bar_does",
    ) {
        return;
    }
    let (scratch, inputs, program) = scratch("fx-safe3-settings", ANSWERED);
    cx.executor().allow_parking();
    let mut h = AppHarness::start(cx, inputs).unwrap();
    h.settle();
    assert_eq!(overlay(&h).as_deref(), Some(PROMPT));
    crate::scenario::press(&mut h, "escape");
    open_project(&mut h, &scratch);
    crate::scenario::press(&mut h, "escape");
    h.settle();
    assert_eq!(overlay(&h), None);
    assert_eq!(ledger(&h), ["desk3 1", "desk3 2"]);
    let station = h.read(|a, _| a.models().station().unwrap().clone());
    let b = station.read_with(&h.cx, |s, _| s.snapshot().bench.clone());
    // No state words: nothing the settings window drew its button by before.
    assert_eq!((b.connection, b.window_close_target()), (None, None));
    assert!(!b.stale && !b.selection_changed && b.pending.is_none());
    open_settings(&mut h);
    assert_eq!(both(&mut h, SAFE, SETTINGS_SAFE), [true, true]);
    for reason in ["연결 안 됨", "엔진 응답 대기"] {
        let off = [
            leak(format!("bench-safe-unavailable:쓸 수 없음({reason})")),
            leak(format!(
                "settings-bench-safe-unavailable:쓸 수 없음({reason})"
            )),
        ];
        assert_eq!(both(&mut h, off[0], off[1]), [false, false], "{reason}");
    }
    let states = States::watch(&mut h);
    click(h.settings_window(), SETTINGS_SAFE);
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
    station
        .update(&mut h.cx, |s, cx| s.end_session(cx))
        .unwrap();
    assert_eq!(states.exit(&h).await, SessionEnd::Exited { code: 0 });
    check_journal(&program, ANSWERED);
    drop(h);
    scratch.finish();
}

/// Makes the station hold an open bench connection `7` observed armed, or none.
fn connect(h: &mut AppHarness, connected: bool) {
    let station = h.read(|a, _| a.models().station().unwrap().clone());
    station.update(&mut h.cx, |s, cx| {
        let mut snapshot = (*s.snapshot()).clone();
        snapshot.bench.connection = connected.then_some(7);
        snapshot.bench.observation = connected.then(|| {
            Arc::new(BenchObservation {
                session: 7,
                revision: Some(1),
                idle_time: None,
                closed: false,
                state: Known::Known(BenchPhase::Armed),
                fingerprint: Some("a".repeat(64)),
                devices: vec![],
                channels: vec![],
                permit: None,
                evidence: vec![],
                detail: None,
            })
        });
        publish(s, snapshot, cx);
    });
    h.settle();
}

/// Catches a ledger that could not be read leaving no [안전 상태로] in either window (whether an
/// earlier session left power on is then unknown, said only once in a notice), a button drawn
/// enabled for it or with another reason than the station's (`Disconnected` is what a connected
/// bench's `bench.safe` would say), the bench panel's button or the palette's row saying
/// another reason than the two windows' (fix F1: five places, one judgment), a press of any of
/// the three ways that sends a request, a
/// button that stays off after a read found channels or stays after a read found none, focus
/// left on the settings button once it is gone, and a settings window that does not follow the
/// status bar's other input, a connection. The engine is a hand barrier (no process); the
/// ledger is a broken file in the scratch store, its reason the store's own words for it.
#[gpui::test]
fn an_unread_ledger_keeps_make_safe_off_in_both_windows_until_a_read_finds_channels(
    cx: &mut TestAppContext,
) {
    let scratch = ScratchApp::new("fx-safe3-unread");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    let inputs = crate::support::engine::install(&scratch);
    let store = scratch.root().join("station");
    let file = store.join("energize.json");
    scratch.write(&file, BROKEN);
    let mut h = AppHarness::start(cx, inputs).unwrap();
    h.settle();
    open_project(&mut h, &scratch);
    assert_eq!(overlay(&h), None);
    let station = h.read(|a, _| a.models().station().unwrap().clone());
    let peer = BenchBarrier::default();
    station.update(&mut h.cx, |s, cx| attach_bench(s, 1, peer.clone(), cx));
    h.settle();
    let Err(error) =
        hbs_workspace::energize_channels(&hbs_workspace::StoreRoot::new(store).unwrap())
    else {
        panic!("the store read the broken ledger")
    };
    let read = error.message_in(hbs_schema::language::Language::Korean);
    assert!(read.contains("energize.json"), "{read}");
    let reason = format!("쓸 수 없음(통전 기록부를 읽지 못함: {read})");
    let b = station.read_with(&h.cx, |s, _| s.snapshot().bench.clone());
    assert!(
        matches!(b.ledger, Some(LedgerReading::Failed(_))),
        "{:?}",
        b.ledger
    );
    assert_eq!(b.connection, None);
    // The station's judgment is the reason the two windows draw.
    assert_eq!(
        b.recovery_unavailable(None)
            .map(|t| format!("쓸 수 없음({})", t.korean)),
        Some(reason.clone())
    );
    open_settings(&mut h);
    let off = [
        leak(format!("bench-safe-unavailable:{reason}")),
        leak(format!("settings-bench-safe-unavailable:{reason}")),
    ];
    assert_eq!(both(&mut h, SAFE, SETTINGS_SAFE), [true, true]);
    assert_eq!(both(&mut h, off[0], off[1]), [true, true]);
    // Fix F1: the bench panel's [안전 상태로] and the palette's row say the same one judgment,
    // not `연결 안 됨`.
    assert_eq!(
        hbs_view_bench::BenchAction::MakeSafe
            .unavailable(&b)
            .map(|why| format!("쓸 수 없음({})", why.korean)),
        Some(reason.clone())
    );
    show_bench_panel(&mut h);
    let mut main = h.main_window();
    main.draw();
    let in_panel = leak(hbs_ui::text_selector(&format!("안전 상태로 · {reason}")));
    assert!(main.cx.debug_bounds(in_panel).is_some(), "{in_panel}");
    assert_eq!(
        palette_reason(&mut h, "벤치: 안전 상태로"),
        Some(reason.clone())
    );
    let said = format!("안전 상태로 · {reason} · 요청을 보내지 않음: 장비를 직접 확인하세요");
    click(h.main_window(), SAFE);
    h.settle();
    click(h.settings_window(), SETTINGS_SAFE);
    h.settle();
    crate::scenario::press(&mut h, "ctrl-shift-f12");
    h.settle();
    let all = notices(&h);
    assert_eq!(all.iter().filter(|n| **n == said).count(), 3, "{all:?}");
    assert!(peer.next_call().is_none(), "a press sent a request");
    // A read that finds channels turns it on; the press goes.
    scratch.write(&file, LEDGER);
    panel(&h).update(&mut h.cx, |p, cx| p.read_ledger(cx));
    h.settle();
    assert_eq!(ledger(&h), ["desk3 1", "desk3 2"]);
    assert_eq!(both(&mut h, SAFE, SETTINGS_SAFE), [true, true]);
    assert_eq!(both(&mut h, off[0], off[1]), [false, false]);
    click(h.settings_window(), SETTINGS_SAFE);
    h.settle();
    let Some(BenchCall::Recover(sent, reply)) = peer.next_call() else {
        panic!("the settings window's press sent no recovery")
    };
    let bench = scratch.project_path("benches/desk3.bench.toml");
    assert_eq!(sent.bench, bench.display().to_string());
    let view = h.read(|a, _| a.settings_view().unwrap());
    let search = h.read(|_, cx| view.read(cx).focus_handle(cx));
    // A read that finds none takes it away, and focus on it goes to the search field.
    fs::remove_file(&file).unwrap();
    assert!(reply.send(Ok(cleared())).is_ok());
    h.settle();
    assert!(ledger(&h).is_empty());
    assert_eq!(both(&mut h, SAFE, SETTINGS_SAFE), [false, false]);
    assert!(h.settings_window().is_focused(&search));
    // The status bar's other input: a connected bench draws it in both windows.
    connect(&mut h, true);
    assert_eq!(both(&mut h, SAFE, SETTINGS_SAFE), [true, true]);
    connect(&mut h, false);
    assert_eq!(both(&mut h, SAFE, SETTINGS_SAFE), [false, false]);
    drop(h);
    scratch.finish();
}
