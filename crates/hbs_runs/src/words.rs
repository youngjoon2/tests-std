//! The words of a record's facts the screens show (FX-UI2e, FX-RES request 2): one table for
//! the results view and the run panel. A verdict with its reason, a person's stop, why a selected
//! test did not run, what a `let` took its value from, a refusal of preflight, and the origin of
//! a recorded value with a computed value's inputs (package CALC-G). They are the
//! words of `hbs run`'s result lines (`hbs_cli.md` 7.2, 7.5, 7.6) and of ux 3; the screens keep
//! no copy of them. A value this version has no words for keeps its spelling, marked unknown
//! (`이 버전이 모르는 값 <철자>`): it is shown, never dropped.
use hbs_record::version5::ComputedInput;
use hbs_record::{LetSource, NotRunReason, StopKind, TestResult};
use hbs_schema::language::{Language, StatusWord as W};
use hbs_schema::{
    InconclusiveReason as I, NotEvaluatedReason as N, Origin, SkipReason as S, Verdict, VerdictKind,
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
pub fn verdict_word_in(lang: Language, kind: VerdictKind) -> &'static str {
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

/// The one-line meaning of a verdict word, the glossary's (chapter 3, 「한 줄 뜻」) in Korean and
/// its English pair (`ux.md` 7 「판정 행과 실패 훑기」, package UXR-RUN2). Words that explain, not
/// state words: they never stand for the verdict's word. `미평가` has two rows (contract tidy
/// UXR-C3, package UXR-FIN2): a line an earlier failure or error left unrun has the row
/// 「미평가(이유)」; a line an end of the run or an `operator` line without an answer cut has the
/// row 「미평가(끝의 낱말)」, which says no failure. A reason this version does not know has none.
pub fn verdict_meaning_in(lang: Language, verdict: Verdict) -> Option<&'static str> {
    Some(match verdict {
        Verdict::Pass => lang.label(
            "The evidence interval lay wholly inside the judgment interval",
            "증거 구간이 판정 구간 안에 통째로 들어갔다",
        ),
        Verdict::Fail => lang.label(
            "The whole window was observed and the condition was not met",
            "창 전체를 관측했고 조건이 만족되지 않았다",
        ),
        Verdict::Inconclusive(_) => lang.label(
            "Neither true nor false can be said. The reason is given",
            "참도 거짓도 말할 수 없다. 이유를 적는다",
        ),
        Verdict::NotEvaluated(N::EarlierFailure | N::EarlierError) => lang.label(
            "It did not run because of an earlier failure",
            "앞의 실패 때문에 돌지 않았다",
        ),
        Verdict::NotEvaluated(reason) if cut_by_an_end(reason) => lang.label(
            "An end of the run or an operator line that got no answer cut it off. The end's word \
             stands as its reason. It is not because of an earlier failure",
            "실행의 끝이나 답을 받지 못한 operator 줄이 끊어 돌지 않았다. 이유 자리에 그 끝의 \
             낱말이 선다(미평가(정지), 미평가(안전 상태로), 미평가(포트 상실), \
             미평가(운영자 없음)). 앞의 실패 때문이 아니다",
        ),
        Verdict::NotEvaluated(_) => return None,
        Verdict::Error => lang.label(
            "Preparation failed, a limit refused, a deadline passed or a device failed",
            "준비 실패, 한계 거부, 기한 초과, 장비 오류",
        ),
        Verdict::Skipped(_) => lang.label(
            "The DUT profile does not apply or a feature mark is missing",
            "해당하지 않는 DUT 프로필이거나 기능 표지가 없다",
        ),
        Verdict::Aborted => lang.label(
            "It stopped before the run ended",
            "실행이 끝나기 전에 멈췄다",
        ),
        Verdict::NoVerdict => lang.label(
            "It ran to the end but has no judging line. It is not a pass",
            "끝까지 돌았지만 판정 줄이 하나도 없다. 통과가 아니다",
        ),
    })
}

/// Whether `reason` is the word of an end that cut the line (glossary chapter 3, 「미평가(끝의
/// 낱말)」): an end of the run, or an `operator` line without an answer.
fn cut_by_an_end(reason: N) -> bool {
    matches!(reason, N::NoOperator | N::OperatorTimeout)
        || NotRunReason::of_cut_line(reason).is_some()
}

/// The one-line meaning of the reason `묶음 중단` (glossary chapter 3, without its code marks): a
/// test a run suite's stop left unrun.
pub fn suite_stopped_meaning_in(lang: Language) -> &'static str {
    lang.label(
        "The run suite's stop_on stopped it on an earlier test's verdict, so it did not run. Not an abort that cut the run (it gives no exit code 2)",
        "실행 묶음의 stop_on이 앞 테스트의 판정을 보고 멈추게 해 돌지 않았다. 실행을 끊은 중단이 아니다(종료 코드 2를 주지 않는다)",
    )
}

/// The one-line meaning of the reason `묶음 준비 실패` (glossary chapter 3): the error of a test
/// whose run suite's setup failed.
pub fn suite_setup_failed_meaning_in(lang: Language) -> &'static str {
    lang.label(
        "The run suite's setup failed, so the test was not entered. The suite's teardown runs",
        "묶음 범위의 준비가 실패해 본문에 들지 않았다. 묶음 정리는 돈다",
    )
}

/// A verdict with its reason in `lang`, as `hbs run` writes it (`hbs_cli.md` 7.2): the results
/// view's rows and the run panel's counts use these words. A line an end of the run cut is
/// `미평가(<끝>)` with that end's word of [`not_run_text_in`] (`hbs_cli.md` 7.8): a person's
/// stop `미평가(정지)` (FX-ENG2, judgment D-1), any other end `미평가(안전 상태로)` and so on
/// (FX-ENG5's reasons; FX-CLEAN). A reason this version has no words for keeps its spelling,
/// marked unknown.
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
            // An aggregate reading's basis (record version 7, ADR 0061).
            I::SamplesLost => lang.label("Samples lost", "표본 잃음").to_owned(),
            // A person line without an answer (FX-ASK1, FX-ASK2; ux 3's fixed words).
            I::NoOperator => W::NoOperator.text(lang).to_owned(),
            I::OperatorTimeout => W::OperatorDidNotAnswerInTime.text(lang).to_owned(),
            other => unknown(lang, other.as_str()),
        },
        Verdict::NotEvaluated(reason) => match reason {
            N::EarlierFailure => lang.label("Previous failure", "앞의 실패").to_owned(),
            N::EarlierError => lang.label("Previous error", "앞의 오류").to_owned(),
            // The lines an `operator` without an answer cut (FX-ASK1): the end word is its reason.
            N::NoOperator => W::NoOperator.text(lang).to_owned(),
            N::OperatorTimeout => W::OperatorDidNotAnswerInTime.text(lang).to_owned(),
            // The end that cut the line, by the one table of the ends' words.
            other => match NotRunReason::of_cut_line(other) {
                Some(end) => not_run_text_in(lang, end),
                None => unknown(lang, other.as_str()),
            },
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

/// The answer of a person line (FX-ASK2, record version 4) as a value the screens show: what the
/// person answered (`예`, `아니요`, `확인`), or why no answer came, in ux 3's fixed words
/// (`운영자 없음`, `운영자 응답 시간 넘김`). The answers are labels (the names of the buttons the
/// person pressed), not state words.
pub fn person_answer_text_in(lang: Language, answer: hbs_record::OperatorAnswer) -> &'static str {
    use hbs_record::OperatorAnswer as A;
    match answer {
        A::Yes => lang.label("Yes", "예"),
        A::No => lang.label("No", "아니요"),
        A::Confirmed => lang.label("Confirm", "확인"),
        A::NoOperator => W::NoOperator.text(lang),
        A::Timeout => W::OperatorDidNotAnswerInTime.text(lang),
    }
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

/// The word of an end of the run (`hbs_cli.md` 7.6, FX-ENG4): why a selected test did not run,
/// the reason of a test an end without a line of its own cut (`중단(<끝>)`, FX-END), and the
/// name of that end's own line (`RunResult::ends`, the `run_end` lines; FX-UI3). The words are
/// reason labels, not state words. A reason this version has no words for keeps its record
/// spelling, marked unknown: the table may grow with the record's (`NotRunReason` is
/// `#[non_exhaustive]`), and a new one is shown, not dropped.
pub fn not_run_text_in(lang: Language, reason: NotRunReason) -> String {
    match reason {
        NotRunReason::Stopped => stop_text_in(lang, StopKind::Stop),
        NotRunReason::SafetyRequested => lang.label("Make safe", "안전 상태로"),
        NotRunReason::ControlLost => W::ControlLost.text(lang),
        NotRunReason::PortLost => lang.label("Port lost", "포트 상실"),
        NotRunReason::IdleExpired => lang.label("Idle limit expired", "유휴 한계 만료"),
        NotRunReason::PauseExpired => lang.label("Pause limit expired", "일시 정지 한계 만료"),
        NotRunReason::SafePlanUnstored => {
            lang.label("Safety plan not stored", "안전 계획 저장 안 됨")
        }
        NotRunReason::Suspended => lang.label("Suspend", "절전"),
        NotRunReason::IdentityMismatch => W::IdentityMismatch.text(lang),
        NotRunReason::RunError => lang.label("Run error", "실행 오류"),
        // ADR 0058: the tests a run suite's stop left unrun (미평가(묶음 중단)).
        NotRunReason::SuiteStopped => W::SuiteStopped.text(lang),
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

/// The verdict words of a test an end of the run aborted (FX-UI3; FR judgment 96 on the FX-END
/// request 2), the fact `hbs run`'s result line says (`hbs_cli.md` 7.7): a person's stop by its
/// kind (`중단(정지)`, `중단(두 번째 정지)`, [`TestResult::stopped`]), an end without a line of
/// its own by its word (`중단(안전 상태로)`, [`TestResult::cut_by`]). `None` when `test` is not
/// aborted or no end the record names cut it: its verdict is then `중단` alone.
pub fn aborted_by_end_in(lang: Language, test: &TestResult) -> Option<String> {
    if test.verdict != Verdict::Aborted {
        return None;
    }
    let reason = match (test.cut_by, test.stopped) {
        (Some(NotRunReason::Stopped) | None, Some(kind)) => stop_text_in(lang, kind).to_owned(),
        (Some(end), _) => not_run_text_in(lang, end),
        (None, None) => return None,
    };
    Some(with_reason(
        lang,
        verdict_word_in(lang, VerdictKind::Aborted),
        &reason,
    ))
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

/// The verdict words of a test of a run suite whose setup failed (record version 5, ADR 0058;
/// ux 3): `오류(묶음 준비 실패)` / `Error (Suite setup failed)`.
pub fn suite_setup_failed_verdict_in(lang: Language) -> String {
    with_reason(
        lang,
        verdict_word_in(lang, VerdictKind::Error),
        W::SuiteSetupFailed.text(lang),
    )
}

/// The reason words a test's verdict stands with in a record (FX-UI3, ADR 0058): an end of the
/// run that aborted it ([`aborted_by_end_in`]), or the failed setup of its run suite
/// (`오류(묶음 준비 실패)`, [`TestResult::suite_setup_failed`]). `None` when the record gives its
/// verdict no reason of its own.
pub fn test_verdict_reason_in(lang: Language, test: &TestResult) -> Option<String> {
    if test.suite_setup_failed && test.verdict == Verdict::Error {
        return Some(suite_setup_failed_verdict_in(lang));
    }
    aborted_by_end_in(lang, test)
}

/// The words of a slot that did not keep its time (record version 6, ADR 0067; ux 3 「슬롯」,
/// package SLOT-G): the warning, how far past its nominal end the slot ended, and what was late,
/// `슬롯 시간 넘김 · 2 ms · 줄이 늦음` / `Slot time overrun · 2 ms · Lines late`. The amount is the
/// record's nanoseconds in the largest unit they reach, exact (FR-UXB-26). A warning beside a
/// verdict, never one: the results view's test rows and the run panel say it with these words.
pub fn slot_overrun_text_in(lang: Language, overrun: &hbs_record::version6::Overrun) -> String {
    use hbs_record::version6::OverrunCause;
    let late = match overrun.cause {
        OverrunCause::Lines => W::LinesLate,
        OverrunCause::Prepare => W::NextSlotNotReady,
        OverrunCause::Arrival => W::ArrivedLate,
        OverrunCause::Paused => W::Paused,
    };
    format!(
        "{} · {} · {}",
        W::SlotTimeOverrun.text(lang),
        crate::time_text::nanos_text(overrun.by),
        late.text(lang)
    )
}

/// The place of a line of an ordered expectation (record version 6, `ordinal`; ux 3):
/// `2번째 사건` / `Event 2`, the event of its key it was judged on.
pub fn event_ordinal_text_in(lang: Language, ordinal: u32) -> String {
    W::EventOrdinal
        .text(lang)
        .replace("{k}", &ordinal.to_string())
}

/// How late an end read asked (record version 6, `read_late`: its request less the slot's nominal
/// end E, in ns): the word `끝 읽기` with the amount, `끝 읽기 · E 뒤 2 ms에 요청` / `End read ·
/// Requested 2 ms after E`. Zero is said as it is (`0 ns`), not left out.
pub fn end_read_late_text_in(lang: Language, nanos: u64) -> String {
    let amount = crate::time_text::nanos_text(nanos);
    format!(
        "{} · {}",
        W::EndRead.text(lang),
        hbs_schema::human_format!(lang, "Requested {amount} after E", "E 뒤 {amount}에 요청")
    )
}

/// Whether a selected test was left unrun by its run suite's stop (ADR 0058, `suite_stopped`).
pub fn left_by_suite_stop(test: &hbs_record::NotRunEvent) -> bool {
    test.reason == NotRunReason::SuiteStopped
}

/// The run panel's end fact of a run suite's stop (`hbs_view_run.md` "P2-C"): the verdict words
/// `미평가(묶음 중단)` and how many of `not_run` it left unrun, `미평가(묶음 중단) · 3`. `None`
/// when the suite's stop left none.
pub fn suite_stopped_text_in(
    lang: Language,
    not_run: &[hbs_record::NotRunEvent],
) -> Option<String> {
    let count = not_run
        .iter()
        .filter(|test| left_by_suite_stop(test))
        .count();
    (count > 0).then(|| {
        format!(
            "{} · {count}",
            not_run_verdict_in(lang, NotRunReason::SuiteStopped)
        )
    })
}

/// The line of a run suite's stop (record version 5, the `suite_stop` line; ADR 0058): the
/// stop's word and the verdict that stopped the suite, `묶음 중단 · 실패` / `Suite stopped ·
/// Failed`.
pub fn suite_stop_text_in(lang: Language, verdict: VerdictKind) -> String {
    format!(
        "{} · {}",
        W::SuiteStopped.text(lang),
        verdict_word_in(lang, verdict)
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

/// The origin of a recorded value in ux 3's words (ADR 0059; `hbs_runs.md`, P2-C): the word of
/// the origin axis, and for a computed value the origins of its inputs (`from`,
/// `computed_from`, the list the record wrote) beside it. Each origin of the list once, in the
/// axis's order (`Origin::ALL`), joined by ` · `: `계산(측정에서)`,
/// `계산(설정값 되읽기 · 측정에서)` / `Computed (from Measurement)`. A computed value of plan
/// values only (an empty list) is `계산` alone. When an input was the 「unknown」 word its field
/// declares (`weak: not_known`, judgment J132 4) that fact follows: `계산(설정값 되읽기에서) · 근원
/// 값 알 수 없음` / `Computed (from Setpoint readback) · Input value Unknown`, the axis word
/// `알 수 없음` with what it is said of. Any other origin, and a computed origin the record gave
/// no list for, is its word alone: no list is made up.
pub fn origin_text_in(lang: Language, origin: Origin, inputs: Option<&[ComputedInput]>) -> String {
    let word = origin.word().text(lang);
    let Some(inputs) = inputs.filter(|_| origin == Origin::Computed) else {
        return word.to_owned();
    };
    let mut text = if inputs.is_empty() {
        word.to_owned()
    } else {
        let list = Origin::ALL
            .iter()
            .filter(|of| inputs.iter().any(|input| input.origin == **of))
            .map(|of| of.word().text(lang))
            .collect::<Vec<_>>()
            .join(" · ");
        hbs_schema::human_format!(lang, "{word} (from {list})", "{word}({list}에서)")
    };
    if inputs.iter().any(|input| input.not_known) {
        text.push_str(" · ");
        text.push_str(&said_unknown(lang, lang.label("Input value", "근원 값")));
    }
    text
}

/// One input of a computed value, a line of the list a screen shows of it (`hbs_view_results.md`,
/// P2-C: the tooltip): `<인자> · <출처 낱말>`, and ` · 값 알 수 없음` / ` · Value Unknown` when
/// the value the argument got was the 「unknown」 word its field declares (`weak: not_known`). An
/// argument that got a computed value has one input for each origin of that value's inputs: the
/// record's list, as written.
pub fn computed_input_text_in(lang: Language, input: &ComputedInput) -> String {
    let mut text = format!(
        "{} · {}",
        input.arg.as_str(),
        input.origin.word().text(lang)
    );
    if input.not_known {
        text.push_str(" · ");
        text.push_str(&said_unknown(lang, lang.label("Value", "값")));
    }
    text
}

/// `<what> 알 수 없음` / `<what> Unknown`: the axis word of ux 3 said of `what`, as the evidence
/// rows say a value they do not have (`값 알 수 없음`).
fn said_unknown(lang: Language, what: &str) -> String {
    format!("{what} {}", W::Unknown.text(lang))
}

/// A refusal of preflight by the kind's spelling in the record (`PreflightRefusal::kind`,
/// `hbs_plan::PreflightKind::as_str`), in ux 3's fixed words with the spelling beside them
/// (FX-DOC1 6e): `시뮬레이션할 수 없음 · cannot-simulate`, `DUT 모델 없음 · dut-model-missing`,
/// `허용 안 됨 · driver-not-enabled`. A spelling this version writes that ux 3 has no word for
/// ([`PREFLIGHT_SPELLINGS_WITHOUT_A_WORD`], e.g. `image-missing`) is its spelling alone, as `hbs
/// run`'s line writes it (`hbs_cli.md` 20.9; FX-UI3, FR judgment 96 on the FX-CLI5 request 4):
/// no word is made up for it. Only a spelling this version does not know is
/// `이 버전이 모르는 값 <철자>`.
pub fn preflight_refusal_text_in(lang: Language, kind: &str) -> String {
    let word = match kind {
        "cannot-simulate" => W::CannotSimulate,
        "dut-model-missing" => W::NoDutModel,
        "driver-not-enabled" => W::NotPermitted,
        known if PREFLIGHT_SPELLINGS_WITHOUT_A_WORD.contains(&known) => return known.to_owned(),
        other => return unknown(lang, other),
    };
    format!("{} · {kind}", word.text(lang))
}

/// The spellings of the refusals of preflight this version writes in a record's `refused` line
/// that ux 3 has no fixed word for (FX-UI3): the kinds of `hbs_plan::PreflightKind` but the
/// three [`preflight_refusal_text_in`] gives a word, the engine's refusals of the safe order
/// (`hbs_engine.md` 17.9), and the refusals of an unattended bench run before it opens a device
/// (`hbs_cli`'s `bench/execute.rs`). Written by hand; `hbstudio`'s test
/// `fx_ui3::words::every_preflight_kind_is_known_to_the_results_screen` holds it against
/// `PreflightKind`.
pub const PREFLIGHT_SPELLINGS_WITHOUT_A_WORD: [&str; 21] = [
    "image-missing",
    "image-unreadable",
    "image-digest-mismatch",
    "image-outside-regions",
    "image-no-segments",
    "identify-unbound",
    "role-not-wired",
    "driver-type-mismatch",
    "group-not-offered",
    "not-in-this-stage",
    "verification-unavailable",
    "code-host-unavailable",
    "test-name-ambiguous",
    "model-role-unknown",
    "model-name-unknown",
    "safe_order_incomplete",
    "safe_order_interleaved",
    "pack-not-allowed",
    "no-bench-devices",
    "device-configuration",
    "permit-missing",
];

#[cfg(test)]
#[path = "../tests/results/words.rs"]
mod tests;
