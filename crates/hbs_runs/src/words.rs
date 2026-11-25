//! The words of a record's facts the screens show (FX-UI2e, FX-RES request 2): one table for
//! the results view and the run panel. A verdict with its reason, a person's stop, why a selected
//! test did not run, what a `let` took its value from, and a refusal of preflight. They are the
//! words of `hbs run`'s result lines (`hbs_cli.md` 7.2, 7.5, 7.6) and of ux 3; the screens keep
//! no copy of them. A value this version has no words for keeps its spelling, marked unknown
//! (`이 버전이 모르는 값 <철자>`): it is shown, never dropped.
use hbs_record::{LetSource, NotRunReason, StopKind};
use hbs_schema::language::{Language, StatusWord as W};
use hbs_schema::{
    InconclusiveReason as I, NotEvaluatedReason as N, SkipReason as S, Verdict, VerdictKind,
};

/// `이 버전이 모르는 값 <spelling>` / `Value unknown to this version <spelling>` (ux 3).
fn unknown(lang: Language, spelling: &str) -> String {
    format!("{} {spelling}", W::ValueUnknownToThisVersion.text(lang))
}

/// A verdict word with its reason: `미평가(정지)`; in English with the space of ux 3's verdict
/// axis, `Not evaluated (Stop)`.
fn with_reason(lang: Language, word: &str, reason: &str) -> String {
    hbs_schema::human_format!(lang, "{word} ({reason})", "{word}({reason})")
}

/// The verdict word of ux 3's verdict axis without its reason.
fn verdict_word_in(lang: Language, kind: VerdictKind) -> &'static str {
    match kind {
        VerdictKind::Pass => W::Passed.text(lang),
        VerdictKind::Fail => W::Failed.text(lang),
        VerdictKind::Inconclusive => lang.label("Indeterminate", "판정 불가"),
        VerdictKind::NotEvaluated => lang.label("Not evaluated", "미평가"),
        VerdictKind::Error => W::Error.text(lang),
        VerdictKind::Skipped => lang.label("Skipped", "건너뜀"),
        VerdictKind::Aborted => W::Aborted.text(lang),
        VerdictKind::NoVerdict => W::NoVerdict.text(lang),
    }
}

/// A verdict with its reason in `lang`, as `hbs run` writes it (`hbs_cli.md` 7.2): the results
/// view's rows and the run panel's counts use these words. A line a person's stop cut is
/// `미평가(정지)`, the stop's word (FX-ENG2, judgment D-1). A reason this version has no words
/// for keeps its spelling, marked unknown.
pub fn verdict_text_in(lang: Language, verdict: Verdict) -> String {
    let reason = match verdict {
        Verdict::Pass | Verdict::Fail | Verdict::Error | Verdict::Aborted | Verdict::NoVerdict => {
            return verdict_word_in(lang, verdict.kind()).to_owned();
        }
        Verdict::Inconclusive(reason) => match reason {
            I::PausedInWindow => lang
                .label("Paused within window", "창 안에서 일시 정지")
                .to_owned(),
            I::NoSample => lang.label("No samples", "표본 없음").to_owned(),
            I::EdgeStraddle => lang
                .label("Straddled boundary", "가장자리에 걸침")
                .to_owned(),
            I::ObservationGap => lang.label("Observation gap", "관측 공백").to_owned(),
            I::TooFewSamples => lang.label("Insufficient samples", "표본 부족").to_owned(),
            I::WeakOrigin => lang.label("Weak evidence", "약한 근거").to_owned(),
            other => unknown(lang, other.as_str()),
        },
        Verdict::NotEvaluated(reason) => match reason {
            N::EarlierFailure => lang.label("Previous failure", "앞의 실패").to_owned(),
            N::EarlierError => lang.label("Previous error", "앞의 오류").to_owned(),
            N::Stopped => stop_text_in(lang, StopKind::Stop).to_owned(),
            other => unknown(lang, other.as_str()),
        },
        Verdict::Skipped(reason) => match reason {
            S::NotApplicable => lang.label("Not applicable", "해당 없음").to_owned(),
            S::FeatureMissing => lang
                .label("Required feature missing", "필요한 기능 없음")
                .to_owned(),
            other => unknown(lang, other.as_str()),
        },
    };
    with_reason(lang, verdict_word_in(lang, verdict.kind()), &reason)
}

/// The word of a person's stop the engine accepted (record version 2, judgment D-1), as `hbs
/// run`'s result lines write it (`hbs_cli.md` 7.5): the name of the stop's own line and the
/// reason of a test it aborted. A label, not a state word: the person's action of design 7.
pub fn stop_text_in(lang: Language, kind: StopKind) -> &'static str {
    match kind {
        StopKind::Stop => lang.label("Stop", "정지"),
        StopKind::SecondStop => lang.label("Second stop", "두 번째 정지"),
    }
}

/// Why a selected test did not run: the end of the run that came before it (`hbs_cli.md` 7.6,
/// FX-ENG4). The words are reason labels, not state words. A reason this version has no words
/// for keeps its record spelling, marked unknown: the table may grow with the record's
/// (`NotRunReason` is `#[non_exhaustive]`), and a new one is shown, not dropped.
pub fn not_run_text_in(lang: Language, reason: NotRunReason) -> String {
    match reason {
        NotRunReason::Stopped => stop_text_in(lang, StopKind::Stop),
        NotRunReason::SafetyRequested => lang.label("Make safe", "안전 상태로"),
        NotRunReason::ControlLost => W::ControlLost.text(lang),
        NotRunReason::PortLost => lang.label("Port lost", "포트 상실"),
        NotRunReason::IdleExpired => lang.label("Idle limit expired", "유휴 한계 만료"),
        NotRunReason::PauseExpired => lang.label("Pause limit expired", "일시 정지 한계 만료"),
        NotRunReason::SafePlanUnstored => {
            lang.label("Safe plan not stored", "안전 계획 저장 안 됨")
        }
        NotRunReason::Suspended => lang.label("Suspend", "절전"),
        NotRunReason::IdentityMismatch => W::IdentityMismatch.text(lang),
        NotRunReason::RunError => lang.label("Run error", "실행 오류"),
        other => return unknown(lang, other.as_str()),
    }
    .to_owned()
}

/// The verdict words of a test a person's stop aborted (judgment D-1): `중단(정지)`,
/// `중단(두 번째 정지)`; in English `Aborted (Stop)` with the space of ux 3's verdict axis.
pub fn aborted_by_stop_in(lang: Language, kind: StopKind) -> String {
    with_reason(
        lang,
        verdict_word_in(lang, VerdictKind::Aborted),
        stop_text_in(lang, kind),
    )
}

/// The verdict words of a selected test the run's end left unrun: `미평가(정지)`,
/// `미평가(포트 상실)`; `Not evaluated (Stop)`.
pub fn not_run_verdict_in(lang: Language, reason: NotRunReason) -> String {
    with_reason(
        lang,
        verdict_word_in(lang, VerdictKind::NotEvaluated),
        &not_run_text_in(lang, reason),
    )
}

/// What a `let` took its value from (record version 2, FR-FNA-25; `hbs_record::LetSource`): a
/// reading of a role `읽기 main.voltage`, a declared output of a code command
/// `코드 명령 <id> · 출력 <출력>`, the value of another name `이름 복사 $s`. The
/// names and the command's id are the record's, as written. A source this version does not know
/// is its `Debug` text, marked unknown.
pub fn let_source_text_in(lang: Language, source: &LetSource) -> String {
    match source {
        LetSource::Reading { role, reading } => hbs_schema::human_format!(
            lang,
            "Reading {}.{}",
            "읽기 {}.{}",
            role.as_str(),
            reading.as_str()
        ),
        LetSource::Command { command, output } => hbs_schema::human_format!(
            lang,
            "Code command {command} · Output {}",
            "코드 명령 {command} · 출력 {}",
            output.as_str()
        ),
        LetSource::From(name) => {
            hbs_schema::human_format!(lang, "Name copy ${}", "이름 복사 ${}", name.as_str())
        }
        other => unknown(lang, &format!("{other:?}")),
    }
}

/// A refusal of preflight by the kind's spelling in the record (`PreflightRefusal::kind`,
/// `hbs_plan::PreflightKind::as_str`), in ux 3's fixed words with the spelling beside them
/// (FX-DOC1 6e): `시뮬레이션할 수 없음 · cannot-simulate`, `DUT 모델 없음 · dut-model-missing`,
/// `허용 안 됨 · driver-not-enabled`. A spelling ux 3 has no word for is
/// `이 버전이 모르는 값 <철자>` (the lead's judgment 4 of FX-UI2e): no word is made up for it.
pub fn preflight_refusal_text_in(lang: Language, kind: &str) -> String {
    let word = match kind {
        "cannot-simulate" => W::CannotSimulate,
        "dut-model-missing" => W::NoDutModel,
        "driver-not-enabled" => W::NotPermitted,
        other => return unknown(lang, other),
    };
    format!("{} · {kind}", word.text(lang))
}

#[cfg(test)]
#[path = "../tests/results/words.rs"]
mod tests;
