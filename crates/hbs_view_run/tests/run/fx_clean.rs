//! FX-CLEAN (FR judgment 96 on the FX-UI3 request 1): the run panel's end of a run from FX-ENG5's
//! hand references `fixtures/s7/ends/cut-lines.run.jsonl` and `stop-then-make-safe.run.jsonl`,
//! read from run folders as the model reads a finished run's folder, in both languages. The
//! panel says a finished run by its tests (`hbs_runs::verdict_counts_in`) and its ends, not by
//! its judging lines: a line an end cut (`미평가(<끝>)`) is a row of the results view
//! (`hbs_view_results`' `fx_clean`), and here the test it cut and the ends are said with the
//! same table's words, none of them unknown.
use super::fx_ui3::{ended, read};
use super::*;
use hbs_ui::UiLanguage::{English, Korean};
use hbs_ui::icons::Icon::Warning;

/// Whether any of `texts` says a reason this version does not know.
fn unknown<'a>(mut texts: impl Iterator<Item = &'a str>) -> bool {
    texts.any(|text| {
        text.contains("이 버전이 모르는 값") || text.contains("Value unknown to this version")
    })
}

/// `cut-lines`: the "make safe" that cut the only test (and its line 12) is the test's reason in
/// its row and in the counts, and the end has its row where it found the run. Catches a
/// reason of the record's version 3 said unknown, and the end's row left out.
#[gpui::test]
fn the_make_safe_that_cut_a_line_is_said_by_its_word(cx: &mut TestAppContext) {
    let (folder, results) = read(
        "run-panel-cut-lines",
        "00000001",
        fixtures::CUT_LINES_RECORD,
    );
    for (lang, cut, end, summary) in [
        (
            Korean,
            "중단(안전 상태로) · Power on draws nominal current",
            "안전 상태로 · pass.hbt · 줄 11",
            "판정 · 중단(안전 상태로) 1",
        ),
        (
            English,
            "Aborted (Make safe) · Power on draws nominal current",
            "Make safe · pass.hbt · Line 11",
            "Verdicts · Aborted (Make safe) 1",
        ),
    ] {
        let (facts, counts) = ended(cx, lang, &folder, &results);
        assert_eq!(
            facts,
            [(cut.to_owned(), Warning), (end.to_owned(), Warning)],
            "{lang:?}"
        );
        assert_eq!(counts.as_deref(), Some(summary), "{lang:?}");
        let texts = facts.iter().map(|(text, _)| text.as_str());
        assert!(!unknown(texts.chain(counts.as_deref())), "{lang:?}");
    }
    let scratch = folder.parent().unwrap_or_else(|| panic!("scratch folder"));
    fs::remove_dir_all(scratch).unwrap_or_else(|e| panic!("{e}"));
}

/// `stop-then-make-safe`: the first stop stays the cut test's reason and has its row, and the
/// later "make safe" in the teardown has its row after it. Catches the later end left out, and
/// the test given the later end for its reason.
#[gpui::test]
fn the_stop_stays_the_reason_and_the_later_make_safe_has_its_row(cx: &mut TestAppContext) {
    let (folder, results) = read(
        "run-panel-stop-then-make-safe",
        "00000001",
        fixtures::STOP_THEN_MAKE_SAFE_RECORD,
    );
    for (lang, expected, summary) in [
        (
            Korean,
            [
                "중단(정지) · Power on draws nominal current",
                "정지 · pass.hbt · 줄 11",
                "안전 상태로 · pass.hbt · 줄 14",
            ],
            "판정 · 중단(정지) 1",
        ),
        (
            English,
            [
                "Aborted (Stop) · Power on draws nominal current",
                "Stop · pass.hbt · Line 11",
                "Make safe · pass.hbt · Line 14",
            ],
            "Verdicts · Aborted (Stop) 1",
        ),
    ] {
        let (facts, counts) = ended(cx, lang, &folder, &results);
        let texts: Vec<&str> = facts.iter().map(|(text, _)| text.as_str()).collect();
        assert_eq!(texts, expected, "{lang:?}");
        assert_eq!(counts.as_deref(), Some(summary), "{lang:?}");
        assert!(
            !unknown(texts.iter().copied().chain(counts.as_deref())),
            "{lang:?}"
        );
    }
    let scratch = folder.parent().unwrap_or_else(|| panic!("scratch folder"));
    fs::remove_dir_all(scratch).unwrap_or_else(|e| panic!("{e}"));
}
