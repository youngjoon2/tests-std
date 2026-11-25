//! FX-MRG3: a refused start reads in the window's language. The engine's words (FX-CLI3's
//! `NotStarted::words`, wire `reason {en, ko}`) are shown in that language; without them the
//! English window has only the model's own words from the kind and its data, never the
//! engine's Korean `message`.
use hbs_engine_client::{Known, NotStarted, RefusalData, Target};
use hbs_runs::{EndCause, ResultsError, RunOutcome};
use hbs_schema::language::Language;
use hbs_wire::control::ErrorReason;

const EXPECTED: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const ACTUAL: &str = "5c5bb3a587f9515af067c979bde5e8f842d471613428ae4fe8427e425fb6b5fc";

fn refused(reason: RefusalData, message: &str, words: Option<[&str; 2]>) -> RunOutcome {
    RunOutcome {
        cause: EndCause::Refused(NotStarted {
            target: Known::Known(Target::Simulated),
            reason,
            message: message.into(),
            words: words.map(|[english, korean]| {
                Box::new(ErrorReason {
                    english: english.into(),
                    korean: korean.into(),
                })
            }),
        }),
        exit: None,
        results: Err(ResultsError::NoRecord),
    }
}

fn has_hangul(text: &str) -> bool {
    text.chars().any(|c| ('\u{AC00}'..='\u{D7A3}').contains(&c))
}

/// Each case: the refusal, then its text in an English and in a Korean window.
fn cases() -> Vec<(&'static str, RunOutcome, &'static str, &'static str)> {
    vec![
        (
            "usage with the engine's words",
            refused(
                RefusalData::Usage {
                    detail: "tests or output parent is empty".into(),
                },
                "hbs: 엔진 제어: 쓸 수 없음(테스트나 출력 부모 폴더가 비었다)",
                Some([
                    "hbs: Engine control: Unavailable (tests or output parent is empty)",
                    "hbs: 엔진 제어: 쓸 수 없음(테스트나 출력 부모 폴더가 비었다)",
                ]),
            ),
            "Engine detail · tests or output parent is empty · Engine text · hbs: Engine control: Unavailable (tests or output parent is empty)",
            "엔진 세부 원문 · tests or output parent is empty · 엔진 원문 · hbs: 엔진 제어: 쓸 수 없음(테스트나 출력 부모 폴더가 비었다)",
        ),
        (
            "load with the engine's words",
            refused(
                RefusalData::Load {
                    path: Some("*".into()),
                    detail: "EXAMPLE system words".into(),
                },
                "hbs: tests/example.hbt: 파일을 읽지 못했다: EXAMPLE system words",
                Some([
                    "hbs: tests/example.hbt: could not read file: EXAMPLE system words",
                    "hbs: tests/example.hbt: 파일을 읽지 못했다: EXAMPLE system words",
                ]),
            ),
            "Engine detail · EXAMPLE system words · Engine text · hbs: tests/example.hbt: could not read file: EXAMPLE system words",
            "엔진 세부 원문 · EXAMPLE system words · 엔진 원문 · hbs: tests/example.hbt: 파일을 읽지 못했다: EXAMPLE system words",
        ),
        (
            // The Korean window shows the words, not `message`: the two differ here only so that
            // the choice is seen (the engine writes the same Korean text in both).
            "words that differ from the message",
            refused(
                RefusalData::Usage {
                    detail: "invalid tag: fast run".into(),
                },
                "EXAMPLE 엔진의 message",
                Some(["EXAMPLE engine words", "EXAMPLE 엔진의 두 언어 글"]),
            ),
            "Engine detail · invalid tag: fast run · Engine text · EXAMPLE engine words",
            "엔진 세부 원문 · invalid tag: fast run · 엔진 원문 · EXAMPLE 엔진의 두 언어 글",
        ),
        (
            "digest mismatch without words",
            refused(
                RefusalData::DigestMismatch {
                    path: Some("*".into()),
                    expected: EXPECTED.into(),
                    actual: ACTUAL.into(),
                },
                "hbs: tests/s1_boot.hbt: 다이제스트가 다르다: 기대 aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa, 읽은 바이트 5c5bb3a587f9515af067c979bde5e8f842d471613428ae4fe8427e425fb6b5fc",
                None,
            ),
            "Input digest mismatch · * · aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa / 5c5bb3a587f9515af067c979bde5e8f842d471613428ae4fe8427e425fb6b5fc",
            "입력 해시 불일치 · * · aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa / 5c5bb3a587f9515af067c979bde5e8f842d471613428ae4fe8427e425fb6b5fc · 엔진 원문 · hbs: tests/s1_boot.hbt: 다이제스트가 다르다: 기대 aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa, 읽은 바이트 5c5bb3a587f9515af067c979bde5e8f842d471613428ae4fe8427e425fb6b5fc",
        ),
        (
            "busy without words",
            refused(
                RefusalData::Busy {
                    run: "EXAMPLE0001".into(),
                },
                "hbs: 실행 중인 테스트가 있다",
                None,
            ),
            "Run in progress · EXAMPLE0001",
            "실행 중인 테스트가 있음 · EXAMPLE0001 · 엔진 원문 · hbs: 실행 중인 테스트가 있다",
        ),
        (
            // An engine of an earlier version sends no words for any kind.
            "usage without words",
            refused(
                RefusalData::Usage {
                    detail: "an input path is empty".into(),
                },
                "hbs: 엔진 제어: 쓸 수 없음(입력 경로가 비었다)",
                None,
            ),
            "Engine detail · an input path is empty",
            "엔진 세부 원문 · an input path is empty · 엔진 원문 · hbs: 엔진 제어: 쓸 수 없음(입력 경로가 비었다)",
        ),
    ]
}

#[test]
fn a_refused_start_reads_in_the_window_language_with_and_without_the_engines_words() {
    for (case, outcome, english, korean) in cases() {
        let shown = Language::ALL.map(|lang| outcome.message_in(lang));
        assert_eq!(shown, [english, korean], "{case}");
        // The English window has no Korean at all: the hand details and words are English.
        assert!(!has_hangul(&shown[0]), "{case}: {}", shown[0]);
        let EndCause::Refused(refusal) = &outcome.cause else {
            panic!("{case}: expected a refused start")
        };
        assert!(!shown[0].contains(&refusal.message), "{case}");
    }
}
