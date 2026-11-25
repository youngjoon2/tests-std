//! The palette's rows of the results panel's buttons (FR-GAP-17, FX-UI1b's request 1): each is
//! listed off with the reason its button is drawn off with, and runs what the button runs.

use gpui::TestAppContext;
use hbs_runs::debug::RecordedPosition;

use crate::scenario::{palette_query, run_title, start_scenario};
use crate::support::{AppHarness, ScratchApp};

/// The seven rows, in the panel's order: the deletion, then the walk's six buttons.
const TITLES: [&str; 7] = [
    "결과: 선택한 기록 삭제",
    "결과: 기록 걷기 계속",
    "결과: 기록 걷기 Step Over",
    "결과: 기록 걷기 Step In",
    "결과: 기록 걷기 Step Out",
    "결과: 기록 끝으로",
    "결과: 기록 위치의 원본 줄",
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

/// Catches a results button the palette cannot reach (before FX-UI2d: no row for the deletion,
/// [기록 끝으로] or [원본 줄], and the walk only through the debugger's rows with another reason)
/// and a row whose reason is not its button's. Without a record every row is off with
/// `쓸 수 없음(고른 기록 없음)`; with the stopped run's record open every row is on; after
/// `결과: 기록 끝으로` the walk is off with `쓸 수 없음(기록 끝)` and the source line with its
/// reason; the deletion opens the record's deletion confirmation.
#[gpui::test]
fn the_palette_reaches_the_results_buttons_with_their_reasons(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("fx-ui2d-results-palette");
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
    std::fs::write(folder.join("run.jsonl"), hbs_runs::fixtures::STOPPED_RECORD).unwrap();
    let model = h.read(|a, _| a.models().runs().unwrap().clone());
    model
        .update(&mut h.cx, |r, cx| r.read_history(&runs, cx))
        .unwrap();
    h.settle();
    model
        .update(&mut h.cx, |r, cx| r.open_record(&folder, cx))
        .unwrap();
    h.settle();
    for title in TITLES {
        assert_eq!(reason(&mut h, title), None, "{title}");
    }
    run_title(&mut h, "결과: 기록 끝으로");
    h.settle();
    let results = h.read(|a, _| a.results_view().unwrap());
    let position = h.read(|_, cx| results.read(cx).frame().position.map(|p| p.position));
    assert_eq!(position, Some(RecordedPosition::End));
    for title in &TITLES[1..6] {
        assert_eq!(
            reason(&mut h, title).as_deref(),
            Some("쓸 수 없음(기록 끝)"),
            "{title}"
        );
    }
    assert_eq!(
        reason(&mut h, TITLES[6]).as_deref(),
        Some("쓸 수 없음(고른 기록 위치에 원본 줄 없음)")
    );
    run_title(&mut h, TITLES[0]);
    h.settle();
    let overlay = h.read(|a, cx| a.shell().unwrap().read(cx).overlay());
    assert_eq!(
        overlay,
        Some(hbs_shell::ShellOverlay::Prompt {
            id: "hbstudio.remove-record.1".into()
        })
    );
    drop(h);
    scratch.finish();
}

/// The rows' English titles and reasons in an English window. Catches a row in one language.
#[gpui::test]
fn the_results_rows_are_in_the_windows_language(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("fx-ui2d-results-palette-en");
    scratch.write(&scratch.settings_file(), b"language = 'en'\n");
    let mut h = start_scenario(cx, &scratch, None);
    for title in [
        "Results: Delete selected record",
        "Results: Continue the record walk",
        "Results: Record walk Step Over",
        "Results: Record walk Step In",
        "Results: Record walk Step Out",
        "Results: Go to end of record",
        "Results: Source line of the record position",
    ] {
        assert_eq!(
            reason(&mut h, title).as_deref(),
            Some("Unavailable (No record selected)"),
            "{title}"
        );
    }
    drop(h);
    scratch.finish();
}
