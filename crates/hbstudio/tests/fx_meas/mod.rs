//! Package FX-MEAS2 (judgment 99, GEN-R-17 screen; FX-MEAS request 1): the palette reaches the
//! results panel's export of the selected record's line report, off with its button's reason,
//! and writes the bytes of `hbs export --format csv-lines` to the file chosen in the system path
//! window. The panel's own share is tested in `hbs_view_results`, the model's in `hbs_runs`.

use gpui::TestAppContext;

use crate::scenario::{palette_query, run_title, start_scenario};
use crate::support::{AppHarness, ScratchApp};

/// The palette row of the line export in a Korean window.
const TITLE: &str = "결과: 선택한 기록을 줄 단위 CSV로 내보내기";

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

/// Acceptance 1 (the palette): without a record the row is off with `쓸 수 없음(고른 기록 없음)`;
/// with the record `rails` (version 3) open it is on, and running it opens the system path
/// window beside the run folders and writes the hand line report of `hbs export --format
/// csv-lines` to the chosen file. Catches: a line export the palette cannot reach (before
/// FX-MEAS2), a row whose reason is not its button's, a palette export of other bytes (the CSV
/// of version 2).
#[gpui::test]
fn the_palette_exports_the_selected_record_as_its_line_csv(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("fx-meas2-line-export");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    let mut h = start_scenario(cx, &scratch, None);
    assert_eq!(
        reason(&mut h, TITLE).as_deref(),
        Some("쓸 수 없음(고른 기록 없음)")
    );
    let runs = scratch.project_root().join(".hbstudio").join("runs");
    let folder = runs.join("20260101T000000Z-00000001");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("run.jsonl"), hbs_runs::fixtures::RAILS_RECORD).unwrap();
    std::fs::create_dir_all(runs.join("inputs")).unwrap();
    std::fs::write(
        runs.join("inputs")
            .join(hbs_runs::fixtures::RAILS_INPUT_NAME),
        hbs_runs::fixtures::RAILS_INPUT,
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
    assert_eq!(reason(&mut h, TITLE), None);
    run_title(&mut h, TITLE);
    h.settle();
    assert!(h.cx.did_prompt_for_new_path(), "no system path window");
    let target = scratch.project_root().join("줄 단위 기록.csv");
    let chosen = target.clone();
    // This folder has no project file: the window offers the folder of the run folders.
    let offered = runs.clone();
    h.cx.simulate_new_path_selection(move |directory| {
        assert_eq!(directory, offered.as_path());
        Some(chosen)
    });
    h.settle();
    assert_eq!(
        std::fs::read(&target).unwrap_or_default(),
        hbs_runs::fixtures::rails_lines().into_bytes()
    );
    drop(h);
    scratch.finish();
}

/// The row's English title and reason in an English window. Catches: a row in one language.
#[gpui::test]
fn the_line_export_row_is_in_the_windows_language(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("fx-meas2-line-export-en");
    scratch.write(&scratch.settings_file(), b"language = 'en'\n");
    let mut h = start_scenario(cx, &scratch, None);
    assert_eq!(
        reason(&mut h, "Results: Export selected record as line CSV").as_deref(),
        Some("Unavailable (no record selected)")
    );
    drop(h);
    scratch.finish();
}
