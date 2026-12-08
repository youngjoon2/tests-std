//! FX-UI2e: the one table of the screens' words for a record's facts (`src/words.rs`). The words
//! are written here by hand from `hbs_cli.md` 7.2, 7.5 and 7.6 and ux 3. Each test names the slip
//! it catches.
use super::*;
use hbs_schema::Name;
use hbs_schema::language::Language::{English, Korean};

fn name(text: &str) -> Name {
    Name::new(text).unwrap_or_else(|| panic!("`{text}` is not a name"))
}

/// Every reason of `hbs_cli.md` 7.6 (the order of its table), with its English and Korean.
const ENDS: [(NotRunReason, &str, &str); 10] = [
    (NotRunReason::Stopped, "Stop", "정지"),
    (NotRunReason::SafetyRequested, "Make safe", "안전 상태로"),
    (NotRunReason::ControlLost, "Control lost", "제어 상실"),
    (NotRunReason::PortLost, "Port lost", "포트 상실"),
    (
        NotRunReason::IdleExpired,
        "Idle limit expired",
        "유휴 한계 만료",
    ),
    (
        NotRunReason::PauseExpired,
        "Pause limit expired",
        "일시 정지 한계 만료",
    ),
    (
        NotRunReason::SafePlanUnstored,
        "Safety plan not stored",
        "안전 계획 저장 안 됨",
    ),
    (NotRunReason::Suspended, "Suspend", "절전"),
    (
        NotRunReason::IdentityMismatch,
        "Identity mismatch",
        "신원 불일치",
    ),
    (NotRunReason::RunError, "Run error", "실행 오류"),
];

/// Each end that leaves a selected test unrun has the words of `hbs_cli.md` 7.6 in both
/// languages, as the reason and in the verdict `미평가(<끝>)`. Catches the words FX-UI2d had only
/// for `stopped`: before FX-UI2e every other reason read `이 버전이 모르는 값 safety_requested`.
#[test]
fn every_end_has_its_words_in_both_languages() {
    for (reason, english, korean) in ENDS {
        assert_eq!(not_run_text_in(English, reason), english, "{reason:?}");
        assert_eq!(not_run_text_in(Korean, reason), korean, "{reason:?}");
        assert_eq!(
            not_run_verdict_in(English, reason),
            format!("Not evaluated ({english})")
        );
        assert_eq!(
            not_run_verdict_in(Korean, reason),
            format!("미평가({korean})")
        );
    }
}

/// The verdict words and their reasons (`hbs_cli.md` 7.2): a line a person's stop cut is
/// `미평가(정지)`, and the English keeps the space of ux 3's verdict axis. Catches the reason
/// `stopped` FX-ENG2 added read as `미평가(이 버전이 모르는 값 stopped)` (FX-UI2d request 1).
#[test]
fn every_verdict_has_its_words_and_its_reason() {
    use hbs_schema::{InconclusiveReason as I, NotEvaluatedReason as N, SkipReason as S, Verdict};
    for (verdict, english, korean) in [
        (Verdict::Pass, "Passed", "통과"),
        (Verdict::Fail, "Failed", "실패"),
        (Verdict::Error, "Error", "오류"),
        (Verdict::Aborted, "Aborted", "중단"),
        (Verdict::NoVerdict, "No verdict", "판정 없음"),
        (
            Verdict::Inconclusive(I::PausedInWindow),
            "Indeterminate (Paused within window)",
            "판정 불가(창 안에서 일시 정지)",
        ),
        (
            Verdict::Inconclusive(I::NoSample),
            "Indeterminate (No samples)",
            "판정 불가(표본 없음)",
        ),
        (
            Verdict::Inconclusive(I::EdgeStraddle),
            "Indeterminate (Straddled boundary)",
            "판정 불가(가장자리에 걸침)",
        ),
        (
            Verdict::Inconclusive(I::ObservationGap),
            "Indeterminate (Observation gap)",
            "판정 불가(관측 공백)",
        ),
        (
            Verdict::Inconclusive(I::TooFewSamples),
            "Indeterminate (Insufficient samples)",
            "판정 불가(표본 부족)",
        ),
        (
            Verdict::Inconclusive(I::WeakOrigin),
            "Indeterminate (Weak evidence)",
            "판정 불가(약한 근거)",
        ),
        (
            Verdict::Inconclusive(I::SamplesLost),
            "Indeterminate (Samples lost)",
            "판정 불가(표본 잃음)",
        ),
        (
            Verdict::NotEvaluated(N::EarlierFailure),
            "Not evaluated (Previous failure)",
            "미평가(앞의 실패)",
        ),
        (
            Verdict::NotEvaluated(N::EarlierError),
            "Not evaluated (Previous error)",
            "미평가(앞의 오류)",
        ),
        (
            Verdict::NotEvaluated(N::Stopped),
            "Not evaluated (Stop)",
            "미평가(정지)",
        ),
        (
            Verdict::Skipped(S::NotApplicable),
            "Skipped (Not applicable)",
            "건너뜀(해당 없음)",
        ),
        (
            Verdict::Skipped(S::FeatureMissing),
            "Skipped (Required feature missing)",
            "건너뜀(필요한 기능 없음)",
        ),
        // FX-ASK2: a person line without an answer, in ux 3's fixed words (before the package
        // these read `이 버전이 모르는 값 no_operator`).
        (
            Verdict::Inconclusive(I::NoOperator),
            "Indeterminate (No operator)",
            "판정 불가(운영자 없음)",
        ),
        (
            Verdict::Inconclusive(I::OperatorTimeout),
            "Indeterminate (Operator did not answer in time)",
            "판정 불가(운영자 응답 시간 넘김)",
        ),
        (
            Verdict::NotEvaluated(N::NoOperator),
            "Not evaluated (No operator)",
            "미평가(운영자 없음)",
        ),
        (
            Verdict::NotEvaluated(N::OperatorTimeout),
            "Not evaluated (Operator did not answer in time)",
            "미평가(운영자 응답 시간 넘김)",
        ),
    ] {
        assert_eq!(verdict_text_in(English, verdict), english);
        assert_eq!(verdict_text_in(Korean, verdict), korean);
    }
    // FX-ASK2: the answers of a person line as values, the two without a person in ux 3's words.
    use hbs_record::OperatorAnswer as A;
    for (answer, english, korean) in [
        (A::Yes, "Yes", "예"),
        (A::No, "No", "아니요"),
        (A::Confirmed, "Confirm", "확인"),
        (A::NoOperator, "No operator", "운영자 없음"),
        (
            A::Timeout,
            "Operator did not answer in time",
            "운영자 응답 시간 넘김",
        ),
    ] {
        assert_eq!(person_answer_text_in(English, answer), english);
        assert_eq!(person_answer_text_in(Korean, answer), korean);
    }
    assert_eq!(
        aborted_by_stop_in(Korean, StopKind::SecondStop),
        "중단(두 번째 정지)"
    );
    assert_eq!(
        aborted_by_stop_in(English, StopKind::Stop),
        "Aborted (Stop)"
    );
}

/// The reason of each judging line an end of `hbs_cli.md` 7.6 cut (`hbs_cli.md` 7.8; the stop's
/// of FX-ENG2 and the others of FX-ENG5), in the order of `ENDS`, with its English and Korean.
const CUT_LINES: [(hbs_schema::NotEvaluatedReason, &str, &str); 10] = {
    use hbs_schema::NotEvaluatedReason as N;
    [
        (N::Stopped, "Stop", "정지"),
        (N::SafetyRequested, "Make safe", "안전 상태로"),
        (N::ControlLost, "Control lost", "제어 상실"),
        (N::PortLost, "Port lost", "포트 상실"),
        (N::IdleExpired, "Idle limit expired", "유휴 한계 만료"),
        (
            N::PauseExpired,
            "Pause limit expired",
            "일시 정지 한계 만료",
        ),
        (
            N::SafePlanUnstored,
            "Safety plan not stored",
            "안전 계획 저장 안 됨",
        ),
        (N::Suspended, "Suspend", "절전"),
        (N::IdentityMismatch, "Identity mismatch", "신원 불일치"),
        (N::RunError, "Run error", "실행 오류"),
    ]
};

/// FX-CLEAN (FR judgment 96 on the FX-UI3 request 1): a judging line an end of the run cut is
/// `미평가(<끝>)` with that end's word of `hbs_cli.md` 7.8 in both languages, the words the same
/// end gives the tests it left unrun. Catches `미평가(이 버전이 모르는 값 safety_requested)` of
/// before FX-CLEAN (only `stopped` had words), a word that is not the end's, and a table of its
/// own drifting from the ends'.
#[test]
fn every_end_has_its_words_for_the_lines_it_cut() {
    use hbs_schema::Verdict;
    for ((reason, english, korean), (end, ..)) in CUT_LINES.into_iter().zip(ENDS) {
        let verdict = Verdict::NotEvaluated(reason);
        assert_eq!(
            verdict_text_in(English, verdict),
            format!("Not evaluated ({english})")
        );
        assert_eq!(
            verdict_text_in(Korean, verdict),
            format!("미평가({korean})")
        );
        for lang in [English, Korean] {
            assert_eq!(
                verdict_text_in(lang, verdict),
                not_run_verdict_in(lang, end),
                "{reason:?}"
            );
        }
    }
}

/// What a `let` took its value from (FR-FNA-25): the reading of a role, the command's id and its
/// output, the copied name. Catches a source that says nothing of where the value came from
/// (before FX-UI2e the screens showed no `let` at all) and a command without its output.
#[test]
fn a_let_names_its_source_in_both_languages() {
    for (source, english, korean) in [
        (
            LetSource::Reading {
                role: name("main"),
                reading: name("voltage"),
            },
            "Reading main.voltage",
            "읽기 main.voltage",
        ),
        (
            LetSource::Command {
                command: "demo.spin_sample@1".to_owned(),
                output: name("speed"),
            },
            "Code command demo.spin_sample@1 · Output speed",
            "코드 명령 demo.spin_sample@1 · 출력 speed",
        ),
        (LetSource::From(name("s")), "Name copy $s", "이름 복사 $s"),
    ] {
        assert_eq!(let_source_text_in(English, &source), english);
        assert_eq!(let_source_text_in(Korean, &source), korean);
    }
}

fn input(arg: &str, origin: hbs_schema::Origin, not_known: bool) -> ComputedInput {
    ComputedInput {
        arg: name(arg),
        origin,
        not_known,
    }
}

/// Package CALC-G (ADR 0059, ux 3): a computed value's origin says its inputs' origins, each once
/// in the axis's order whatever the list's order, in both languages; a value computed from plan
/// values only is `계산`; an input that was the 「unknown」 word says so; any other origin is its
/// word, and a list beside it is not read. Catches the bare `계산` of before CALC-G, the list in
/// the record's order (`측정 · 설정값 되읽기`), an origin said twice, the 「unknown」 input left
/// out, and a list made up for a measured value.
#[test]
fn a_computed_origin_names_its_inputs_origins_in_the_axis_order() {
    use hbs_schema::Origin::{CommandedUnconfirmed, Computed, Measured, SetpointReadback, Unknown};
    let measured = [input("a", Measured, false)];
    let two = [
        input("current", Measured, false),
        input("voltage", SetpointReadback, false),
        input("b", Measured, false),
    ];
    let weak = [
        input("a", CommandedUnconfirmed, false),
        input("b", Unknown, false),
    ];
    let not_known = [input("state", SetpointReadback, true)];
    for (origin, inputs, korean, english) in [
        (
            Computed,
            Some(&measured[..]),
            "계산(측정에서)",
            "Computed (from Measurement)",
        ),
        (
            Computed,
            Some(&two[..]),
            "계산(설정값 되읽기 · 측정에서)",
            "Computed (from Setpoint readback · Measurement)",
        ),
        (
            Computed,
            Some(&weak[..]),
            "계산(지령(미확인) · 알 수 없음에서)",
            "Computed (from Commanded (unconfirmed) · Unknown)",
        ),
        (
            Computed,
            Some(&not_known[..]),
            "계산(설정값 되읽기에서) · 근원 값 알 수 없음",
            "Computed (from Setpoint readback) · Input value Unknown",
        ),
        (Computed, Some(&[][..]), "계산", "Computed"),
        (Computed, None, "계산", "Computed"),
        (Measured, None, "측정", "Measurement"),
        (Measured, Some(&measured[..]), "측정", "Measurement"),
    ] {
        assert_eq!(origin_text_in(Korean, origin, inputs), korean);
        assert_eq!(origin_text_in(English, origin, inputs), english);
    }
}

/// Package CALC-G: one input of a computed value is its argument and its origin's word, and the
/// 「unknown」 word it got when the record says so. Catches the argument left out, the origin's
/// spelling (`setpoint_readback`) for its word, and the weak input said like the others.
#[test]
fn each_input_of_a_computed_value_names_its_argument_and_origin() {
    use hbs_schema::Origin::{Measured, SetpointReadback};
    for (input, korean, english) in [
        (input("a", Measured, false), "a · 측정", "a · Measurement"),
        (
            input("state", SetpointReadback, true),
            "state · 설정값 되읽기 · 값 알 수 없음",
            "state · Setpoint readback · Value Unknown",
        ),
    ] {
        assert_eq!(computed_input_text_in(Korean, &input), korean);
        assert_eq!(computed_input_text_in(English, &input), english);
    }
}

/// A refusal of preflight in ux 3's fixed words with its spelling, and a spelling ux 3 has no
/// word for marked unknown with the spelling (FX-DOC1 6e). Catches the bare spelling
/// `cannot-simulate` of before FX-UI2e, and a word made up for `image-missing`.
#[test]
fn a_preflight_refusal_is_in_the_fixed_words_with_its_spelling() {
    for (kind, english, korean) in [
        (
            "cannot-simulate",
            "Cannot simulate · cannot-simulate",
            "시뮬레이션할 수 없음 · cannot-simulate",
        ),
        (
            "dut-model-missing",
            "No DUT model · dut-model-missing",
            "DUT 모델 없음 · dut-model-missing",
        ),
        (
            "driver-not-enabled",
            "Not permitted · driver-not-enabled",
            "허용 안 됨 · driver-not-enabled",
        ),
    ] {
        assert_eq!(preflight_refusal_text_in(English, kind), english);
        assert_eq!(preflight_refusal_text_in(Korean, kind), korean);
    }
}

/// FX-UI3 (FR judgment 96 on the FX-CLI5 request 4): a refusal this version writes that ux 3 has
/// no word for is its spelling alone, as `hbs run`'s line writes it (`hbs_cli.md` 20.9), in
/// both languages; `이 버전이 모르는 값` is kept for a spelling this version does not know.
/// Catches `이 버전이 모르는 값 image-missing` of before FX-UI3 (a spelling this version knows
/// said to be unknown to it), a word made up for one, and an unknown spelling shown bare.
#[test]
fn a_known_refusal_without_a_word_is_its_spelling_and_only_an_unknown_one_is_unknown() {
    for kind in PREFLIGHT_SPELLINGS_WITHOUT_A_WORD {
        for lang in [English, Korean] {
            assert_eq!(preflight_refusal_text_in(lang, kind), kind, "{lang:?}");
        }
    }
    for (kind, word) in [
        ("cannot-simulate", "시뮬레이션할 수 없음"),
        ("dut-model-missing", "DUT 모델 없음"),
        ("driver-not-enabled", "허용 안 됨"),
    ] {
        assert!(
            !PREFLIGHT_SPELLINGS_WITHOUT_A_WORD.contains(&kind),
            "{kind}"
        );
        assert_eq!(
            preflight_refusal_text_in(Korean, kind),
            format!("{word} · {kind}")
        );
    }
    assert_eq!(
        preflight_refusal_text_in(English, "image-missing"),
        "image-missing"
    );
    assert_eq!(
        preflight_refusal_text_in(Korean, "image-missing-later"),
        "이 버전이 모르는 값 image-missing-later"
    );
    assert_eq!(
        preflight_refusal_text_in(English, "image-missing-later"),
        "Value unknown to this version image-missing-later"
    );
}

/// A test of `result` for [`aborted_by_end_in`]: `verdict`, the stop and the end that cut it.
fn cut_test(
    verdict: hbs_schema::Verdict,
    stopped: Option<StopKind>,
    cut_by: Option<NotRunReason>,
) -> TestResult {
    let mut test = hbs_record::fixtures::result_pair().tests[0].clone();
    test.verdict = verdict;
    test.stopped = stopped;
    test.cut_by = cut_by;
    test
}

/// FX-UI3 (FR judgment 96 on the FX-END request 2): a test an end cut is `중단(<끝>)`, the fact
/// `hbs run`'s line 2 says (`hbs_cli.md` 7.7): a person's stop by its kind, an end without a line
/// of its own by its word, both languages. Catches the bare `중단` of before FX-UI3 for an end
/// that is not a stop, a stop's kind taken for the end's word, and words for a test no end cut
/// or one that is not aborted.
#[test]
fn a_test_an_end_cut_is_aborted_with_that_end_as_its_reason() {
    use hbs_schema::Verdict;
    for (reason, english, korean) in ENDS {
        if reason == NotRunReason::Stopped {
            continue;
        }
        let test = cut_test(Verdict::Aborted, None, Some(reason));
        assert_eq!(
            aborted_by_end_in(English, &test).as_deref(),
            Some(format!("Aborted ({english})").as_str())
        );
        assert_eq!(
            aborted_by_end_in(Korean, &test).as_deref(),
            Some(format!("중단({korean})").as_str())
        );
    }
    for (stopped, cut_by, korean) in [
        (
            Some(StopKind::Stop),
            Some(NotRunReason::Stopped),
            "중단(정지)",
        ),
        (
            Some(StopKind::SecondStop),
            Some(NotRunReason::Stopped),
            "중단(두 번째 정지)",
        ),
        // A record of version 2 holds the stop without `cut_by`.
        (Some(StopKind::SecondStop), None, "중단(두 번째 정지)"),
    ] {
        let test = cut_test(Verdict::Aborted, stopped, cut_by);
        assert_eq!(aborted_by_end_in(Korean, &test).as_deref(), Some(korean));
    }
    assert_eq!(
        aborted_by_end_in(Korean, &cut_test(Verdict::Aborted, None, None)),
        None
    );
    assert_eq!(
        aborted_by_end_in(
            Korean,
            &cut_test(Verdict::Pass, None, Some(NotRunReason::SafetyRequested))
        ),
        None
    );
}

/// SUITE-G (ADR 0058, ux 3's row 「실행 묶음」): a test of a suite whose setup failed is
/// `오류(묶음 준비 실패)` / `Error (Suite setup failed)`, an end that aborted a test keeps its own
/// words, and a test of no such fact has none; the suite's stop is `묶음 중단 · <판정>`; the
/// panel's end fact counts the tests the suite's stop left unrun, and only those. Catches the
/// reason dropped (a bare `오류`), the suite's words written by hand elsewhere in another
/// spelling than ux 3's, and an unrun test of another end counted as the suite's.
#[test]
fn the_suites_words_are_ux_3s_in_both_languages() {
    use hbs_schema::{Verdict, VerdictKind};
    let mut failed = cut_test(Verdict::Error, None, None);
    failed.suite_setup_failed = true;
    assert_eq!(
        test_verdict_reason_in(English, &failed).as_deref(),
        Some("Error (Suite setup failed)")
    );
    assert_eq!(
        test_verdict_reason_in(Korean, &failed).as_deref(),
        Some("오류(묶음 준비 실패)")
    );
    let cut = cut_test(Verdict::Aborted, None, Some(NotRunReason::SafetyRequested));
    assert_eq!(
        test_verdict_reason_in(Korean, &cut).as_deref(),
        Some("중단(안전 상태로)")
    );
    assert_eq!(
        test_verdict_reason_in(Korean, &cut_test(Verdict::Error, None, None)),
        None
    );
    assert_eq!(
        suite_stop_text_in(Korean, VerdictKind::Fail),
        "묶음 중단 · 실패"
    );
    assert_eq!(
        suite_stop_text_in(English, VerdictKind::Inconclusive),
        "Suite stopped · Indeterminate"
    );
    let unrun = |reason| hbs_record::NotRunEvent {
        step: cut.step.clone(),
        title: "T".into(),
        reason,
    };
    let left = [
        unrun(NotRunReason::SuiteStopped),
        unrun(NotRunReason::Stopped),
        unrun(NotRunReason::SuiteStopped),
    ];
    assert_eq!(
        suite_stopped_text_in(Korean, &left).as_deref(),
        Some("미평가(묶음 중단) · 2")
    );
    assert_eq!(
        suite_stopped_text_in(English, &left).as_deref(),
        Some("Not evaluated (Suite stopped) · 2")
    );
    assert_eq!(suite_stopped_text_in(Korean, &left[1..2]), None);
}

/// Package SLOT-G (ADR 0067; ux 3 「슬롯」): the words of a slot that overran, with each cause of
/// the record's table, the place of a line of an ordered expectation and how late an end read
/// asked, in both languages. Catches a cause said with another one's word, an amount rounded or
/// in another unit than the screens' (`1.5 ms`, not `1500 us`), the warning folded into a verdict
/// word, the place written as the record line's number, and a zero lateness left out.
#[test]
fn the_slot_words_are_ux_3_s() {
    use hbs_record::version6::{Overrun, OverrunCause};
    let overrun = |by, cause| Overrun {
        by,
        cause,
        step: None,
    };
    for (cause, by, english, korean) in [
        (
            OverrunCause::Lines,
            2_000_000,
            "Slot time overrun · 2 ms · Lines late",
            "슬롯 시간 넘김 · 2 ms · 줄이 늦음",
        ),
        (
            OverrunCause::Prepare,
            1_500_000,
            "Slot time overrun · 1.5 ms · Next slot not ready",
            "슬롯 시간 넘김 · 1.5 ms · 다음 슬롯 준비가 늦음",
        ),
        (
            OverrunCause::Arrival,
            130,
            "Slot time overrun · 130 ns · Arrived late",
            "슬롯 시간 넘김 · 130 ns · 늦게 도착",
        ),
        (
            OverrunCause::Paused,
            3_000_000_000,
            "Slot time overrun · 3 s · Paused",
            "슬롯 시간 넘김 · 3 s · 일시 정지",
        ),
    ] {
        assert_eq!(slot_overrun_text_in(English, &overrun(by, cause)), english);
        assert_eq!(slot_overrun_text_in(Korean, &overrun(by, cause)), korean);
    }
    assert_eq!(event_ordinal_text_in(Korean, 2), "2번째 사건");
    assert_eq!(event_ordinal_text_in(English, 12), "Event 12");
    assert_eq!(
        end_read_late_text_in(Korean, 2_000_000),
        "끝 읽기 · E 뒤 2 ms에 요청"
    );
    assert_eq!(
        end_read_late_text_in(English, 0),
        "End read · Requested 0 ns after E"
    );
}

/// Package UXR-RUN2 (`ux.md` 7 「판정 행과 실패 훑기」): the one-line meaning of each verdict word
/// is the glossary's (chapter 3, its 「한 줄 뜻」 column, read here from the glossary itself) in
/// Korean, with an English pair of its own; the two suite reasons are the glossary's too, without
/// the leading `…의 이유:` and the code marks. `미평가` of a line an end of the run cut has the
/// row 「미평가(끝의 낱말)」 (package UXR-FIN2), never the earlier failure's. Catches a meaning that
/// drifted from the glossary, an English half left Korean or empty, a stop's line told it did not
/// run because of a failure, and a cut line shown with no meaning.
#[test]
fn the_meanings_of_the_verdict_words_are_the_glossarys_in_both_languages() {
    use hbs_schema::{NotEvaluatedReason as N, SkipReason as S};
    let glossary = include_str!("../../../../docs/spec/glossary.md");
    let meaning_of = |word: &str| -> String {
        glossary
            .lines()
            .find_map(|line| {
                let cells: Vec<&str> = line.split('|').map(str::trim).collect();
                (cells.len() > 5 && cells[2] == word).then(|| cells[4].to_owned())
            })
            .unwrap_or_else(|| panic!("no glossary row of {word}"))
    };
    for (verdict, word) in [
        (Verdict::Pass, "통과"),
        (Verdict::Fail, "실패"),
        (Verdict::Inconclusive(I::NoSample), "판정 불가(이유)"),
        (Verdict::NotEvaluated(N::EarlierFailure), "미평가(이유)"),
        (Verdict::NotEvaluated(N::EarlierError), "미평가(이유)"),
        (Verdict::Error, "오류"),
        (Verdict::Skipped(S::NotApplicable), "건너뜀(이유)"),
        (Verdict::Aborted, "중단"),
        (Verdict::NoVerdict, "판정 없음"),
    ] {
        let korean = verdict_meaning_in(Korean, verdict)
            .unwrap_or_else(|| panic!("{verdict:?} has no meaning"));
        assert_eq!(korean, meaning_of(word), "{verdict:?}");
        let english = verdict_meaning_in(English, verdict).unwrap_or_default();
        assert!(
            !english.is_empty() && english.is_ascii(),
            "{verdict:?}: {english}"
        );
    }
    // A line an end of the run or an `operator` line without an answer cut has the row
    // 「미평가(끝의 낱말)」 (contract tidy UXR-C3, package UXR-FIN2), without the code marks.
    let cut_meaning = meaning_of("미평가(끝의 낱말)").replace('`', "");
    for cut in [
        N::Stopped,
        N::SafetyRequested,
        N::ControlLost,
        N::PortLost,
        N::IdleExpired,
        N::NoOperator,
        N::OperatorTimeout,
    ] {
        assert_eq!(
            verdict_meaning_in(Korean, Verdict::NotEvaluated(cut)),
            Some(cut_meaning.as_str()),
            "{cut:?}"
        );
        let english = verdict_meaning_in(English, Verdict::NotEvaluated(cut)).unwrap_or_default();
        assert!(
            english.is_ascii() && english.contains("not because of an earlier failure"),
            "{cut:?}: {english}"
        );
    }
    for (meaning, word, label) in [
        (
            suite_stopped_meaning_in as fn(_) -> &'static str,
            "묶음 중단",
            "미평가의 이유: ",
        ),
        (
            suite_setup_failed_meaning_in,
            "묶음 준비 실패",
            "오류의 이유: ",
        ),
    ] {
        let glossary = meaning_of(word);
        let glossary = glossary
            .strip_prefix(label)
            .unwrap_or_else(|| panic!("{word}: {glossary}"))
            .replace('`', "");
        assert_eq!(meaning(Korean), glossary, "{word}");
        assert!(meaning(English).is_ascii() && !meaning(English).is_empty());
    }
}
