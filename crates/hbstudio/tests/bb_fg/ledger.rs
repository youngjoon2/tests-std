//! BB-X-4 (FR judgment 「BB-X」; `hbstudio.md` "연결 없이 안전 상태로", the reads): reads of
//! this PC's energization ledger that end late never take away what a later read found. The
//! ledger is the scratch app's machine store (never the product's); nothing here starts an
//! engine or opens a device.

use crate::support::{AppHarness, ScratchApp};
use gpui::TestAppContext;
use hbs_shell::ShellOverlay;
use hbs_station::{LedgerChannel, LedgerReading, Station};
use std::sync::Arc;

const LEDGER: &[u8] = include_bytes!("../../../../fixtures/s9/safe/energize.json");
const PROMPT: &str = "hbstudio.bench.left-energized";
const CHANNEL_1: &str = "벤치 desk3 · 장비 psu1 · 끝점 output · 채널 1 · 역할 main";
const CHANNEL_2: &str = "벤치 desk3 · 장비 psu1 · 끝점 output · 채널 2 · 역할 aux";
/// The status bar's safety button (`hbs_shell`'s fixed first item).
const SAFE: &str = "shell-safe-first";

/// A scratch app in Korean whose machine store is `station` under its folder, with the ledger
/// [`LEDGER`] when `ledger` is set (an absent ledger file is an empty ledger).
fn scratch(name: &str, ledger: bool) -> (ScratchApp, hbstudio::AppInputs) {
    let scratch = ScratchApp::new(name);
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    let inputs = crate::support::engine::install(&scratch);
    if ledger {
        scratch.write(&scratch.root().join("station/energize.json"), LEDGER);
    }
    (scratch, inputs)
}

/// The two channels of [`LEDGER`], as a read gives them.
fn found() -> LedgerReading {
    let channel = |channel: &str, role: &str| LedgerChannel {
        bench: "desk3".into(),
        device: "psu1".into(),
        endpoint: "output".into(),
        channel: channel.into(),
        role: role.into(),
    };
    LedgerReading::Read(Arc::from([channel("1", "main"), channel("2", "aux")]))
}

fn station(h: &AppHarness) -> gpui::Entity<Station> {
    h.read(|a, _| a.models().station().unwrap().clone())
}

/// The channels of the station's last ledger read as `<bench> <channel>`, whether "안전
/// 상태로" goes without a connection, and whether the bench panel's [안전 상태로] is on.
fn ledger(h: &AppHarness) -> (Vec<String>, bool, bool) {
    h.read(|a, cx| {
        let bench = a
            .models()
            .station()
            .unwrap()
            .read(cx)
            .snapshot()
            .bench
            .clone();
        (
            bench
                .ledger_channels()
                .iter()
                .map(|c| format!("{} {}", c.bench, c.channel))
                .collect(),
            bench.recovery_available(),
            hbs_view_bench::BenchAction::MakeSafe.enabled(&bench),
        )
    })
}

fn overlay(h: &AppHarness) -> Option<String> {
    h.read(|a, cx| match a.shell().unwrap().read(cx).overlay() {
        Some(ShellOverlay::Prompt { id }) => Some(id.as_str().to_owned()),
        Some(_) => Some("other".into()),
        None => None,
    })
}

fn notices(h: &AppHarness) -> Vec<String> {
    h.read(|a, _| {
        a.notices()
            .notices()
            .map(|(n, _)| n.text.to_string())
            .collect()
    })
}

/// Whether the main window, drawn once more, has `selector`.
fn drawn(h: &mut AppHarness, selector: &'static str) -> bool {
    let mut main = h.main_window();
    main.draw();
    main.cx.debug_bounds(selector).is_some()
}

/// The start notice of the two channels with the way without a connection (FX-SAFE R1).
fn start_notice() -> String {
    format!(
        "통전 가능성 남음 · {CHANNEL_1}; {CHANNEL_2} · [안전 상태로]로 벤치를 연결하지 않고 저장된 안전 계획을 보내거나 장비를 직접 확인하세요"
    )
}

/// Catches the start's read and the bench panel's first read that, ending after a later read
/// found channels, take them away (BB-X-4): with an empty ledger file both reads have begun when
/// the main window opens and wait for the background; a read that began after them (made with
/// the station's public surface, as the two readers make theirs) finds the two channels of
/// `desk3` and is given first; then both reads end with the empty ledger. The station keeps
/// the later read: the status bar draws [안전 상태로], it goes without a connection, the bench
/// panel's [안전 상태로] is on, and the start's notice and prompt name the two channels. Before
/// BB-FG the reads that ended last were the ones kept: no channel, no button.
#[gpui::test]
fn the_start_and_panel_reads_that_end_after_a_later_read_leave_its_channels(
    cx: &mut TestAppContext,
) {
    let (scratch, inputs) = scratch("bb-fg-ledger-late", false);
    let mut h = AppHarness::start(cx, inputs).unwrap();
    while h.read(|a, _| a.main_window()).is_none() {
        assert!(h.cx.executor().tick(), "the main window did not open");
    }
    assert!(h.read(|a, _| a.bench_panel()).is_some());
    let station = station(&h);
    let later = station
        .update(&mut h.cx, |s, cx| s.begin_ledger_read(cx))
        .unwrap();
    assert!(station.update(&mut h.cx, |s, cx| s.note_ledger_read(later, found(), cx)));
    h.settle();
    assert_eq!(
        ledger(&h),
        (vec!["desk3 1".to_owned(), "desk3 2".to_owned()], true, true)
    );
    assert!(drawn(&mut h, SAFE), "no [안전 상태로] in the status bar");
    assert_eq!(overlay(&h).as_deref(), Some(PROMPT));
    assert!(notices(&h).contains(&start_notice()), "{:?}", notices(&h));
    drop(h);
    scratch.finish();
}

/// Catches the other order: a read that began before the start's read and the bench panel's
/// first read (made with the station's public surface before the main window opened) and found
/// an empty ledger ends after both found the two channels of `desk3`. The station refuses it:
/// the channels, the status bar's [안전 상태로] and "안전 상태로" without a connection stay.
#[gpui::test]
fn an_earlier_read_that_ends_after_the_start_and_panel_reads_changes_nothing(
    cx: &mut TestAppContext,
) {
    let (scratch, inputs) = scratch("bb-fg-ledger-early", true);
    let mut h = AppHarness::start(cx, inputs).unwrap();
    let station = station(&h);
    let earlier = station
        .update(&mut h.cx, |s, cx| s.begin_ledger_read(cx))
        .unwrap();
    h.settle();
    let both = (vec!["desk3 1".to_owned(), "desk3 2".to_owned()], true, true);
    assert_eq!(ledger(&h), both);
    assert_eq!(overlay(&h).as_deref(), Some(PROMPT));
    assert!(!station.update(&mut h.cx, |s, cx| {
        s.note_ledger_read(earlier, LedgerReading::Read(Arc::from([])), cx)
    }));
    h.settle();
    assert_eq!(ledger(&h), both);
    assert!(
        drawn(&mut h, SAFE),
        "the [안전 상태로] of the status bar went away"
    );
    drop(h);
    scratch.finish();
}
