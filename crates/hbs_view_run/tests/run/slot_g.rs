//! Package SLOT-G (ADR 0067 decision 4, judgment J164; `hbs_view_run.md` 「SLOT-G」): the run
//! panel's end of a run says each slot that did not keep its time, as `hbs run`'s line 2f does:
//! the warning with its amount and what was late, where its `slot` line is, and the test or the
//! file scope it is of. The verdict counts stay the verdicts'. The record is the hand pass record
//! with hand slot facts of record version 6 (`hbs_runs::fixtures::slot_overran_results`), in
//! both languages.
use super::*;
use hbs_ui::UiLanguage::{English, Korean};
use hbs_ui::icons::Icon;

/// Criterion 3: both overruns are warning rows of the end, the test's with its title and the
/// file scope's, and the counts are still `통과 1`. Catches an overrun of a slot without verdict
/// lines left out of the panel (`TestResult::slot_overruns`, `FileResult::slot_overruns`), an
/// overrun counted as a verdict, and the amount, the cause or the place dropped.
#[gpui::test]
fn the_end_of_a_run_says_each_overran_slot_beside_the_verdicts(cx: &mut TestAppContext) {
    let results = Arc::new(fixtures::slot_overran_results());
    let scratch = hbs_testkit::scratch_dir("run-panel-slot-overrun");
    let folder = scratch.join("20260101T000000Z-00000001");
    for (lang, test, file, counts) in [
        (
            Korean,
            (
                "슬롯 시간 넘김 · 2 ms · 줄이 늦음 · ",
                "4줄 · Power on draws nominal current",
            ),
            (
                "슬롯 시간 넘김 · 1.5 ms · 다음 슬롯 준비가 늦음 · ",
                "2줄 · 파일 범위",
            ),
            "판정 · 통과 1",
        ),
        (
            English,
            (
                "Slot time overrun · 2 ms · Lines late · ",
                "line 4 · Power on draws nominal current",
            ),
            (
                "Slot time overrun · 1.5 ms · Next slot not ready · ",
                "line 2 · File scope",
            ),
            "Verdicts · Passed 1",
        ),
    ] {
        let (facts, summary) = super::fx_ui3::ended(cx, lang, &folder, &results);
        let rows: Vec<&(String, Icon)> = facts
            .iter()
            .filter(|(text, _)| text.starts_with(test.0) || text.starts_with(file.0))
            .collect();
        assert_eq!(rows.len(), 2, "{lang:?}: {facts:?}");
        assert!(
            rows[0].0.starts_with(test.0) && rows[0].0.ends_with(test.1),
            "{lang:?}: {facts:?}"
        );
        assert!(
            rows[1].0.starts_with(file.0) && rows[1].0.ends_with(file.1),
            "{lang:?}: {facts:?}"
        );
        assert!(rows.iter().all(|(_, icon)| *icon == Icon::Warning));
        assert_eq!(summary.as_deref(), Some(counts), "{lang:?}");
    }
    if scratch.exists() {
        fs::remove_dir_all(&scratch).unwrap_or_else(|e| panic!("{e}"));
    }
}
