//! A finished run's verdicts counted (FX-RES, judgment 97; FR-UXB-33): how many tests of the
//! record have each verdict, for the run panel's line under the run's end. The words are ux 3's
//! verdict axis with their reasons, the words of `hbs run`'s result lines.
use hbs_record::RunResult;
use hbs_schema::{Verdict, VerdictKind, language::Language};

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
/// test a person's stop cut by the stop, `중단(정지)`), each selected test a stop left unrun as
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
        let word = match (test.verdict, test.stopped) {
            (Verdict::Aborted, Some(kind)) => crate::aborted_by_stop_in(lang, kind),
            (verdict, _) => verdict_text_in(lang, verdict),
        };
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

/// A verdict with its reason in `lang`, as `hbs run` writes it (`hbs_cli.md` 7.2; the results
/// view's rows use the same words). A reason this version has no words for keeps its spelling,
/// marked unknown.
pub fn verdict_text_in(lang: Language, verdict: Verdict) -> String {
    use hbs_schema::language::StatusWord as W;
    use hbs_schema::{InconclusiveReason as I, NotEvaluatedReason as N, SkipReason as S};
    let unknown =
        |spelling: &str| format!("{} {spelling}", W::ValueUnknownToThisVersion.text(lang));
    let (word, reason) = match verdict {
        Verdict::Pass => return W::Passed.text(lang).to_owned(),
        Verdict::Fail => return W::Failed.text(lang).to_owned(),
        Verdict::Error => return W::Error.text(lang).to_owned(),
        Verdict::Aborted => return W::Aborted.text(lang).to_owned(),
        Verdict::NoVerdict => return W::NoVerdict.text(lang).to_owned(),
        Verdict::Inconclusive(reason) => (
            lang.label("Indeterminate", "판정 불가"),
            match reason {
                I::PausedInWindow => lang
                    .label("Paused within window", "창 안에서 일시 정지")
                    .into(),
                I::NoSample => lang.label("No samples", "표본 없음").into(),
                I::EdgeStraddle => lang.label("Straddled boundary", "가장자리에 걸침").into(),
                I::ObservationGap => lang.label("Observation gap", "관측 공백").into(),
                I::TooFewSamples => lang.label("Insufficient samples", "표본 부족").into(),
                I::WeakOrigin => lang.label("Weak evidence", "약한 근거").into(),
                other => unknown(other.as_str()),
            },
        ),
        Verdict::NotEvaluated(reason) => (
            lang.label("Not evaluated", "미평가"),
            match reason {
                N::EarlierFailure => lang.label("Previous failure", "앞의 실패").into(),
                N::EarlierError => lang.label("Previous error", "앞의 오류").into(),
                other => unknown(other.as_str()),
            },
        ),
        Verdict::Skipped(reason) => (
            lang.label("Skipped", "건너뜀"),
            match reason {
                S::NotApplicable => lang.label("Not applicable", "해당 없음").into(),
                S::FeatureMissing => lang
                    .label("Required feature missing", "필요한 기능 없음")
                    .into(),
                other => unknown(other.as_str()),
            },
        ),
    };
    hbs_schema::human_format!(lang, "{word} ({reason})", "{word}({reason})")
}
