//! FX-UI3 (FR judgment 96 on the FX-END request 2 and the FX-ENG5 request 2): the hand records of
//! an end without a line of its own, read as a run folder is read. The test an end cut is
//! `중단(<끝>)` in the run panel's counts; every `run_end` line, the first and one after it, is a
//! fact of the result the screens show.
use super::*;
use hbs_record::{NotRunReason, StopKind};
use hbs_runs::fixtures;
use hbs_schema::Verdict;
use hbs_schema::language::Language::{English, Korean};

fn folder_with(root: &Path, name: &str, record: &str) -> std::path::PathBuf {
    let folder = root.join(name);
    fs::create_dir_all(&folder).unwrap_or_else(|e| panic!("{e}"));
    fs::write(folder.join("run.jsonl"), record).unwrap_or_else(|e| panic!("{e}"));
    folder
}

fn counts(lang: hbs_schema::language::Language, record: &RunResults) -> Vec<(String, usize)> {
    hbs_runs::verdict_counts_in(lang, record.result())
        .into_iter()
        .map(|count| (count.word, count.count))
        .collect()
}

/// FX-END's reference (`fixtures/s7/ends/make-safe.run.jsonl`): the "make safe" that cut the only
/// test is its reason in the counts, `중단(안전 상태로)`, and the record's one end is its
/// `run_end` line. Catches the bare `중단 1` of before FX-UI3.
#[test]
fn the_make_safe_that_cut_the_test_is_its_reason_in_the_counts() {
    let root = hbs_testkit::scratch_dir("runs-make-safe");
    let folder = folder_with(
        &root,
        "20260101T000000Z-00000001",
        fixtures::MAKE_SAFE_RECORD,
    );
    let record = fixtures::read_record(&folder).unwrap_or_else(|e| panic!("{e:?}"));
    let result = record.result();
    assert_eq!(result.tests[0].verdict, Verdict::Aborted);
    assert_eq!(result.tests[0].cut_by, Some(NotRunReason::SafetyRequested));
    assert_eq!(
        result.ends.iter().map(|end| end.reason).collect::<Vec<_>>(),
        [NotRunReason::SafetyRequested]
    );
    assert_eq!(
        counts(Korean, &record),
        [("중단(안전 상태로)".to_owned(), 1)]
    );
    assert_eq!(
        counts(English, &record),
        [("Aborted (Make safe)".to_owned(), 1)]
    );
    fs::remove_dir_all(root).unwrap_or_else(|e| panic!("{e}"));
}

/// The hand record of an end after the first: the first stop stays the cut test's reason and the
/// later "make safe" is a fact of the result, after the stop. Catches a test given the later end
/// for its reason, and a later end dropped from the facts.
#[test]
fn an_end_after_the_first_is_a_fact_and_the_first_stays_the_reason() {
    let root = hbs_testkit::scratch_dir("runs-later-end");
    let folder = folder_with(
        &root,
        "20260101T000000Z-00000006",
        fixtures::LATER_END_RECORD,
    );
    let record = fixtures::read_record(&folder).unwrap_or_else(|e| panic!("{e:?}"));
    let result = record.result();
    assert_eq!(result.tests[0].stopped, Some(StopKind::Stop));
    assert_eq!(
        result.ends.iter().map(|end| end.reason).collect::<Vec<_>>(),
        [NotRunReason::SafetyRequested]
    );
    assert!(result.tests[0].cleanup_failed);
    assert_eq!(
        counts(Korean, &record),
        [("미평가(정지)".to_owned(), 1), ("중단(정지)".to_owned(), 1),]
    );
    fs::remove_dir_all(root).unwrap_or_else(|e| panic!("{e}"));
}
