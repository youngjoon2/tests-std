//! FX-MRG3: a refused start reads in the window's language. The engine's words (FX-CLI3's
//! `NotStarted::words`, wire `reason {en, ko}`) are shown in that language; without them the
//! English window has only the model's own words from the kind and its data, never the
//! engine's Korean `message`.
use hbs_engine_client::{ClientError, EngineEnd, Known, NotStarted, RefusalData, Target};
use hbs_runs::{EndCause, ResultsError, RunOutcome};
use hbs_schema::language::Language;
use hbs_wire::control::ErrorReason;
use std::sync::Arc;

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

/// The project the AI operation of these hand cases has open, by its final name.
const PROJECT: &str = r"\\?\C:\EXAMPLE\project";

/// An AI operation's way of naming a host location in these cases: below [`PROJECT`] by its path
/// from there, any other by `ROLE`.
fn place(path: &std::path::Path) -> String {
    path.strip_prefix(PROJECT).map_or_else(
        |_| "ROLE".to_owned(),
        |relative| relative.display().to_string(),
    )
}

/// Each end that carries the engine's words, with the system's text it keeps.
fn engine_ends() -> Vec<(&'static str, EndCause, &'static str)> {
    let digest = |reason| {
        EndCause::Refused(NotStarted {
            target: Known::Known(Target::Simulated),
            reason,
            message: format!(
                r"hbs: {PROJECT}\tests\a.hbt: 다이제스트가 다르다: 기대 {EXPECTED}, 읽은 바이트 {ACTUAL}"
            ),
            words: None,
        })
    };
    let store = r"C:\EXAMPLE\machine\trust.json";
    let machine = EndCause::Refused(NotStarted {
        target: Known::Known(Target::Simulated),
        reason: RefusalData::Load {
            path: None,
            detail: format!(
                r#"Machine(Io {{ file: "{}", operation: "read", detail: "EXAMPLE system text" }})"#,
                store.replace('\\', r"\\")
            ),
        },
        message: format!("{store}: read: EXAMPLE system text"),
        words: Some(Box::new(ErrorReason {
            english: format!("{store}: read: EXAMPLE system text"),
            korean: format!("{store}: read: EXAMPLE system text"),
        })),
    });
    let read = EndCause::Refused(NotStarted {
        target: Known::Known(Target::Simulated),
        reason: RefusalData::Load {
            path: Some(format!(r"{PROJECT}\duts\board.dut.toml")),
            detail: "EXAMPLE system text".into(),
        },
        message: format!(
            r"hbs: {PROJECT}\duts\board.dut.toml: 파일을 읽지 못했다: EXAMPLE system text"
        ),
        words: Some(Box::new(ErrorReason {
            english: format!(
                r"hbs: {PROJECT}\duts\board.dut.toml: could not read file: EXAMPLE system text"
            ),
            korean: format!(
                r"hbs: {PROJECT}\duts\board.dut.toml: 파일을 읽지 못했다: EXAMPLE system text"
            ),
        })),
    });
    let remote = hbs_engine_client::ErrorObject {
        code: 104,
        message: "io".into(),
        data: hbs_engine_client::ErrorData {
            kind: Known::Known(hbs_engine_client::ControlErrorKind::Io),
            detail: Some(format!(r"{store}: read: EXAMPLE system text")),
            reason: None,
        },
    };
    vec![
        (
            "digest mismatch (R-F1)",
            digest(RefusalData::DigestMismatch {
                path: Some(format!(r"{PROJECT}\tests\a.hbt")),
                expected: EXPECTED.into(),
                actual: ACTUAL.into(),
            }),
            ACTUAL,
        ),
        (
            "a store the engine could not read (R-F2)",
            machine,
            "EXAMPLE system text",
        ),
        (
            "an input the engine could not read",
            read,
            "EXAMPLE system text",
        ),
        (
            "an error reply",
            EndCause::ClientError(Arc::new(ClientError::Remote(remote.clone()))),
            "EXAMPLE system text",
        ),
        (
            "an end",
            EndCause::EngineEnded(EngineEnd::Remote(remote.clone())),
            "EXAMPLE system text",
        ),
        (
            "an unknown outcome",
            EndCause::OutcomeUnknown(EngineEnd::Remote(remote)),
            "EXAMPLE system text",
        ),
    ]
}

/// Judgment J91 (review FU3 lens A re-review R-F1, R-F2): the words an AI operation gives of a
/// run's end name each host location the engine's words hold by its place, in both languages: a
/// file of the open project by its path from there (never its final name `\\?\…`), the store of
/// this PC and any other by their role. The refusal's facts stay: its kind, its input, the
/// system's text. A person's screen keeps the engine's words as written. Catches the engine's
/// Korean message of a digest mismatch with the final name (R-F1), a load refusal's detail or
/// words with the store's path (R-F2), an error reply's or an end's engine text with a path, the
/// system's text lost, and a screen's words named by places.
#[test]
fn an_ends_engine_words_name_their_host_locations_by_their_places() {
    for (case, cause, system) in engine_ends() {
        let outcome = RunOutcome {
            cause,
            exit: None,
            results: Err(ResultsError::NoRecord),
        };
        let mut view = (*hbs_runs::fixtures::starting().current.unwrap()).clone();
        view.phase = hbs_runs::Phase::Ended;
        view.outcome = Some(Arc::new(outcome.clone()));
        for lang in Language::ALL {
            let placed = outcome.message_with_paths(lang, &place);
            assert_eq!(view.state_words_with_paths(lang, &place), placed, "{case}");
            assert!(!placed.contains(r"C:\"), "{case}: {placed}");
            assert!(!placed.contains(r"\\?\"), "{case}: {placed}");
            assert!(!placed.contains(r"C:\\"), "{case}: {placed}");
            assert!(placed.contains(system), "{case}: {placed}");
            let screen = outcome.message_in(lang);
            assert_eq!(view.state_words(lang), screen, "{case}");
            assert!(
                screen.contains(r"C:\"),
                "{case}: the screen's words: {screen}"
            );
        }
    }
    let [mismatch, machine, read] = [0, 1, 2].map(|at| RunOutcome {
        cause: engine_ends().swap_remove(at).1,
        exit: None,
        results: Err(ResultsError::NoRecord),
    });
    assert_eq!(
        mismatch.message_with_paths(Language::Korean, &place),
        format!(
            r"입력 해시 불일치 · tests\a.hbt · {EXPECTED} / {ACTUAL} · 엔진 원문 · hbs: tests\a.hbt: 다이제스트가 다르다: 기대 {EXPECTED}, 읽은 바이트 {ACTUAL}"
        )
    );
    assert_eq!(
        mismatch.message_with_paths(Language::English, &place),
        format!(r"Input digest mismatch · tests\a.hbt · {EXPECTED} / {ACTUAL}")
    );
    assert_eq!(
        machine.message_with_paths(Language::English, &place),
        r#"Engine detail · Machine(Io { file: "ROLE", operation: "read", detail: "EXAMPLE system text" }) · Engine text · ROLE: read: EXAMPLE system text"#
    );
    assert_eq!(
        read.message_with_paths(Language::Korean, &place),
        r"엔진 세부 원문 · EXAMPLE system text · 엔진 원문 · hbs: duts\board.dut.toml: 파일을 읽지 못했다: EXAMPLE system text"
    );
}
