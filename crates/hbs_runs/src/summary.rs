//! A finished run's verdicts counted (FX-RES, judgment 97; FR-UXB-33): how many tests of the
//! record have each verdict, for the run panel's line under the run's end. The words are ux 3's
//! verdict axis with their reasons, the words of `hbs run`'s result lines.
use hbs_record::RunResult;
use hbs_schema::{VerdictKind, language::Language};

/// One verdict of the record's tests and how many have it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VerdictCount {
    /// The verdict word without its reason, for the order and the icon.
    pub kind: VerdictKind,
    /// The verdict with its reason in the language asked for: `통과`, `판정 불가(표본 없음)`,
    /// `중단(정지)`, `미평가(정지)`.
    pub word: String,
    pub count: usize,
}

/// The order of ux 3's verdict axis.
const ORDER: [VerdictKind; 8] = [
    VerdictKind::Pass,
    VerdictKind::Fail,
    VerdictKind::Inconclusive,
    VerdictKind::NotEvaluated,
    VerdictKind::Error,
    VerdictKind::Skipped,
    VerdictKind::Aborted,
    VerdictKind::NoVerdict,
];

/// The verdicts of `result`'s tests in `lang`: each entered test by its verdict and reason (a
/// test an end cut by that end, `중단(정지)`, `중단(안전 상태로)`; [`crate::aborted_by_end_in`]),
/// each selected test an end left unrun as
/// `미평가(<reason>)`. In the axis' order; the reasons of one verdict in the order they first
/// come in the record. A verdict no test has is not listed: the list of a record without tests
/// is empty, never a count of 0.
pub fn verdict_counts_in(lang: Language, result: &RunResult) -> Vec<VerdictCount> {
    let mut counts: Vec<VerdictCount> = Vec::new();
    let mut add = |kind: VerdictKind, word: String| match counts.iter_mut().find(|c| c.word == word)
    {
        Some(found) => found.count += 1,
        None => counts.push(VerdictCount {
            kind,
            word,
            count: 1,
        }),
    };
    for test in &result.tests {
        // A test an end cut is aborted with that end as its reason: `중단(정지)`,
        // `중단(안전 상태로)` (FX-UI3).
        let word = crate::aborted_by_end_in(lang, test)
            .unwrap_or_else(|| crate::verdict_text_in(lang, test.verdict));
        add(test.verdict.kind(), word);
    }
    for test in &result.not_run {
        add(
            VerdictKind::NotEvaluated,
            crate::not_run_verdict_in(lang, test.reason),
        );
    }
    counts.sort_by_key(|c| ORDER.iter().position(|kind| *kind == c.kind));
    counts
}
