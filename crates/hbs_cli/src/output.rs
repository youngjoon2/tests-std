//! The result lines on stdout (`hbs_cli.md` 7.1, 7.2): a projection of the record read back and
//! folded, with the fixed words of `spec/ux.md` 3.

use std::path::Path;

use hbs_record::{
    EndState, FileResult, Header, InputKind, InputRef, NodeErrorEvent, NotRunEvent, NotRunReason,
    RunEndEvent, RunResult, StopEvent, StopKind, TestResult,
};
use hbs_schema::language::{Language, StatusWord};
use hbs_schema::{InconclusiveReason, NotEvaluatedReason, SkipReason, Source, Verdict};

/// The stage label of a result's source.
pub(crate) fn stage(source: Source) -> &'static str {
    match source {
        Source::Simulated => crate::presentation::label("Simulation run", "시뮬레이션 실행"),
        Source::Bench => crate::presentation::label("Bench run", "벤치 실행"),
    }
}

/// The verdict word, with its reason when the word has one (7.2).
fn verdict(verdict: Verdict) -> String {
    match verdict {
        Verdict::Pass => crate::presentation::label("Passed", "통과").to_owned(),
        Verdict::Fail => crate::presentation::label("Failed", "실패").to_owned(),
        Verdict::Inconclusive(reason) => {
            crate::console_format!("Indeterminate ({})", "판정 불가({})", inconclusive(reason))
        }
        Verdict::NotEvaluated(reason) => {
            crate::console_format!("Not evaluated ({})", "미평가({})", not_evaluated(reason))
        }
        Verdict::Error => crate::presentation::label("Error", "오류").to_owned(),
        Verdict::Skipped(reason) => {
            crate::console_format!("Skipped ({})", "건너뜀({})", skipped(reason))
        }
        Verdict::Aborted => crate::presentation::label("Aborted", "중단").to_owned(),
        Verdict::NoVerdict => crate::presentation::label("No verdict", "판정 없음").to_owned(),
    }
}

// The reason enums are `#[non_exhaustive]`: a later contract that adds a reason adds its word
// here with it. Every reason this build reads from a record is one of the arms (`hbs_record`
// reads only the spellings of this build; `stopped` of a not-evaluated line came with record
// version 2, FX-ENG2 and FX-ENG4, and the other ends with version 3, FX-ENG5, each with the word
// of its end), and so is every skip reason of a plan this build's `hbs_plan` builds (`hbs
// check`), so the last arm is a broken invariant (ER-5). The reasons of an unrun test are shown
// otherwise ([`not_run_word_in`]): a spelling this build has no word for keeps its spelling,
// marked unknown (FR judgment 96 on the FX-ENG2 request 1).

fn inconclusive(reason: InconclusiveReason) -> &'static str {
    match reason {
        InconclusiveReason::PausedInWindow => {
            crate::presentation::label("Paused within window", "창 안에서 일시 정지")
        }
        InconclusiveReason::NoSample => crate::presentation::label("No samples", "표본 없음"),
        InconclusiveReason::EdgeStraddle => {
            crate::presentation::label("Straddled boundary", "가장자리에 걸침")
        }
        InconclusiveReason::ObservationGap => {
            crate::presentation::label("Observation gap", "관측 공백")
        }
        InconclusiveReason::TooFewSamples => {
            crate::presentation::label("Insufficient samples", "표본 부족")
        }
        InconclusiveReason::WeakOrigin => crate::presentation::label("Weak evidence", "약한 근거"),
        // An aggregate reading's basis (record version 7, ADR 0061).
        InconclusiveReason::SamplesLost => crate::presentation::label("Samples lost", "표본 잃음"),
        // The person lines (record version 4, FX-ASK1): the fixed words of ux 3.
        InconclusiveReason::NoOperator => {
            StatusWord::NoOperator.text(crate::presentation::language())
        }
        InconclusiveReason::OperatorTimeout => {
            StatusWord::OperatorDidNotAnswerInTime.text(crate::presentation::language())
        }
        other => unreachable!("no word for the reason {other:?} in hbs_cli.md 7.2"),
    }
}

fn not_evaluated(reason: NotEvaluatedReason) -> &'static str {
    not_evaluated_in(crate::presentation::language(), reason)
}

/// The word of why a judging line was not evaluated, in `lang` (7.2): the failure or the error
/// before it, or the end of the run that cut it with that end's word (7.6): a person's stop
/// (FX-ENG2: 미평가(정지)), and every other end (FX-ENG5: 미평가(안전 상태로), ...).
pub(crate) fn not_evaluated_in(lang: Language, reason: NotEvaluatedReason) -> &'static str {
    match reason {
        NotEvaluatedReason::EarlierFailure => lang.label("Previous failure", "앞의 실패"),
        NotEvaluatedReason::EarlierError => lang.label("Previous error", "앞의 오류"),
        // The lines an `operator` without an answer cut (record version 4, FX-ASK1): the word of
        // its cut, the fixed words of ux 3 (7.9).
        NotEvaluatedReason::NoOperator => StatusWord::NoOperator.text(lang),
        NotEvaluatedReason::OperatorTimeout => StatusWord::OperatorDidNotAnswerInTime.text(lang),
        other => match NotRunReason::of_cut_line(other).and_then(|end| end_word_in(lang, end)) {
            Some(word) => word,
            None => unreachable!("no word for the reason {other:?} in hbs_cli.md 7.2"),
        },
    }
}

/// The word of a skip reason (7.2), also the one of the skipped-test line of `hbs check`
/// (20.5 item 3).
pub(crate) fn skipped(reason: SkipReason) -> &'static str {
    match reason {
        SkipReason::NotApplicable => crate::presentation::label("Not applicable", "해당 없음"),
        SkipReason::FeatureMissing => {
            crate::presentation::label("Required feature missing", "필요한 기능 없음")
        }
        other => unreachable!("no word for the reason {other:?} in hbs_cli.md 7.2"),
    }
}

/// The word of a person's stop (record version 2, FX-STOP): the reason of a test it aborted and
/// the name of its own line. Labels, not state words: the person's action of design 7.
fn stop_word(kind: StopKind) -> &'static str {
    match kind {
        StopKind::Stop => crate::presentation::label("Stop", "정지"),
        StopKind::SecondStop => crate::presentation::label("Second stop", "두 번째 정지"),
    }
}

/// The word of why a selected test did not run, in `lang`: the end of the run that came before
/// it (FR judgment D-1: 「정지」/「Stop」; FX-ENG4 for the other ends). Labels, not state words.
/// A reason this build has no word for is shown as unknown with its spelling (ux 3), not
/// dropped: the table grows with the record's.
pub(crate) fn not_run_word_in(lang: Language, reason: NotRunReason) -> String {
    match end_word_in(lang, reason) {
        Some(word) => word.to_owned(),
        None => format!(
            "{} {}",
            StatusWord::ValueUnknownToThisVersion.text(lang),
            reason.as_str()
        ),
    }
}

/// The word of an end of the run, in `lang` (7.6): the reason of a test it left unrun, of a test
/// it cut, of a judging line it cut, and the name of its own line. `None` for a reason this build
/// has no word for.
fn end_word_in(lang: Language, reason: NotRunReason) -> Option<&'static str> {
    Some(match reason {
        NotRunReason::Stopped => lang.label("Stop", "정지"),
        NotRunReason::SafetyRequested => lang.label("Make safe", "안전 상태로"),
        NotRunReason::ControlLost => lang.label("Control lost", "제어 상실"),
        NotRunReason::PortLost => lang.label("Port lost", "포트 상실"),
        NotRunReason::IdleExpired => lang.label("Idle limit expired", "유휴 한계 만료"),
        NotRunReason::PauseExpired => lang.label("Pause limit expired", "일시 정지 한계 만료"),
        NotRunReason::SafePlanUnstored => {
            lang.label("Safety plan not stored", "안전 계획 저장 안 됨")
        }
        NotRunReason::Suspended => lang.label("Suspend", "절전"),
        NotRunReason::IdentityMismatch => lang.label("Identity mismatch", "신원 불일치"),
        NotRunReason::RunError => lang.label("Run error", "실행 오류"),
        // ADR 0058: the tests a run suite's stop left unrun (미평가(묶음 중단)).
        NotRunReason::SuiteStopped => StatusWord::SuiteStopped.text(lang),
        _ => return None,
    })
}

fn not_run_word(reason: NotRunReason) -> String {
    not_run_word_in(crate::presentation::language(), reason)
}

/// The word of an end state that is not confirmed.
pub(super) fn end_state(state: EndState) -> Option<&'static str> {
    end_state_in(crate::presentation::language(), state)
}

/// The word of an end state that is not confirmed, in `lang`: ux 3's fixed words of the
/// channel's end state (FX-END, FX-DOC1 6c: `Commanded (unverifiable)`, not another English).
pub(crate) fn end_state_in(lang: Language, state: EndState) -> Option<&'static str> {
    match state {
        EndState::Confirmed => None,
        EndState::Commanded => Some(lang.label("Commanded (unverifiable)", "지령됨(확인 불가)")),
        EndState::Failed => Some(lang.label("Failed", "실패")),
        EndState::Unknown => Some(lang.label("Unknown", "알 수 없음")),
    }
}

/// The reason of a test an end of the run aborted, in the process's language: the stop's word
/// for a person's stop (정지, 두 번째 정지), the end's word for an end without a line of its own
/// (안전 상태로, 절전, …; FX-END). `None` when no end that the record names cut the test.
fn aborted_by(test: &TestResult) -> Option<String> {
    match (test.cut_by, test.stopped) {
        (Some(NotRunReason::Stopped) | None, Some(kind)) => Some(stop_word(kind).to_owned()),
        (Some(end), _) => Some(not_run_word(end)),
        (None, None) => None,
    }
}

/// The verdict word of one test with its reason, as its line says it: a test an end aborted
/// carries the end as its reason (중단(정지), 중단(안전 상태로)).
fn verdict_word(test: &TestResult) -> String {
    match (test.verdict, aborted_by(test)) {
        (Verdict::Aborted, Some(end)) => {
            crate::console_format!("Aborted ({})", "중단({})", end)
        }
        // ADR 0058: a test its run suite's failed setup kept from running.
        (Verdict::Error, _) if test.suite_setup_failed => crate::console_format!(
            "Error ({})",
            "오류({})",
            StatusWord::SuiteSetupFailed.text(crate::presentation::language())
        ),
        (verdict_of, _) => verdict(verdict_of),
    }
}

/// Where a verdict stands in the order of the verdict axis of ux 3 (통과, 실패, 판정 불가,
/// 미평가, 오류, 건너뜀, 중단, 판정 없음).
fn verdict_rank(verdict: Verdict) -> u8 {
    match verdict {
        Verdict::Pass => 0,
        Verdict::Fail => 1,
        Verdict::Inconclusive(_) => 2,
        Verdict::NotEvaluated(_) => 3,
        Verdict::Error => 4,
        Verdict::Skipped(_) => 5,
        Verdict::Aborted => 6,
        Verdict::NoVerdict => 7,
    }
}

/// What the summary of the runs of several profiles says of one folded record (`hbs_cli.md`
/// 20.7.1): how many tests the record speaks of (each entered test and each selected test the
/// run's end left unrun), and how many have each verdict word, its reason included, as the
/// result lines say them (7.1, 7.2). The words are in the order of the verdict axis of ux 3,
/// the reasons of one verdict in the order they first come; a word no test has is not there.
pub(crate) fn verdict_counts(result: &RunResult) -> (usize, Vec<(String, usize)>) {
    let mut counted: Vec<(u8, String, usize)> = Vec::new();
    let mut count =
        |rank: u8, word: String| match counted.iter_mut().find(|(_, known, _)| *known == word) {
            Some((_, _, n)) => *n += 1,
            None => counted.push((rank, word, 1)),
        };
    for test in &result.tests {
        count(verdict_rank(test.verdict), verdict_word(test));
    }
    for test in &result.not_run {
        count(
            verdict_rank(Verdict::NotEvaluated(NotEvaluatedReason::Stopped)),
            crate::console_format!(
                "Not evaluated ({})",
                "미평가({})",
                not_run_word(test.reason)
            ),
        );
    }
    // A stable sort: the reasons of one verdict keep the order they came in.
    counted.sort_by_key(|(rank, _, _)| *rank);
    let total = result.tests.len() + result.not_run.len();
    let words = counted.into_iter().map(|(_, word, n)| (word, n)).collect();
    (total, words)
}

/// The line of one test: the stage label, the verdict word and the words of a failed file
/// setup, a failed setup and a failed cleanup, in that order, and the title as written.
fn test_line(label: &str, test: &TestResult) -> String {
    let mut words = verdict_word(test);
    if test.file_setup_failed {
        words.push_str(crate::presentation::label(
            ", File setup failed",
            ", 파일 준비 실패",
        ));
    }
    if test.setup_failed {
        words.push_str(crate::presentation::label(", Setup failed", ", 준비 실패"));
    }
    if test.cleanup_failed {
        words.push_str(crate::presentation::label(
            ", Teardown failed",
            ", 정리 실패",
        ));
    }
    format!("[{label}] {words}: {}", test.title)
}

/// The line of one file scope whose setup or cleanup went wrong (`hbs_cli.md` 7.1, row 3):
/// `[<stage>] 파일 <path>: <words>`, the words `파일 준비 실패` and `정리 실패` in that order.
/// `None` for a file scope where nothing went wrong. The path is that of the first test input of
/// the header with the scope's digest; a scope whose digest names no test input (a record this
/// build did not write) is named by its digest, the name the record gives it.
fn file_line(label: &str, file: &FileResult, inputs: &[InputRef]) -> Option<String> {
    let words: Vec<&str> = [
        (
            file.setup_failed,
            crate::presentation::label("File setup failed", "파일 준비 실패"),
        ),
        (
            file.cleanup_failed,
            crate::presentation::label("Teardown failed", "정리 실패"),
        ),
    ]
    .into_iter()
    .filter_map(|(failed, word)| failed.then_some(word))
    .collect();
    if words.is_empty() {
        return None;
    }
    let name = inputs
        .iter()
        .find(|input| input.kind == InputKind::Test && input.input == file.input)
        .map_or(file.input.as_str(), |input| input.path.as_str());
    Some(crate::console_format!(
        "[{label}] File {name}: {}",
        "[{label}] 파일 {name}: {}",
        words.join(", ")
    ))
}

/// The amount of an overrun in the largest unit of time that says its nanoseconds exactly
/// (`hbs_cli.md` "SLOT-C", row 2f): `2 ms`, `1500 us`, `7 ns`.
fn overrun_amount(nanos: u64) -> String {
    for (unit, symbol) in [(1_000_000_000, "s"), (1_000_000, "ms"), (1_000, "us")] {
        if nanos != 0 && nanos.is_multiple_of(unit) {
            return format!("{} {symbol}", nanos / unit);
        }
    }
    format!("{nanos} ns")
}

/// The line of one slot of a test that did not keep its time (record version 6, ADR 0067;
/// `hbs_cli.md` "SLOT-C", row 2f): `[<단계>] 슬롯 시간 넘김: <위치> · <넘긴 양> · <늦은 것>`, the
/// position of its `slot` line in the form of the other lines, the amount, and what was late in
/// ux 3's words. A warning beside the test's line: it changes neither the verdict nor the exit
/// code.
fn slot_overrun_line(
    label: &str,
    step: &hbs_schema::StepRef,
    overrun: &hbs_record::version6::Overrun,
    inputs: &[InputRef],
) -> String {
    use hbs_record::version6::OverrunCause;
    let lang = crate::presentation::language();
    let late = match overrun.cause {
        OverrunCause::Lines => StatusWord::LinesLate,
        OverrunCause::Prepare => StatusWord::NextSlotNotReady,
        OverrunCause::Arrival => StatusWord::ArrivedLate,
        OverrunCause::Paused => StatusWord::Paused,
    };
    format!(
        "[{label}] {}: {} · {} · {}",
        StatusWord::SlotTimeOverrun.text(lang),
        position(step, inputs),
        overrun_amount(overrun.by),
        late.text(lang)
    )
}

/// A selected test the run's end left unrun: 미평가 with its reason, and its title.
fn not_run_line(label: &str, test: &NotRunEvent) -> String {
    crate::console_format!(
        "[{label}] Not evaluated ({}): {}",
        "[{label}] 미평가({}): {}",
        not_run_word(test.reason),
        test.title
    )
}

/// A person's stop the engine accepted, and where it found the run.
fn stop_line(label: &str, stop: &StopEvent, inputs: &[InputRef]) -> String {
    let at = stop.step.as_ref().map_or_else(
        || crate::presentation::label("No position", "위치 없음").to_owned(),
        |step| position(step, inputs),
    );
    format!("[{label}] {}: {at}", stop_word(stop.kind))
}

/// The run's end that has no line of its own (record version 3, FX-END), and where it found the
/// run: the end's word, as the reason of a test it cut or left unrun says it, and the place, or
/// 위치 없음. The same shape as the line of a person's stop.
fn end_line(label: &str, end: &RunEndEvent, inputs: &[InputRef]) -> String {
    let at = end.step.as_ref().map_or_else(
        || crate::presentation::label("No position", "위치 없음").to_owned(),
        |step| position(step, inputs),
    );
    format!("[{label}] {}: {at}", not_run_word(end.reason))
}

/// The error of a node without a verdict line (FR-GAP-7): where, the phase and the cause as the
/// record spells it, and its text when it has one.
fn node_error_line(label: &str, error: &NodeErrorEvent, inputs: &[InputRef]) -> String {
    let cause = match &error.cause.text {
        Some(text) => format!("{} · {text}", error.cause.kind),
        None => error.cause.kind.clone(),
    };
    crate::console_format!(
        "[{label}] Node error: {} ({}: {cause})",
        "[{label}] 노드 오류: {} ({}: {cause})",
        position(&error.step, inputs),
        error.phase.as_str()
    )
}

/// The result lines of a folded record and its header, without their line ends: first the DUT
/// profile the run used (GEN-X-08, once a run), then [`result_lines`], with the run suite's line
/// ([`suite_line`]) before the last line, the run folder's, when the record is a suite's.
pub(crate) fn lines(result: &RunResult, header: &Header, folder: &Path) -> Vec<String> {
    let label = stage(result.source);
    let mut lines = vec![crate::console_format!(
        "[{label}] DUT profile: {}",
        "[{label}] DUT 프로필: {}",
        header.dut.name.as_str()
    )];
    lines.extend(result_lines(
        result,
        header.sim_model.is_some(),
        &header.inputs,
        folder,
    ));
    if let Some(suite) = &header.suite {
        let at = lines.len() - 1;
        lines.insert(at, suite_line(result, &suite.name, &header.inputs));
        // The slots of the suite's setup and teardown that did not keep their time, right after
        // its line (row 2f; round 3 of package SLOT-N2).
        let label = stage(result.source);
        for (k, (step, overrun)) in result
            .suite_scope
            .iter()
            .flat_map(|scope| scope.slot_overruns.iter())
            .enumerate()
        {
            lines.insert(
                at + 1 + k,
                slot_overrun_line(label, step, overrun, &header.inputs),
            );
        }
    }
    lines
}

/// The run suite's line of a suite's record (ADR 0058, `hbs_cli.md` 7.1 row 3a, package
/// SUITE-N2): `[<단계>] 묶음 <이름> · 테스트 <n>[, <판정 낱말> <k>]…`, the counts those of the
/// summary row of several profiles ([`verdict_counts`], 20.7.1), then ` · 묶음 준비 실패` when the
/// suite's setup failed, ` · 묶음 중단: <위치>` when its stop words stopped it (the test that
/// stopped it, as the record's `suite_stop` names it), and ` · 정리 실패` when its teardown
/// failed: ux 3's words, each only when it happened.
pub(crate) fn suite_line(
    result: &RunResult,
    name: &hbs_schema::Name,
    inputs: &[InputRef],
) -> String {
    let label = stage(result.source);
    let (tests, words) = verdict_counts(result);
    let lang = crate::presentation::language();
    let mut line = crate::console_format!(
        "[{label}] Suite {} · tests {tests}",
        "[{label}] 묶음 {} · 테스트 {tests}",
        name.as_str()
    );
    line.extend(
        words
            .iter()
            .map(|(word, count)| format!(", {word} {count}")),
    );
    if result.suite_setup_failed {
        line.push_str(" · ");
        line.push_str(StatusWord::SuiteSetupFailed.text(lang));
    }
    if let Some(stop) = &result.suite_stop {
        line.push_str(" · ");
        line.push_str(StatusWord::SuiteStopped.text(lang));
        line.push_str(": ");
        line.push_str(&position(&stop.step, inputs));
    }
    if result
        .suite_scope
        .as_ref()
        .is_some_and(|scope| scope.cleanup_failed)
    {
        line.push_str(crate::presentation::label(
            " · Teardown failed",
            " · 정리 실패",
        ));
    }
    line
}

/// The result lines of a folded record after the profile's, without their line ends:
/// `DUT 모델 없음` when the run had no model, a line per test, per selected test the run's end
/// left unrun, per file scope whose setup or cleanup went wrong (`inputs` is the header's, which
/// names the test files), per failed cleanup, per node error, per stop, per end without a line of
/// its own (`run_end`, FX-END) and per end state that is not confirmed, each in the fold's order,
/// and last the run folder.
pub(crate) fn result_lines(
    result: &RunResult,
    model: bool,
    inputs: &[InputRef],
    folder: &Path,
) -> Vec<String> {
    let label = stage(result.source);
    let mut lines = Vec::new();
    if let Some(arm) = &result.arm_refusal {
        let reason = arm
            .reason
            .as_ref()
            .map(|detail| match &detail.text {
                Some(text) => format!("{} ({text})", detail.kind),
                None => detail.kind.clone(),
            })
            .unwrap_or_else(|| crate::presentation::label("Not provided", "제공 안 됨").into());
        lines.push(crate::console_format!(
            "[{label}] Arming refused: {reason}",
            "[{label}] 무장 거부: {reason}"
        ));
    }
    if !model && result.source == Source::Simulated {
        lines.push(crate::console_format!(
            "[{label}] No DUT model",
            "[{label}] DUT 모델 없음"
        ));
    }
    for test in &result.tests {
        lines.push(test_line(label, test));
        // Its slots that did not keep their time, right after it (record version 6, row 2f).
        lines.extend(
            test.slot_overruns
                .iter()
                .map(|(step, overrun)| slot_overrun_line(label, step, overrun, inputs)),
        );
        lines.extend(
            test.lines
                .iter()
                .filter_map(|line| unrun_line(label, line, inputs)),
        );
    }
    lines.extend(result.not_run.iter().map(|test| not_run_line(label, test)));
    for file in &result.files {
        for root in [file.setup.as_deref(), file.teardown.as_deref()]
            .into_iter()
            .flatten()
        {
            let mut scopes = vec![root];
            while let Some(scope) = scopes.pop() {
                lines.extend(
                    scope
                        .lines
                        .iter()
                        .filter_map(|line| unrun_line(label, line, inputs)),
                );
                scopes.extend(scope.children.iter().rev());
            }
        }
    }
    for file in &result.files {
        lines.extend(file_line(label, file, inputs));
        // The slots of its setup and teardown that did not keep their time, right after it
        // (row 2f; round 3 of package SLOT-N2).
        lines.extend(
            file.slot_overruns
                .iter()
                .map(|(step, overrun)| slot_overrun_line(label, step, overrun, inputs)),
        );
    }
    for failure in &result.cleanup_failures {
        let location = failure.step.as_ref().map_or_else(
            || crate::console_format!("Record #{}", "기록 #{}", failure.n),
            |step| position(step, inputs),
        );
        lines.push(crate::console_format!(
            "[{label}] Teardown failed: {location} ({})",
            "[{label}] 정리 실패: {location} ({})",
            failure.kind
        ));
    }
    lines.extend(
        result
            .node_errors
            .iter()
            .map(|error| node_error_line(label, error, inputs)),
    );
    lines.extend(
        result
            .stops
            .iter()
            .map(|stop| stop_line(label, stop, inputs)),
    );
    lines.extend(result.ends.iter().map(|end| end_line(label, end, inputs)));
    lines.extend(result.end_states.iter().filter_map(|end| {
        end_state(end.state).map(|word| {
            crate::console_format!(
                "[{label}] End state {} channel {}: {word}",
                "[{label}] 끝 상태 {} 채널 {}: {word}",
                end.role.as_str(),
                end.channel
            )
        })
    }));
    lines.extend(result.session_ends.iter().filter_map(|end| {
        end_state(end.end).map(|word| {
            crate::console_format!(
                "[{label}] Session end {} ({}): {word}",
                "[{label}] 세션 끝 {}({}): {word}",
                end.handle.as_str(),
                end.session_id
            )
        })
    }));
    lines.push(crate::console_format!(
        "Record: {}",
        "기록: {}",
        folder.display()
    ));
    lines
}

fn position(step: &hbs_schema::StepRef, inputs: &[InputRef]) -> String {
    let input = inputs
        .iter()
        .find(|input| input.input == step.input)
        .map_or(step.input.as_str(), |input| input.path.as_str());
    let path = step
        .path
        .iter()
        .map(|segment| segment.as_text())
        .collect::<Vec<_>>()
        .join("/");
    format!("{input}:{} [{path}]", step.line)
}

fn unrun_line(label: &str, line: &hbs_record::LineResult, inputs: &[InputRef]) -> Option<String> {
    let cause = line.blocked_by.as_ref()?;

    Some(crate::console_format!(
        "[{label}] {}: planned {}; cause {}",
        "[{label}] {}: 계획 {}; 원인 {}",
        verdict(line.verdict),
        position(&line.step, inputs),
        position(cause, inputs)
    ))
}

#[cfg(test)]
mod tests {
    //! The words of `hbs_cli.md` 7.1 and 7.2 for every verdict, reason and end state, written
    //! again by hand. The slip each catches: another word, a missing reason, a verdict without a
    //! check called passed, the setup and cleanup words in the other order, and a line for a
    //! confirmed end state. And the words of the file scope (S2-RF-N row r2, the stage-wide
    //! review's honesty-1): a failed file setup on the lines of its tests, and a line for each
    //! file scope whose setup or cleanup went wrong, named by its test file's path.

    use std::path::Path;

    use hbs_record::{
        EndState, EndStateResult, FileResult, InputKind, InputRef, RunResult, TestResult,
    };
    use hbs_schema::{
        Digest, InconclusiveReason, Name, NotEvaluatedReason, ScopeSeg, SkipReason, Source,
        StepRef, Verdict,
    };

    use super::{lines, result_lines};

    fn fake(letter: char) -> Digest {
        Digest::new(&format!("sha256:{}", letter.to_string().repeat(64))).unwrap()
    }

    fn test(verdict: Verdict, setup_failed: bool, cleanup_failed: bool) -> TestResult {
        TestResult {
            step: StepRef {
                input: Digest::new(&format!("sha256:{}", "a".repeat(64))).unwrap(),
                line: 3,
                path: vec![ScopeSeg::File, ScopeSeg::Test(1)],
            },
            title: "전원 켜기".to_owned(),
            verdict,
            checks: 0,
            setup_failed,
            cleanup_failed,
            lines: vec![],
            scopes: vec![],
            engine_released: false,
            file_setup_failed: false,
            stopped: None,
            cut_by: None,
            operator_cut: None,
            slot_overruns: Vec::new(),
            suite_setup_failed: false,
            session_ends: Vec::new(),
            artifacts: Vec::new(),
        }
    }

    fn result(source: Source, tests: Vec<TestResult>, ends: Vec<EndState>) -> RunResult {
        RunResult {
            rehearsal: false,
            control_lost: false,
            arm_refusal: None,
            complete: true,
            refused: false,
            faults: vec![],
            source,
            tests,
            end_states: ends
                .into_iter()
                .map(|state| EndStateResult {
                    role: Name::new("main").unwrap(),
                    channel: "1".to_owned(),
                    state,
                })
                .collect(),
            files: vec![],
            cleanup_failures: Vec::new(),
            attachments: vec![],
            stops: Vec::new(),
            not_run: Vec::new(),
            ends: Vec::new(),
            node_errors: Vec::new(),
            suite_setup_failed: false,
            suite_stop: None,
            suite_scope: None,
            session_ends: Vec::new(),
            session_warnings: Vec::new(),
            artifacts: Vec::new(),
            secrets: None,
        }
    }

    #[test]
    fn every_verdict_has_its_word_and_its_reason() {
        crate::presentation::korean_transcript();
        let cases = [
            (Verdict::Pass, "통과"),
            (Verdict::Fail, "실패"),
            (
                Verdict::Inconclusive(InconclusiveReason::PausedInWindow),
                "판정 불가(창 안에서 일시 정지)",
            ),
            (
                Verdict::Inconclusive(InconclusiveReason::NoSample),
                "판정 불가(표본 없음)",
            ),
            (
                Verdict::Inconclusive(InconclusiveReason::EdgeStraddle),
                "판정 불가(가장자리에 걸침)",
            ),
            (
                Verdict::Inconclusive(InconclusiveReason::ObservationGap),
                "판정 불가(관측 공백)",
            ),
            (
                Verdict::Inconclusive(InconclusiveReason::TooFewSamples),
                "판정 불가(표본 부족)",
            ),
            (
                Verdict::Inconclusive(InconclusiveReason::WeakOrigin),
                "판정 불가(약한 근거)",
            ),
            (
                Verdict::Inconclusive(InconclusiveReason::SamplesLost),
                "판정 불가(표본 잃음)",
            ),
            (
                Verdict::NotEvaluated(NotEvaluatedReason::EarlierFailure),
                "미평가(앞의 실패)",
            ),
            (
                Verdict::NotEvaluated(NotEvaluatedReason::EarlierError),
                "미평가(앞의 오류)",
            ),
            // FX-ENG4 (the FX-ENG2 request 6): a line a person's stop cut.
            (
                Verdict::NotEvaluated(NotEvaluatedReason::Stopped),
                "미평가(정지)",
            ),
            (Verdict::Error, "오류"),
            (
                Verdict::Skipped(SkipReason::NotApplicable),
                "건너뜀(해당 없음)",
            ),
            (
                Verdict::Skipped(SkipReason::FeatureMissing),
                "건너뜀(필요한 기능 없음)",
            ),
            (Verdict::Aborted, "중단"),
            (Verdict::NoVerdict, "판정 없음"),
        ];
        let folder = Path::new(r"C:\기록\20261120T010203Z-00000001");
        for (verdict, word) in cases {
            let shown = result_lines(
                &result(Source::Simulated, vec![test(verdict, false, false)], vec![]),
                true,
                &[],
                folder,
            );
            assert_eq!(
                shown,
                [
                    format!("[시뮬레이션 실행] {word}: 전원 켜기"),
                    r"기록: C:\기록\20261120T010203Z-00000001".to_owned()
                ]
            );
        }
    }

    /// Record version 6 (ADR 0067, row 2f of `hbs_cli.md` "SLOT-C"): each slot of a test that
    /// did not keep its time is a line right after the test's line, in record order: the place of
    /// its `slot` line, the amount in the largest unit that says it exactly, and what was late in
    /// ux 3's words; the test's verdict word stays the pass it is. Catches an overrun shown as a
    /// verdict, an amount rounded (`1.5 ms` for 1500 us) or in nanoseconds, a cause in its record
    /// spelling, and the line put after the other lines of the run.
    #[test]
    fn an_overran_slot_is_a_line_after_its_test() {
        use hbs_record::version6::{Overrun, OverrunCause};
        crate::presentation::korean_transcript();
        let at = |line| StepRef {
            input: fake('a'),
            line,
            path: vec![ScopeSeg::File, ScopeSeg::Test(1), ScopeSeg::Step(1)],
        };
        let mut passed = test(Verdict::Pass, false, false);
        passed.slot_overruns = vec![
            (
                at(6),
                Overrun {
                    by: 2_000_000,
                    cause: OverrunCause::Lines,
                    step: Some(at(10)),
                },
            ),
            (
                at(12),
                Overrun {
                    by: 1_500_000,
                    cause: OverrunCause::Prepare,
                    step: Some(at(14)),
                },
            ),
            (
                at(16),
                Overrun {
                    by: 1_000_000_000,
                    cause: OverrunCause::Arrival,
                    step: None,
                },
            ),
            (
                at(18),
                Overrun {
                    by: 7,
                    cause: OverrunCause::Paused,
                    step: None,
                },
            ),
        ];
        let inputs = [InputRef {
            kind: InputKind::Test,
            path: "tests/gw.hbt".to_owned(),
            input: fake('a'),
        }];
        let shown = result_lines(
            &result(Source::Simulated, vec![passed], vec![]),
            true,
            &inputs,
            Path::new("runs"),
        );
        assert_eq!(
            shown,
            [
                "[시뮬레이션 실행] 통과: 전원 켜기",
                "[시뮬레이션 실행] 슬롯 시간 넘김: tests/gw.hbt:6 [file/test:1/step:1] · 2 ms · 줄이 늦음",
                "[시뮬레이션 실행] 슬롯 시간 넘김: tests/gw.hbt:12 [file/test:1/step:1] · 1500 us · 다음 슬롯 준비가 늦음",
                "[시뮬레이션 실행] 슬롯 시간 넘김: tests/gw.hbt:16 [file/test:1/step:1] · 1 s · 늦게 도착",
                "[시뮬레이션 실행] 슬롯 시간 넘김: tests/gw.hbt:18 [file/test:1/step:1] · 7 ns · 일시 정지",
                "기록: runs",
            ]
        );
        // A slot of a file's setup (round 3 of package SLOT-N2, F5): its line comes right after
        // the file's line, and there is one without a file line too.
        let mut run = result(
            Source::Simulated,
            vec![test(Verdict::Pass, false, false)],
            vec![],
        );
        run.files = vec![hbs_record::FileResult {
            input: fake('a'),
            setup_failed: false,
            cleanup_failed: false,
            engine_released: false,
            slot_overruns: vec![(
                StepRef {
                    input: fake('a'),
                    line: 9,
                    path: vec![
                        ScopeSeg::File,
                        ScopeSeg::Setup,
                        ScopeSeg::Call(4),
                        ScopeSeg::Step(1),
                    ],
                },
                Overrun {
                    by: 2_000_000,
                    cause: OverrunCause::Lines,
                    step: None,
                },
            )],
            setup: None,
            teardown: None,
            session_ends: Vec::new(),
            artifacts: Vec::new(),
        }];
        let shown = result_lines(&run, true, &inputs, Path::new("runs"));
        assert_eq!(
            shown,
            [
                "[시뮬레이션 실행] 통과: 전원 켜기",
                "[시뮬레이션 실행] 슬롯 시간 넘김: tests/gw.hbt:9 [file/setup/call:4/step:1] · 2 ms · 줄이 늦음",
                "기록: runs",
            ]
        );
    }

    #[test]
    fn a_failed_setup_and_a_failed_cleanup_follow_the_verdict_word_in_that_order() {
        crate::presentation::korean_transcript();
        let shown = result_lines(
            &result(
                Source::Simulated,
                vec![
                    test(Verdict::Pass, false, true),
                    test(Verdict::Error, true, false),
                    test(Verdict::Error, true, true),
                ],
                vec![],
            ),
            true,
            &[],
            Path::new("f"),
        );
        assert_eq!(
            shown[..3],
            [
                "[시뮬레이션 실행] 통과, 정리 실패: 전원 켜기",
                "[시뮬레이션 실행] 오류, 준비 실패: 전원 켜기",
                "[시뮬레이션 실행] 오류, 준비 실패, 정리 실패: 전원 켜기",
            ]
        );
    }

    #[test]
    fn an_unrun_group_check_shows_its_planned_position_and_setup_cause() {
        crate::presentation::korean_transcript();
        let mut test = test(Verdict::Error, true, false);
        test.lines.push(hbs_record::LineResult {
            evidence: None,
            notes: Vec::new(),
            step: StepRef {
                input: fake('b'),
                line: 8,
                path: vec![ScopeSeg::File, ScopeSeg::Test(1), ScopeSeg::Call(15)],
            },
            blocked_by: Some(StepRef {
                input: fake('a'),
                line: 5,
                path: vec![ScopeSeg::File, ScopeSeg::Test(1), ScopeSeg::Setup],
            }),
            verdict: Verdict::NotEvaluated(NotEvaluatedReason::EarlierError),
        });
        let inputs = [
            InputRef {
                kind: InputKind::Test,
                path: "case.hbt".into(),
                input: fake('a'),
            },
            InputRef {
                kind: InputKind::Test,
                path: "group.hbt".into(),
                input: fake('b'),
            },
        ];
        let shown = result_lines(
            &result(Source::Simulated, vec![test], vec![]),
            true,
            &inputs,
            Path::new("f"),
        );
        assert_eq!(
            shown[1],
            "[시뮬레이션 실행] 미평가(앞의 오류): 계획 group.hbt:8 [file/test:1/call:15]; 원인 case.hbt:5 [file/test:1/setup]"
        );
    }

    #[test]
    fn bench_end_states_follow_the_tests_and_model_status_belongs_to_simulation() {
        crate::presentation::korean_transcript();
        let shown = result_lines(
            &result(
                Source::Bench,
                vec![test(Verdict::NoVerdict, false, false)],
                vec![
                    EndState::Confirmed,
                    EndState::Commanded,
                    EndState::Failed,
                    EndState::Unknown,
                ],
            ),
            false,
            &[],
            Path::new("f"),
        );
        assert_eq!(
            shown,
            [
                "[벤치 실행] 판정 없음: 전원 켜기",
                "[벤치 실행] 끝 상태 main 채널 1: 지령됨(확인 불가)",
                "[벤치 실행] 끝 상태 main 채널 1: 실패",
                "[벤치 실행] 끝 상태 main 채널 1: 알 수 없음",
                "기록: f",
            ]
        );
    }
    /// A test that did not run because its file's setup failed: `파일 준비 실패` after the
    /// verdict word, before the test's own setup and cleanup words. Slips: the word missing (the
    /// line reads as an error of the body), another word, another place.
    #[test]
    fn a_failed_file_setup_follows_the_verdict_word_of_each_test_it_kept_from_running() {
        crate::presentation::korean_transcript();
        let mut kept = test(Verdict::Error, false, false);
        kept.file_setup_failed = true;
        let mut all = test(Verdict::Error, true, true);
        all.file_setup_failed = true;
        let shown = result_lines(
            &result(Source::Simulated, vec![kept, all], vec![]),
            true,
            &[],
            Path::new("f"),
        );
        assert_eq!(
            shown[..2],
            [
                "[시뮬레이션 실행] 오류, 파일 준비 실패: 전원 켜기",
                "[시뮬레이션 실행] 오류, 파일 준비 실패, 준비 실패, 정리 실패: 전원 켜기",
            ]
        );
    }

    /// A line per file scope whose setup or cleanup went wrong, after the tests and before the
    /// end states, in the fold's order: the path of the first test input with its digest, and a
    /// scope whose digest names no test input by that digest. A scope where nothing went wrong
    /// (an engine release that ended `done` included) has no line. Slips: a cleanup failure of
    /// the file scope that no line shows (the run reads as clean), a line for a clean scope, the
    /// path of a profile with the same digest, the two words in the other order, the lines
    /// elsewhere.
    #[test]
    fn a_file_scope_that_went_wrong_has_its_line_after_the_tests() {
        crate::presentation::korean_transcript();
        let file = |letter, setup_failed, cleanup_failed, engine_released| FileResult {
            setup: None,
            teardown: None,

            input: fake(letter),
            setup_failed,
            cleanup_failed,
            engine_released,
            slot_overruns: Vec::new(),
            session_ends: Vec::new(),
            artifacts: Vec::new(),
        };
        let input = |kind, path: &str, letter| InputRef {
            kind,
            path: path.to_owned(),
            input: fake(letter),
        };
        let mut run = result(
            Source::Simulated,
            vec![test(Verdict::Pass, false, false)],
            vec![EndState::Confirmed, EndState::Unknown],
        );
        run.files = vec![
            file('a', false, true, false),
            file('b', true, false, false),
            file('c', false, false, true),
            file('d', true, true, false),
            file('e', false, true, true),
        ];
        let inputs = [
            input(InputKind::Dut, r"duts\같은 바이트.dut.toml", 'a'),
            input(InputKind::Test, r"tests\a b.hbt", 'a'),
            input(InputKind::Test, r"tests\두번째.hbt", 'a'),
            input(InputKind::Test, r"C:\시험\b.hbt", 'b'),
            input(InputKind::Test, r"tests\c.hbt", 'c'),
            input(InputKind::Test, r"tests\d.hbt", 'd'),
        ];
        let shown = result_lines(&run, true, &inputs, Path::new("f"));
        assert_eq!(
            shown,
            [
                "[시뮬레이션 실행] 통과: 전원 켜기".to_owned(),
                r"[시뮬레이션 실행] 파일 tests\a b.hbt: 정리 실패".to_owned(),
                r"[시뮬레이션 실행] 파일 C:\시험\b.hbt: 파일 준비 실패".to_owned(),
                r"[시뮬레이션 실행] 파일 tests\d.hbt: 파일 준비 실패, 정리 실패".to_owned(),
                format!(
                    "[시뮬레이션 실행] 파일 sha256:{}: 정리 실패",
                    "e".repeat(64)
                ),
                "[시뮬레이션 실행] 끝 상태 main 채널 1: 알 수 없음".to_owned(),
                "기록: f".to_owned(),
            ]
        );
    }

    /// FX-STOP (FR judgment D-1, GEN-X-08, FR-GAP-7): the result lines of a stopped run. First
    /// the DUT profile once; a test the stop aborted with the stop as its reason; a selected test
    /// it left unrun as 미평가(정지); the node error with its place, phase and cause; each stop with
    /// where it found the run, or 위치 없음. The slips each catches: no profile, an aborted test
    /// without its reason (or with the wrong stop), the unrun test missing (the run reads as one
    /// test), the node error silent, a stop without its line or its place.
    #[test]
    fn a_stopped_run_shows_its_profile_its_cut_and_unrun_tests_its_stops_and_node_errors() {
        use hbs_record::{DutRef, Header, RunSelection, Tool};
        use hbs_record::{
            NodeErrorEvent, NodePhase, NotRunEvent, NotRunReason, StopEvent, StopKind,
        };
        use hbs_schema::{ClockName, Detail, Nanos};
        crate::presentation::korean_transcript();
        // The header members the result lines read: the profile, the model, the test input.
        let mut header = Header {
            started_by: None,
            record: hbs_record::RECORD_VERSION,
            protocol: 1,
            tool: Tool {
                name: "hbs".to_owned(),
                version: "0.0.0".to_owned(),
            },
            run: "00000001".to_owned(),
            started_utc: "20261120T010203Z".to_owned(),
            target: Source::Simulated,
            clock: ClockName::Virtual,
            checked: Vec::new(),
            dut: DutRef {
                name: Name::new("board_a").unwrap(),
                input: fake('d'),
            },
            sim_model: Some(fake('e')),
            registry: fake('f'),
            input_digest: fake('c'),
            inputs: vec![InputRef {
                kind: InputKind::Test,
                path: "tests/two.hbt".to_owned(),
                input: fake('a'),
            }],
            path_kinds: Vec::new(),
            roles: Vec::new(),
            flags: Vec::new(),
            packs: Vec::new(),
            units: Vec::new(),
            selection: RunSelection::default(),
            images: Vec::new(),
            arming: None,
            bench: None,
            suite: None,
            secrets: None,
        };
        let at = |line, path: &[ScopeSeg]| StepRef {
            input: fake('a'),
            line,
            path: path.to_vec(),
        };
        let mut cut = test(Verdict::Aborted, false, false);
        cut.stopped = Some(StopKind::SecondStop);
        let mut run = result(Source::Simulated, vec![cut], vec![EndState::Confirmed]);
        run.not_run.push(NotRunEvent {
            step: at(11, &[ScopeSeg::File, ScopeSeg::Test(2)]),
            title: "Second".to_owned(),
            reason: NotRunReason::Stopped,
        });
        run.node_errors.push(NodeErrorEvent {
            step: at(9, &[ScopeSeg::File, ScopeSeg::Test(1)]),
            phase: NodePhase::Repeat,
            cause: Detail {
                kind: "rounds_unbound".to_owned(),
                text: Some("-1".to_owned()),
            },
            value: None,
        });
        for (kind, step) in [
            (
                StopKind::Stop,
                Some(at(5, &[ScopeSeg::File, ScopeSeg::Test(1)])),
            ),
            (StopKind::SecondStop, None),
        ] {
            run.stops.push(StopEvent {
                kind,
                step,
                at: Nanos(0),
                clock: ClockName::Virtual,
            });
        }
        assert_eq!(
            lines(&run, &header, Path::new("f")),
            [
                "[시뮬레이션 실행] DUT 프로필: board_a",
                "[시뮬레이션 실행] 중단(두 번째 정지): 전원 켜기",
                "[시뮬레이션 실행] 미평가(정지): Second",
                "[시뮬레이션 실행] 노드 오류: tests/two.hbt:9 [file/test:1] (repeat: rounds_unbound · -1)",
                "[시뮬레이션 실행] 정지: tests/two.hbt:5 [file/test:1]",
                "[시뮬레이션 실행] 두 번째 정지: 위치 없음",
                "기록: f",
            ]
        );
        // A run without a model says so after the profile, before the tests.
        header.sim_model = None;
        let shown = lines(&run, &header, Path::new("f"));
        assert_eq!(shown[1], "[시뮬레이션 실행] DUT 모델 없음");
    }

    /// FX-ENG4 (the FX-ENG2 requests 1 and 6): the word of each end that leaves a selected test
    /// unrun, in both languages, as `hbs run` shows it after 미평가 / Not evaluated. Slips: a
    /// reason without its word (the line would name no end), the words of another reason, a
    /// word in one language only.
    #[test]
    fn every_end_has_its_word_for_the_tests_it_left_unrun() {
        use hbs_record::NotRunReason as End;
        use hbs_schema::language::Language;
        let words = [
            (End::Stopped, "Stop", "정지"),
            (End::SafetyRequested, "Make safe", "안전 상태로"),
            (End::ControlLost, "Control lost", "제어 상실"),
            (End::PortLost, "Port lost", "포트 상실"),
            (End::IdleExpired, "Idle limit expired", "유휴 한계 만료"),
            (
                End::PauseExpired,
                "Pause limit expired",
                "일시 정지 한계 만료",
            ),
            (
                End::SafePlanUnstored,
                "Safety plan not stored",
                "안전 계획 저장 안 됨",
            ),
            (End::Suspended, "Suspend", "절전"),
            (End::IdentityMismatch, "Identity mismatch", "신원 불일치"),
            (End::RunError, "Run error", "실행 오류"),
        ];
        for (reason, english, korean) in words {
            assert_eq!(super::not_run_word_in(Language::English, reason), english);
            assert_eq!(super::not_run_word_in(Language::Korean, reason), korean);
        }
    }

    /// FX-ENG5 (FR judgment 96 on the FX-END request 3b): a judging line an end of the run cut is
    /// 미평가 with the word of that end, in both languages, the same word as the end's unrun
    /// test; and the line of a test whose verdict is one says it. Slips: a reason without a word
    /// (the console panics on a record of version 3), another word than the end's, one language.
    #[test]
    fn every_end_has_its_word_for_the_lines_it_cut() {
        use hbs_record::NotRunReason as End;
        use hbs_schema::language::Language;
        let words = [
            (NotEvaluatedReason::Stopped, "Stop", "정지"),
            (
                NotEvaluatedReason::SafetyRequested,
                "Make safe",
                "안전 상태로",
            ),
            (NotEvaluatedReason::ControlLost, "Control lost", "제어 상실"),
            (NotEvaluatedReason::PortLost, "Port lost", "포트 상실"),
            (
                NotEvaluatedReason::IdleExpired,
                "Idle limit expired",
                "유휴 한계 만료",
            ),
            (
                NotEvaluatedReason::PauseExpired,
                "Pause limit expired",
                "일시 정지 한계 만료",
            ),
            (
                NotEvaluatedReason::SafePlanUnstored,
                "Safety plan not stored",
                "안전 계획 저장 안 됨",
            ),
            (NotEvaluatedReason::Suspended, "Suspend", "절전"),
            (
                NotEvaluatedReason::IdentityMismatch,
                "Identity mismatch",
                "신원 불일치",
            ),
            (NotEvaluatedReason::RunError, "Run error", "실행 오류"),
        ];
        crate::presentation::korean_transcript();
        for (reason, english, korean) in words {
            assert_eq!(super::not_evaluated_in(Language::English, reason), english);
            assert_eq!(super::not_evaluated_in(Language::Korean, reason), korean);
            let end = End::of_cut_line(reason).unwrap();
            assert_eq!(super::not_run_word_in(Language::Korean, end), korean);
            let shown = result_lines(
                &result(
                    Source::Simulated,
                    vec![test(Verdict::NotEvaluated(reason), false, false)],
                    vec![],
                ),
                true,
                &[],
                Path::new("f"),
            );
            assert_eq!(
                shown[0],
                format!("[시뮬레이션 실행] 미평가({korean}): 전원 켜기")
            );
        }
    }

    /// FX-ENG4: the line of a test an end other than a person's stop left unrun, after the test
    /// it cut, with the end's word. Slips: the unrun test missing from the lines (the run reads
    /// as one test), another word.
    #[test]
    fn a_test_left_unrun_by_any_end_has_its_line() {
        use hbs_record::{NotRunEvent, NotRunReason};
        crate::presentation::korean_transcript();
        let mut run = result(
            Source::Simulated,
            vec![test(Verdict::NoVerdict, false, false)],
            vec![],
        );
        run.not_run.push(NotRunEvent {
            step: StepRef {
                input: fake('a'),
                line: 12,
                path: vec![ScopeSeg::File, ScopeSeg::Test(2)],
            },
            title: "Second".to_owned(),
            reason: NotRunReason::SafetyRequested,
        });
        assert_eq!(
            result_lines(&run, true, &[], Path::new("f")),
            [
                "[시뮬레이션 실행] 판정 없음: 전원 켜기",
                "[시뮬레이션 실행] 미평가(안전 상태로): Second",
                "기록: f",
            ]
        );
    }

    /// FX-END (FX-DOC1 6c): the word of each end state that is not confirmed is ux 3's fixed
    /// word in both languages; a confirmed one has none. Slips: the English
    /// `Commanded (unconfirmed)` (the origin axis's word, not the end state's), a word in one
    /// language only, a line for a confirmed channel.
    #[test]
    fn every_end_state_has_its_fixed_word_in_both_languages() {
        use hbs_schema::language::Language;
        let words = [
            (EndState::Confirmed, None),
            (
                EndState::Commanded,
                Some(("Commanded (unverifiable)", "지령됨(확인 불가)")),
            ),
            (EndState::Failed, Some(("Failed", "실패"))),
            (EndState::Unknown, Some(("Unknown", "알 수 없음"))),
        ];
        for (state, word) in words {
            assert_eq!(
                super::end_state_in(Language::English, state),
                word.map(|(english, _)| english)
            );
            assert_eq!(
                super::end_state_in(Language::Korean, state),
                word.map(|(_, korean)| korean)
            );
        }
    }

    /// FX-END (FR judgment 96 on the FX-ENG4 request 1): an end without a line of its own that
    /// cut the last test. The test is 중단 with the end's word, and the end has its line with
    /// where it found the run (or 위치 없음), after the stops and before the end states; there is
    /// no unrun test. For every such end. Slips: the cut test without its reason (a bare 중단, or
    /// 판정 없음 as before FX-END), the end's line missing (the run reads as one that ended by
    /// itself), another word, the place left out.
    #[test]
    fn an_end_that_cut_the_last_test_is_its_reason_and_has_its_line() {
        use hbs_record::{NotRunReason as End, RunEndEvent};
        use hbs_schema::{ClockName, Nanos};
        crate::presentation::korean_transcript();
        let inputs = [InputRef {
            kind: InputKind::Test,
            path: "tests/two.hbt".to_owned(),
            input: fake('a'),
        }];
        let words = [
            (End::SafetyRequested, "안전 상태로"),
            (End::IdleExpired, "유휴 한계 만료"),
            (End::PauseExpired, "일시 정지 한계 만료"),
            (End::SafePlanUnstored, "안전 계획 저장 안 됨"),
            (End::Suspended, "절전"),
            (End::IdentityMismatch, "신원 불일치"),
            (End::RunError, "실행 오류"),
        ];
        for (reason, word) in words {
            let mut cut = test(Verdict::Aborted, false, false);
            cut.cut_by = Some(reason);
            let mut run = result(Source::Simulated, vec![cut], vec![EndState::Unknown]);
            for step in [
                Some(StepRef {
                    input: fake('a'),
                    line: 5,
                    path: vec![ScopeSeg::File, ScopeSeg::Test(1)],
                }),
                None,
            ] {
                run.ends.push(RunEndEvent {
                    reason,
                    step,
                    at: Nanos(0),
                    clock: ClockName::Virtual,
                });
            }
            assert_eq!(
                result_lines(&run, true, &inputs, Path::new("f")),
                [
                    format!("[시뮬레이션 실행] 중단({word}): 전원 켜기"),
                    format!("[시뮬레이션 실행] {word}: tests/two.hbt:5 [file/test:1]"),
                    format!("[시뮬레이션 실행] {word}: 위치 없음"),
                    "[시뮬레이션 실행] 끝 상태 main 채널 1: 알 수 없음".to_owned(),
                    "기록: f".to_owned(),
                ],
                "{reason:?}"
            );
        }
        // A person's stop keeps its own word, the stop's kind, whichever field says it.
        let mut stopped = test(Verdict::Aborted, false, false);
        stopped.cut_by = Some(End::Stopped);
        stopped.stopped = Some(hbs_record::StopKind::SecondStop);
        assert_eq!(
            result_lines(
                &result(Source::Simulated, vec![stopped], vec![]),
                true,
                &[],
                Path::new("f")
            )[0],
            "[시뮬레이션 실행] 중단(두 번째 정지): 전원 켜기"
        );
    }

    /// ADR 0058: the word of a test a run suite's stop left unrun is ux 3's 묶음 중단 / Suite
    /// stopped, in each language, not the words of a value this version does not know; a test
    /// the suite's failed setup kept from running is 오류(묶음 준비 실패). Catches `suite_stopped`
    /// said as an unknown spelling on the result line 미평가(…), and a bare 오류.
    #[test]
    fn a_suites_unrun_test_has_its_word() {
        use hbs_schema::language::Language;
        crate::presentation::korean_transcript();
        let mut kept = test(Verdict::Error, false, false);
        kept.suite_setup_failed = true;
        assert!(
            result_lines(
                &result(Source::Simulated, vec![kept], vec![]),
                true,
                &[],
                Path::new("f")
            )[0]
            .starts_with("[시뮬레이션 실행] 오류(묶음 준비 실패): "),
        );
        assert_eq!(
            super::not_run_word_in(Language::Korean, hbs_record::NotRunReason::SuiteStopped),
            "묶음 중단"
        );
        assert_eq!(
            super::not_run_word_in(Language::English, hbs_record::NotRunReason::SuiteStopped),
            "Suite stopped"
        );
    }

    /// Package SUITE-N2 (7.1 row 3a): a suite's line names the suite, counts its tests and their
    /// words as the summary row of several profiles does (20.7.1), and says what happened to the
    /// suite only when it happened, in ux 3's words: its failed setup, the test whose verdict
    /// stopped it (its place, as the record's `suite_stop` names it) and its failed teardown.
    /// `lines` puts it before the folder's line, and only for a suite's record. Written here by
    /// hand. Catches the stop's place left out or taken from another test, a word for what did
    /// not happen (a clean suite read as stopped), the counts without the unrun tests, and the
    /// line on a record that is no suite's.
    #[test]
    fn a_suites_line_counts_its_tests_and_says_what_stopped_it() {
        use hbs_record::{NotRunEvent, NotRunReason, version5::SuiteStopEvent};
        use hbs_schema::{ClockName, Nanos, VerdictKind};
        crate::presentation::korean_transcript();
        let failed = test(Verdict::Fail, false, false);
        let step = failed.step.clone();
        let inputs = vec![InputRef {
            kind: InputKind::Test,
            path: "suites/../tests/a.hbt".to_owned(),
            input: step.input.clone(),
        }];
        let name = Name::new("nightly").unwrap();
        let mut run = result(Source::Simulated, vec![failed], vec![]);
        run.not_run = vec![NotRunEvent {
            step: StepRef {
                input: fake('b'),
                line: 3,
                path: vec![ScopeSeg::File, ScopeSeg::Test(1)],
            },
            title: "다음".to_owned(),
            reason: NotRunReason::SuiteStopped,
        }];
        run.suite_stop = Some(SuiteStopEvent {
            step,
            verdict: VerdictKind::Fail,
            at: Nanos(1_000_000_000),
            clock: ClockName::Virtual,
        });
        assert_eq!(
            super::suite_line(&run, &name, &inputs),
            "[시뮬레이션 실행] 묶음 nightly · 테스트 2, 실패 1, 미평가(묶음 중단) 1 · 묶음 중단: suites/../tests/a.hbt:3 [file/test:1]"
        );
        let mut kept = test(Verdict::Error, false, false);
        kept.suite_setup_failed = true;
        let mut failed_setup = result(Source::Bench, vec![kept], vec![]);
        failed_setup.suite_setup_failed = true;
        failed_setup.suite_scope = Some(FileResult {
            input: fake('e'),
            setup_failed: true,
            cleanup_failed: true,
            engine_released: false,
            slot_overruns: Vec::new(),
            setup: None,
            teardown: None,
            session_ends: Vec::new(),
            artifacts: Vec::new(),
        });
        assert_eq!(
            super::suite_line(&failed_setup, &name, &inputs),
            "[벤치 실행] 묶음 nightly · 테스트 1, 오류(묶음 준비 실패) 1 · 묶음 준비 실패 · 정리 실패"
        );
        let clean = result(
            Source::Simulated,
            vec![test(Verdict::Pass, false, false)],
            vec![],
        );
        assert_eq!(
            super::suite_line(&clean, &name, &inputs),
            "[시뮬레이션 실행] 묶음 nightly · 테스트 1, 통과 1"
        );
        let mut header = hbs_record::Header {
            started_by: None,
            record: hbs_record::RECORD_VERSION,
            protocol: 1,
            tool: hbs_record::Tool {
                name: "hbs".to_owned(),
                version: "0.0.0".to_owned(),
            },
            run: "00000001".to_owned(),
            started_utc: "20261202T010203Z".to_owned(),
            target: Source::Simulated,
            clock: ClockName::Virtual,
            checked: Vec::new(),
            dut: hbs_record::DutRef {
                name: Name::new("board_a").unwrap(),
                input: fake('c'),
            },
            sim_model: Some(fake('f')),
            registry: fake('f'),
            input_digest: fake('c'),
            inputs: inputs.clone(),
            path_kinds: Vec::new(),
            roles: Vec::new(),
            flags: Vec::new(),
            packs: Vec::new(),
            units: Vec::new(),
            selection: hbs_record::RunSelection::default(),
            images: Vec::new(),
            arming: None,
            bench: None,
            suite: None,
            secrets: None,
        };
        let shown = lines(&clean, &header, Path::new("f"));
        assert!(
            !shown.iter().any(|line| line.contains("묶음 nightly")),
            "{shown:?}"
        );
        header.suite = Some(hbs_record::version5::SuiteHeader {
            name: name.clone(),
            input: fake('d'),
            stop_on: Vec::new(),
        });
        let shown = lines(&clean, &header, Path::new("f"));
        let last = shown.len() - 1;
        assert_eq!(
            shown[last - 1],
            "[시뮬레이션 실행] 묶음 nightly · 테스트 1, 통과 1"
        );
        assert_eq!(shown[last], "기록: f");
    }
}
