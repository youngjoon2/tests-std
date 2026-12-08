//! FX-UI2b (judgment 96): the words of a verdict's reason (FR-UXB-11) and of a recorded time
//! and place (FR-UXB-26).
use super::*;
use hbs_schema::{InconclusiveReason, NotEvaluatedReason, SkipReason};
use hbs_ui::UiLanguage::{English, Korean};

/// Catches the record spelling (`paused_in_window`) on the screen and an English word glued to
/// its parenthesis (`Indeterminate(…)`): the reason is in the screen's words, as `hbs run`
/// writes it, and the English form has its space.
#[test]
fn a_verdict_reason_is_in_the_screen_language_and_english_keeps_its_space() {
    for (given, korean, english) in [
        (
            Verdict::Inconclusive(InconclusiveReason::PausedInWindow),
            "판정 불가(창 안에서 일시 정지)",
            "Indeterminate (Paused within window)",
        ),
        (
            Verdict::Inconclusive(InconclusiveReason::WeakOrigin),
            "판정 불가(약한 근거)",
            "Indeterminate (Weak evidence)",
        ),
        (
            Verdict::NotEvaluated(NotEvaluatedReason::EarlierFailure),
            "미평가(앞의 실패)",
            "Not evaluated (Previous failure)",
        ),
        (
            Verdict::Skipped(SkipReason::NotApplicable),
            "건너뜀(해당 없음)",
            "Skipped (Not applicable)",
        ),
        (
            Verdict::Skipped(SkipReason::FeatureMissing),
            "건너뜀(필요한 기능 없음)",
            "Skipped (Required feature missing)",
        ),
        (
            Verdict::NotEvaluated(NotEvaluatedReason::Stopped),
            "미평가(정지)",
            "Not evaluated (Stop)",
        ),
        (Verdict::Pass, "통과", "Passed"),
    ] {
        assert_eq!(verdict(Korean, given).0, korean);
        assert_eq!(verdict(English, given).0, english);
    }
}

/// FX-UI2e (FX-RES request 2): the row's words of every verdict are the one table's,
/// `hbs_runs::verdict_text_in`, which the run panel's counts use too. Catches a copy of the table
/// in this view that lacks a reason the other has (before FX-UI2e `stopped` read
/// `미평가(이 버전이 모르는 값 stopped)` here and `미평가(정지)` nowhere).
#[test]
fn the_rows_verdict_words_are_the_one_tables() {
    use hbs_schema::language::Language;
    use hbs_schema::{InconclusiveReason as I, NotEvaluatedReason as N, SkipReason as S};
    for given in [
        Verdict::Pass,
        Verdict::Fail,
        Verdict::Error,
        Verdict::Aborted,
        Verdict::NoVerdict,
        Verdict::Inconclusive(I::PausedInWindow),
        Verdict::Inconclusive(I::NoSample),
        Verdict::Inconclusive(I::EdgeStraddle),
        Verdict::Inconclusive(I::ObservationGap),
        Verdict::Inconclusive(I::TooFewSamples),
        Verdict::Inconclusive(I::WeakOrigin),
        Verdict::Inconclusive(I::SamplesLost),
        Verdict::NotEvaluated(N::EarlierFailure),
        Verdict::NotEvaluated(N::EarlierError),
        Verdict::NotEvaluated(N::Stopped),
        Verdict::Skipped(S::NotApplicable),
        Verdict::Skipped(S::FeatureMissing),
    ] {
        for (ui, model) in [(Korean, Language::Korean), (English, Language::English)] {
            assert_eq!(
                verdict(ui, given).0,
                hbs_runs::verdict_text_in(model, given),
                "{given:?}"
            );
        }
    }
}

/// Catches a recorded time left as a bare count of nanoseconds, a span whose ends are in two
/// units, an unknown start shown as zero and a line without its file.
#[test]
fn recorded_times_read_in_one_unit_and_a_line_names_its_file() {
    assert_eq!(
        span_text(Korean, Some(200_000_000), 1_000_000_000),
        "0.2..1 s"
    );
    assert_eq!(span_text(Korean, None, 300_000_000), "알 수 없음..300 ms");
    assert_eq!(span_text(English, None, 300_000_000), "Unknown..300 ms");
    assert_eq!(nanos_text(1_500_000_000), "1.5 s");
    assert_eq!(
        line_place(Korean, Some("group.hbt"), 12),
        "group.hbt · 12줄"
    );
    assert_eq!(
        line_place(English, Some("group.hbt"), 12),
        "group.hbt · line 12"
    );
    assert_eq!(line_place(Korean, None, 12), "파일 알 수 없음 · 12줄");
}

/// Review I4 (package UXR-L2, `ux.md` 13.1): a result row's detail is its spelling, then the
/// engine side's words as the record holds them after the engine's raw marker, in each language;
/// a detail without words is its spelling alone. Catches the words shown bare after the
/// spelling (`kind · text`, before UXR-L2), a marker in one language only, and a marker on a
/// detail that has no words.
#[test]
fn a_rows_engine_detail_carries_the_engine_marker_in_each_language() {
    let worded = Detail {
        kind: "arming_checks".into(),
        text: Some("EXAMPLE watchdog armed state was not confirmed".into()),
    };
    assert_eq!(
        detail(English, &worded),
        "arming_checks · Engine raw text: EXAMPLE watchdog armed state was not confirmed"
    );
    assert_eq!(
        detail(Korean, &worded),
        "arming_checks · 엔진 원문: EXAMPLE watchdog armed state was not confirmed"
    );
    let bare = Detail {
        kind: "arming_checks".into(),
        text: None,
    };
    assert_eq!(detail(English, &bare), "arming_checks");
    assert_eq!(detail(Korean, &bare), "arming_checks");
}

/// Package UXR-RUN (contract change UXR-C2, `ux.md` 7): the history row's date and minute come
/// from the header's `YYYYMMDDThhmmssZ`, a time of another form is shown as written; its test
/// file is the first test file's name with the count of the others, or a suite's file name.
/// Catches a row without its date, a time made up for an unreadable one, the second file of a
/// run dropped without a count, and a suite run named by its first entry.
#[test]
fn the_history_rows_time_and_test_file() {
    use hbs_record::InputKind as K;
    assert_eq!(history_time("20260102T160500Z"), "2026-01-02 16:05");
    assert_eq!(history_time("2026-01-02"), "2026-01-02");
    assert_eq!(history_time("2026010XT160500Z"), "2026010XT160500Z");
    let one = [(K::Dut, "duts/a.dut.toml"), (K::Test, "tests/boot.hbt")];
    assert_eq!(
        history_file_of(Korean, one.iter().copied()).as_deref(),
        Some("boot.hbt")
    );
    let two = [
        (K::Test, "tests/pair_a.hbt"),
        (K::Test, "tests/pair_b.hbt"),
        (K::Test, "tests/pair_c.hbt"),
    ];
    assert_eq!(
        history_file_of(Korean, two.iter().copied()).as_deref(),
        Some("pair_a.hbt 외 2개")
    );
    assert_eq!(
        history_file_of(English, two.iter().copied()).as_deref(),
        Some("pair_a.hbt and 2 more")
    );
    let suite = [
        (K::Suite, "suites/night.suite.toml"),
        (K::Test, "tests/a.hbt"),
    ];
    assert_eq!(
        history_file_of(English, suite.iter().copied()).as_deref(),
        Some("night.suite.toml")
    );
    assert_eq!(
        history_file_of(English, [(K::Dut, "a")].iter().copied()),
        None
    );
}
