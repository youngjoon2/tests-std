//! The result lines on stdout (`hbs_cli.md` 7.1, 7.2): a projection of the record read back and
//! folded, with the fixed words of `spec/ux.md` 3.

use std::path::Path;

use hbs_record::{EndState, FileResult, InputKind, InputRef, RunResult, TestResult};
use hbs_schema::{InconclusiveReason, NotEvaluatedReason, SkipReason, Source, Verdict};

/// The stage label of a result's source.
fn stage(source: Source) -> &'static str {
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
// reads only the spellings of this build), and so is every skip reason of a plan this build's
// `hbs_plan` builds (`hbs check`), so the last arm is a broken invariant (ER-5).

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
        other => unreachable!("no word for the reason {other:?} in hbs_cli.md 7.2"),
    }
}

fn not_evaluated(reason: NotEvaluatedReason) -> &'static str {
    match reason {
        NotEvaluatedReason::EarlierFailure => {
            crate::presentation::label("Previous failure", "앞의 실패")
        }
        NotEvaluatedReason::EarlierError => {
            crate::presentation::label("Previous error", "앞의 오류")
        }
        other => unreachable!("no word for the reason {other:?} in hbs_cli.md 7.2"),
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

/// The word of an end state that is not confirmed.
pub(super) fn end_state(state: EndState) -> Option<&'static str> {
    match state {
        EndState::Confirmed => None,
        EndState::Commanded => Some(crate::presentation::label(
            "Commanded (unconfirmed)",
            "지령됨(확인 불가)",
        )),
        EndState::Failed => Some(crate::presentation::label("Failed", "실패")),
        EndState::Unknown => Some(crate::presentation::label("Unknown", "알 수 없음")),
    }
}

/// The line of one test: the stage label, the verdict word and the words of a failed file
/// setup, a failed setup and a failed cleanup, in that order, and the title as written.
fn test_line(label: &str, test: &TestResult) -> String {
    let mut words = verdict(test.verdict);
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

/// The result lines of a folded record, without their line ends: `DUT 모델 없음` when the run
/// had no model, a line per test, per file scope whose setup or cleanup went wrong (`inputs` is
/// the header's, which names the test files) and per end state that is not confirmed, each in
/// the fold's order, and last the run folder.
pub(crate) fn lines(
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
        lines.extend(
            test.lines
                .iter()
                .filter_map(|line| unrun_line(label, line, inputs)),
        );
    }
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
    lines.extend(
        result
            .files
            .iter()
            .filter_map(|file| file_line(label, file, inputs)),
    );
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

    use super::lines;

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
                Verdict::NotEvaluated(NotEvaluatedReason::EarlierFailure),
                "미평가(앞의 실패)",
            ),
            (
                Verdict::NotEvaluated(NotEvaluatedReason::EarlierError),
                "미평가(앞의 오류)",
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
            let shown = lines(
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

    #[test]
    fn a_failed_setup_and_a_failed_cleanup_follow_the_verdict_word_in_that_order() {
        crate::presentation::korean_transcript();
        let shown = lines(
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
        let shown = lines(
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
        let shown = lines(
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
        let shown = lines(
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
        let shown = lines(&run, true, &inputs, Path::new("f"));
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
}
