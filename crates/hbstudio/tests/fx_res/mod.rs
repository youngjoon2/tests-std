//! Package FX-RES (judgment 97; FR-UXB-33, FR-UXB-34, FR-UXB-35, FR-GAP-10 (1)): what the
//! assembly adds for the results flow.
//!
//! - The palette reaches the results panel's new buttons (the walk's start and step back, only
//!   failures, the previous and the next failure, the export as JUnit XML or CSV), each off with
//!   its button's reason, and runs what the button runs; the export writes the bytes of
//!   `hbs export` to the file chosen in the system path window, which offers the record's
//!   project or, without one, the folder of the run folders.
//! - [결과 보기] of a finished run brings the results panel forward.
//!
//! The screens' own shares are tested in their crates (`hbs_view_results`, `hbs_view_run`,
//! `hbs_ui`'s tree, `hbs_runs`, `hbs_run_store`).

use gpui::TestAppContext;
use hbs_shell::Region;

use crate::scenario::{palette_query, run_title, start_scenario};
use crate::support::{AppHarness, ScratchApp};

/// FX-RES's seven rows, in the order of the assembly's table.
const TITLES: [&str; 7] = [
    "결과: 기록 처음으로",
    "결과: 기록 걷기 한 걸음 뒤로",
    "결과: 실패만 보기 켜고 끄기",
    "결과: 이전 실패",
    "결과: 다음 실패",
    "결과: 선택한 기록을 JUnit XML로 내보내기",
    "결과: 선택한 기록을 CSV로 내보내기",
];

/// The reason of the palette's row `title`; `None` for an enabled row.
fn reason(h: &mut AppHarness, title: &str) -> Option<String> {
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

/// Catches a results flow the palette cannot reach and a row whose reason is not its button's.
/// Without a record every row is off with `쓸 수 없음(고른 기록 없음)`; with the stopped run's
/// record (version 2) open the walk's two are off at its start with `쓸 수 없음(기록 처음)` and
/// the rest are on; the next failure selects the aborted test, only failures are shown, and the
/// CSV export writes the hand reference of `hbs export` to the chosen file.
#[gpui::test]
fn the_palette_reaches_the_results_flow_with_the_buttons_reasons(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("fx-res-results-palette");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    let mut h = start_scenario(cx, &scratch, None);
    for title in TITLES {
        assert_eq!(
            reason(&mut h, title).as_deref(),
            Some("쓸 수 없음(고른 기록 없음)"),
            "{title}"
        );
    }
    let runs = scratch.project_root().join(".hbstudio").join("runs");
    let folder = runs.join("20260101T000000Z-00000001");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(
        folder.join("run.jsonl"),
        hbs_runs::fixtures::FIRST_STOP_RECORD,
    )
    .unwrap();
    std::fs::create_dir_all(runs.join("inputs")).unwrap();
    std::fs::write(
        runs.join("inputs")
            .join(hbs_runs::fixtures::FIRST_STOP_INPUT_NAME),
        hbs_runs::fixtures::FIRST_STOP_INPUT,
    )
    .unwrap();
    let model = h.read(|a, _| a.models().runs().unwrap().clone());
    model
        .update(&mut h.cx, |r, cx| r.read_history(&runs, cx))
        .unwrap();
    h.settle();
    model
        .update(&mut h.cx, |r, cx| r.open_record(&folder, cx))
        .unwrap();
    h.settle();
    for title in &TITLES[..2] {
        assert_eq!(
            reason(&mut h, title).as_deref(),
            Some("쓸 수 없음(기록 처음)"),
            "{title}"
        );
    }
    for title in &TITLES[2..] {
        assert_eq!(reason(&mut h, title), None, "{title}");
    }
    let results = h.read(|a, _| a.results_view().unwrap());
    // The results panel in front, so that its rows are drawn.
    let shell = h.read(|a, _| a.shell()).unwrap();
    let mut main = h.main_window();
    main.update(|w, cx| {
        shell.update(cx, |s, cx| {
            s.activate_panel(hbstudio::PANEL_RESULTS, false, w, cx)
        })
    })
    .unwrap();
    main.draw();
    run_title(&mut h, "결과: 다음 실패");
    h.settle();
    h.main_window().draw();
    let selected = h.read(|_, cx| {
        results
            .read(cx)
            .frame()
            .visible_rows
            .iter()
            .find(|row| row.selected)
            .and_then(|row| row.label.as_ref().map(|l| l.to_string()))
    });
    assert_eq!(
        selected.as_deref(),
        Some("시뮬레이션 실행 · 중단(정지) · Power on draws nominal current")
    );
    run_title(&mut h, "결과: 실패만 보기 켜고 끄기");
    h.settle();
    assert!(h.read(|_, cx| results.read(cx).frame().failures_only));
    run_title(&mut h, "결과: 선택한 기록을 CSV로 내보내기");
    h.settle();
    assert!(h.cx.did_prompt_for_new_path(), "no system path window");
    let target = scratch.project_root().join("내보낸 기록.csv");
    let chosen = target.clone();
    // This folder has no project file: the record names no project, and the window offers the
    // folder of the run folders.
    let offered = runs.clone();
    h.cx.simulate_new_path_selection(move |directory| {
        assert_eq!(directory, offered.as_path());
        Some(chosen)
    });
    h.settle();
    assert_eq!(
        std::fs::read(&target).unwrap_or_default(),
        hbs_runs::fixtures::export_v3_of_v2(include_str!(
            "../../../../fixtures/s7/stop/first-stop.csv"
        ))
        .into_bytes()
    );
    drop(h);
    scratch.finish();
}

/// The rows' English titles and reasons in an English window. Catches a row in one language.
#[gpui::test]
fn the_results_flow_rows_are_in_the_windows_language(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("fx-res-results-palette-en");
    scratch.write(&scratch.settings_file(), b"language = 'en'\n");
    let mut h = start_scenario(cx, &scratch, None);
    for title in [
        "Results: Go to start of record",
        "Results: Record walk Step Back",
        "Results: Show failures only or all rows",
        "Results: Previous failure row",
        "Results: Next failure row",
        "Results: Export selected record as JUnit XML",
        "Results: Export selected record as CSV",
    ] {
        assert_eq!(
            reason(&mut h, title).as_deref(),
            Some("Unavailable (no record selected)"),
            "{title}"
        );
    }
    drop(h);
    scratch.finish();
}

/// FR-UXB-33: [결과 보기] of a finished run in the run panel brings the results panel forward,
/// which shows that run's record. Catches a request the assembly does not answer.
#[gpui::test]
fn show_results_of_the_run_panel_brings_the_results_forward(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("fx-res-show-results");
    let mut h = AppHarness::start(cx, scratch.inputs_with_packs()).unwrap();
    h.settle();
    let shell = h.read(|a, _| a.shell()).unwrap();
    let mut main = h.main_window();
    main.update(|w, cx| {
        shell.update(cx, |s, cx| {
            s.activate_panel(hbstudio::PANEL_RUN, false, w, cx)
        })
    })
    .unwrap();
    main.draw();
    let active = |h: &mut AppHarness| {
        h.cx.read(|cx| {
            shell.read(cx).state().regions[Region::Bottom.index()]
                .active_panel
                .clone()
        })
    };
    assert_eq!(active(&mut h).as_deref(), Some(hbstudio::PANEL_RUN));
    let panel = h.read(|a, _| a.run_panel()).unwrap();
    panel.update(&mut h.cx, |_, cx| cx.emit(hbs_view_run::ShowResults));
    h.settle();
    assert_eq!(active(&mut h).as_deref(), Some(hbstudio::PANEL_RESULTS));
    scratch.finish();
}
