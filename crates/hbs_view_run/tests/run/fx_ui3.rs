//! FX-UI3 (FR judgment 96 on the FX-END request 2 and the FX-ENG5 request 2): the run panel's
//! end of a run says the end that cut a test as its reason, `중단(<끝>)`, and each end without a
//! line of its own, the first and one after it, as a stop is said. The records are FX-END's
//! reference `fixtures/s7/ends/make-safe.run.jsonl` and the hand record of an end after a stop,
//! read from run folders as the model reads a finished run's folder.
use super::*;
use hbs_ui::UiLanguage::{English, Korean};

/// The run folder `<scratch>\20260101T000000Z-<run>` with `record`, and the record as read.
pub(super) fn read(name: &str, run: &str, record: &str) -> (PathBuf, Arc<hbs_runs::RunResults>) {
    let scratch = hbs_testkit::scratch_dir(name);
    let folder = scratch.join(format!("20260101T000000Z-{run}"));
    fs::create_dir_all(&folder).unwrap_or_else(|e| panic!("{e}"));
    fs::write(folder.join("run.jsonl"), record).unwrap_or_else(|e| panic!("{e}"));
    let results = fixtures::read_record(&folder).unwrap_or_else(|e| panic!("{e:?}"));
    (folder, results)
}

/// The end facts and the counts of the finished run of `record` in `lang`.
pub(super) fn ended(
    cx: &mut TestAppContext,
    lang: hbs_ui::UiLanguage,
    folder: &std::path::Path,
    results: &Arc<hbs_runs::RunResults>,
) -> (Vec<(String, hbs_ui::icons::Icon)>, Option<String>) {
    let (mut v, panel, s) = crate::support::open(cx, |_, s, a, w, c| {
        a.update(c, |a, c| a.set_language(lang, c));
        create_run_panel(s, a, 0, w, c)
    });
    let snapshot = fixtures::finished(folder, results.clone());
    v.update(|_, cx| {
        s.runs()
            .update(cx, |r, cx| fixtures::publish(r, snapshot, cx))
    });
    draw(&mut v);
    let facts = v.update(|_, cx| panel.read(cx).end_facts());
    let summary = v.update(|_, cx| panel.read(cx).end_summary());
    (
        facts
            .iter()
            .map(|(text, icon)| (text.to_string(), *icon))
            .collect(),
        summary.map(|(text, _)| text.to_string()),
    )
}

/// Acceptance 1, FX-END's reference: the "make safe" that cut the only test is its reason in the
/// cut test's row and the counts, and the end's own row says where it found the run, in both
/// languages. Catches the panel of before FX-UI3: no row for the cut test (it had no stop) and no
/// row for the end, the counts `중단 1`.
#[gpui::test]
fn the_make_safe_that_cut_the_test_is_its_reason_and_its_row(cx: &mut TestAppContext) {
    use hbs_ui::icons::Icon::Warning;
    let (folder, results) = read(
        "run-panel-make-safe",
        "00000001",
        fixtures::MAKE_SAFE_RECORD,
    );
    for (lang, cut, end, summary) in [
        (
            Korean,
            "중단(안전 상태로) · Output switches without a check",
            "안전 상태로 · no_verdict.hbt · 줄 7",
            "판정 · 중단(안전 상태로) 1",
        ),
        (
            English,
            "Aborted (Make safe) · Output switches without a check",
            "Make safe · no_verdict.hbt · Line 7",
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
    }
    let scratch = folder.parent().unwrap_or_else(|| panic!("scratch folder"));
    fs::remove_dir_all(scratch).unwrap_or_else(|e| panic!("{e}"));
}

/// Acceptance 1, an end after the first: the stop stays the cut test's reason, and the later
/// "make safe" has its row after the stop's. Catches a later end left out (only the stop said).
#[gpui::test]
fn an_end_after_the_first_has_its_row_after_the_stops(cx: &mut TestAppContext) {
    let (folder, results) = read(
        "run-panel-later-end",
        "00000006",
        fixtures::LATER_END_RECORD,
    );
    for (lang, expected) in [
        (
            Korean,
            [
                "중단(정지) · Power on",
                "미평가(정지) · Output is off",
                "정지 · two.hbt · 줄 12",
                "안전 상태로 · two.hbt · 줄 15",
            ],
        ),
        (
            English,
            [
                "Aborted (Stop) · Power on",
                "Not evaluated (Stop) · Output is off",
                "Stop · two.hbt · Line 12",
                "Make safe · two.hbt · Line 15",
            ],
        ),
    ] {
        let (facts, _) = ended(cx, lang, &folder, &results);
        let texts: Vec<&str> = facts.iter().map(|(text, _)| text.as_str()).collect();
        assert_eq!(texts, expected, "{lang:?}");
    }
    let scratch = folder.parent().unwrap_or_else(|| panic!("scratch folder"));
    fs::remove_dir_all(scratch).unwrap_or_else(|e| panic!("{e}"));
}
