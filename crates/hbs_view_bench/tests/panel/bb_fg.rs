//! BB-X-4 (judgment 「BB-X」; `hbs_view_bench.md` "한 읽기"): the panel's own read of the
//! energization ledger takes its number from the station when it begins. When it ends after a
//! read that began later was given (the assembly's), the station keeps the later read, and so
//! do the panel's `통전 가능성 남음` rows, its ledger line and its [안전 상태로].
use super::*;
use hbs_station::{LedgerChannel, LedgerReading};

const LEDGER: &[u8] = include_bytes!("../../../../fixtures/s9/safe/energize.json");
const ENERGIZED: [&str; 2] = [
    "통전 가능성 남음|벤치 desk3 · 장비 psu1 · 끝점 output · 채널 1 · 역할 main",
    "통전 가능성 남음|벤치 desk3 · 장비 psu1 · 끝점 output · 채널 2 · 역할 aux",
];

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

/// What the panel shows of the ledger after the pending work: its painted rows as
/// `<label>|<detail>`, its ledger line and the label of its [안전 상태로].
fn shown(
    visual: &mut VisualTestContext,
    panel: &Entity<BenchPanel>,
) -> (Vec<String>, String, String) {
    visual.run_until_parked();
    visual.update(|w, cx| {
        w.draw(cx).clear(cx);
        let p = panel.read(cx);
        let rows = p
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
            .collect();
        (
            rows,
            p.ledger_line(hbs_ui::UiLanguage::Korean),
            p.safe_label.to_string(),
        )
    })
}

/// A panel over a station without an engine, whose store folder holds `ledger` (none: no
/// file, an empty ledger). The panel's first read has begun and has not ended.
fn panel_over<'a>(
    cx: &'a mut TestAppContext,
    name: &str,
    station: &Entity<Station>,
    ledger: Option<&[u8]>,
) -> (Entity<BenchPanel>, &'a mut VisualTestContext) {
    let folder = hbs_testkit::scratch_dir(name);
    if let Some(bytes) = ledger {
        std::fs::write(folder.join("energize.json"), bytes).unwrap();
    }
    let root = hbs_workspace::StoreRoot::new(folder).unwrap();
    let model = station.clone();
    cx.add_window_view(|w, cx| {
        let look = cx.new(|cx| UiAppearance::defaults(w, cx));
        look.update(cx, |a, cx| a.set_language(hbs_ui::UiLanguage::Korean, cx));
        BenchPanel::new(model, Some(Ok(root)), look, 0, cx)
    })
}

/// Catches a panel whose own read, ending after a later read was given, takes the channels
/// away (BB-X-4): the panel's [통전 기록부 다시 읽기] of an empty ledger has begun (`찾는 중`); a
/// read that began after it (as the assembly's does, through the station) finds the two
/// channels and is given first; then the panel's read ends. The rows, the line `마지막 조회
/// 2채널` and an enabled [안전 상태로] stay. Before BB-FG the late read cleared the station's
/// ledger and the panel showed its own read: no row, `마지막 조회 0채널`, [안전 상태로] off.
#[gpui::test]
fn the_panels_read_that_ends_after_a_later_read_changes_nothing(cx: &mut TestAppContext) {
    let station = cx.new(|cx| Station::new(None, cx));
    let (panel, visual) = panel_over(cx, "bb-fg-panel-late", &station, None);
    let (rows, ..) = shown(visual, &panel);
    assert!(rows.is_empty(), "{rows:?}");
    visual.update(|_, cx| panel.update(cx, |p, cx| p.read_ledger(cx)));
    assert_eq!(
        visual.update(|_, cx| panel.read(cx).ledger_line(hbs_ui::UiLanguage::Korean)),
        "통전 기록부 · 찾는 중"
    );
    let later = station
        .update(visual, |s, cx| s.begin_ledger_read(cx))
        .unwrap();
    assert!(station.update(visual, |s, cx| s.note_ledger_read(later, found(), cx)));
    let (rows, line, safe) = shown(visual, &panel);
    assert_eq!(rows, ENERGIZED);
    assert_eq!(line, "통전 기록부 · 마지막 조회 2채널");
    assert_eq!(safe, "안전 상태로");
    assert_eq!(
        station.read_with(visual, |s, _| s.snapshot().bench.ledger.clone()),
        Some(found())
    );
}

/// Catches the other order: a read that began before the panel's (as the assembly's start read
/// can) and found an empty ledger ends after the panel's read found the two channels. The
/// station refuses it, and the rows, the line and [안전 상태로] stay those of the panel's read;
/// a press of [통전 기록부 다시 읽기] after it is taken again as usual.
#[gpui::test]
fn an_earlier_read_that_ends_after_the_panels_read_changes_nothing(cx: &mut TestAppContext) {
    let station = cx.new(|cx| Station::new(None, cx));
    let earlier = station.update(cx, |s, cx| s.begin_ledger_read(cx)).unwrap();
    let (panel, visual) = panel_over(cx, "bb-fg-panel-early", &station, Some(LEDGER));
    let (rows, line, _) = shown(visual, &panel);
    assert_eq!(rows, ENERGIZED);
    assert_eq!(line, "통전 기록부 · 마지막 조회 2채널");
    assert!(!station.update(visual, |s, cx| {
        s.note_ledger_read(earlier, LedgerReading::Read(Arc::from([])), cx)
    }));
    let (rows, line, safe) = shown(visual, &panel);
    assert_eq!(rows, ENERGIZED);
    assert_eq!(line, "통전 기록부 · 마지막 조회 2채널");
    assert_eq!(safe, "안전 상태로");
    visual.update(|_, cx| panel.update(cx, |p, cx| p.read_ledger(cx)));
    let (rows, ..) = shown(visual, &panel);
    assert_eq!(rows, ENERGIZED);
}
