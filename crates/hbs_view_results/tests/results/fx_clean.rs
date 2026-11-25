//! FX-CLEAN (FR judgment 96 on the FX-UI3 request 1): a judging line an end of the run cut is
//! `미평가(<끝>)` in the results view, in the words of `hbs_cli.md` 7.8. FX-ENG5's hand
//! references `fixtures/s7/ends/cut-lines.run.jsonl` and `stop-then-make-safe.run.jsonl` are
//! put in run folders and opened from disk, in both languages.
use super::fx_ui2e::{all_rows, has, open_record, record_folder};
use super::*;

/// Whether any row says a reason this version does not know.
fn unknown(rows: &[String]) -> bool {
    rows.iter().any(|row| {
        row.contains("이 버전이 모르는 값") || row.contains("Value unknown to this version")
    })
}

/// Acceptance 1, `cut-lines`: the judging line 12 the "make safe" cut is `미평가(안전 상태로)`,
/// the test it cut is `중단(안전 상태로)` and the end has its row. Catches the row of before
/// FX-CLEAN, `미평가(이 버전이 모르는 값 safety_requested)`.
#[gpui::test]
fn the_line_a_make_safe_cut_is_not_evaluated_for_it(cx: &mut TestAppContext) {
    let root = hbs_testkit::scratch_dir("results-cut-lines");
    let folder = record_folder(&root, "00000001", fixtures::CUT_LINES_RECORD);
    for (lang, expected) in [
        (
            hbs_ui::UiLanguage::Korean,
            [
                "시뮬레이션 실행 · 미평가(안전 상태로) · 줄 12",
                "시뮬레이션 실행 · 중단(안전 상태로) · Power on draws nominal current",
                "안전 상태로 · pass.hbt · 줄 11 · 기록 · 1 s · 가상",
            ],
        ),
        (
            hbs_ui::UiLanguage::English,
            [
                "Simulation run · Not evaluated (Make safe) · Line 12",
                "Simulation run · Aborted (Make safe) · Power on draws nominal current",
                "Make safe · pass.hbt · Line 11 · Record · 1 s · Virtual",
            ],
        ),
    ] {
        let (mut v, view, services) = crate::support::open_in(cx, lang);
        open_record(&mut v, &services, &folder);
        let rows = all_rows(&mut v, &view);
        for line in expected {
            assert!(has(&rows, line), "{lang:?} {line}: {rows:#?}");
        }
        assert!(!unknown(&rows), "{lang:?}: {rows:#?}");
    }
    fs::remove_dir_all(root).unwrap_or_else(|e| panic!("{e}"));
}

/// Acceptance 1, `stop-then-make-safe`: the judging line 12 the first stop cut is
/// `미평가(정지)`, the stop stays the cut test's reason, and the later "make safe" in the
/// teardown has its row after the stop's. Catches a line of the stop given the later end's word,
/// and a reason said unknown.
#[gpui::test]
fn the_line_a_stop_cut_keeps_the_stop_when_a_make_safe_comes_after(cx: &mut TestAppContext) {
    let root = hbs_testkit::scratch_dir("results-stop-then-make-safe");
    let folder = record_folder(&root, "00000001", fixtures::STOP_THEN_MAKE_SAFE_RECORD);
    for (lang, [line, cut, stop, end]) in [
        (
            hbs_ui::UiLanguage::Korean,
            [
                "시뮬레이션 실행 · 미평가(정지) · 줄 12",
                "시뮬레이션 실행 · 중단(정지) · Power on draws nominal current",
                "정지 · pass.hbt · 줄 11 · 기록 · 1 s · 가상",
                "안전 상태로 · pass.hbt · 줄 14 · 기록 · 1 s · 가상",
            ],
        ),
        (
            hbs_ui::UiLanguage::English,
            [
                "Simulation run · Not evaluated (Stop) · Line 12",
                "Simulation run · Aborted (Stop) · Power on draws nominal current",
                "Stop · pass.hbt · Line 11 · Record · 1 s · Virtual",
                "Make safe · pass.hbt · Line 14 · Record · 1 s · Virtual",
            ],
        ),
    ] {
        let (mut v, view, services) = crate::support::open_in(cx, lang);
        open_record(&mut v, &services, &folder);
        let rows = all_rows(&mut v, &view);
        let at = |wanted: &str| rows.iter().position(|row| row == wanted);
        for wanted in [line, cut] {
            assert!(at(wanted).is_some(), "{lang:?} {wanted}: {rows:#?}");
        }
        assert!(
            at(stop).is_some() && at(stop) < at(end),
            "{lang:?}: {rows:#?}"
        );
        assert!(!unknown(&rows), "{lang:?}: {rows:#?}");
    }
    fs::remove_dir_all(root).unwrap_or_else(|e| panic!("{e}"));
}
