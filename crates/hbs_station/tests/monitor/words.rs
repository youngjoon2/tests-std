//! FU-RUN: the words of a monitor value, which the monitor's rows and the run panel's role
//! readings both show. Hand values of every value kind a test can make (an unrecognized value's
//! raw JSON is made only by the wire's reader), every origin and source with an unknown
//! spelling, and the verification levels the engine writes, one it does not and none.
use super::*;
use hbs_schema::{ClockName, Decimal};

fn reading(
    value: Option<EvidenceValue>,
    origin: Known<Origin>,
    source: Known<Source>,
) -> MonitorReading {
    MonitorReading {
        role: "main".into(),
        reading: "output".into(),
        field: "voltage".into(),
        value,
        origin,
        source,
        clock: Known::Known(ClockName::Engine),
        interval: None,
    }
}

fn text(word: &str) -> EvidenceValue {
    EvidenceValue::Text(word.into())
}

/// The words in both languages are the ones the two views showed before they shared them, and a
/// bench driver's value says the level of its capability. The slips this catches: a word of the
/// wrong axis or language, `예` and `아니요` swapped, a list or range joined otherwise, a level
/// that is not the engine's (`self_simulated` shown as `선언됨`, a spelling this version does not
/// know shown as a level or dropped, no evidence or a number shown as a level), a simulation's
/// value given a verification level, an unknown origin or source dropped or not shown raw.
#[test]
fn a_values_words_are_its_value_origin_and_source_with_the_level_of_its_capability() {
    let quantity = EvidenceValue::Quantity {
        value: Decimal::parse("1.25").unwrap(),
        unit: "V".into(),
    };
    let bench = || Known::Known(Source::Bench);
    let cases = [
        (
            reading(
                Some(text("READY")),
                Known::Known(Origin::Measured),
                Known::Known(Source::Simulated),
            ),
            Some(text("declared")),
            "READY · Measurement · Simulation",
            "READY · 측정 · 시뮬레이션",
        ),
        (
            reading(
                Some(EvidenceValue::Integer(-3)),
                Known::Known(Origin::Commanded),
                bench(),
            ),
            Some(text("declared")),
            "-3 · Commanded · Bench driver · Declared",
            "-3 · 지령 · 벤치 드라이버 · 선언됨",
        ),
        (
            reading(
                Some(quantity),
                Known::Known(Origin::CommandedUnconfirmed),
                bench(),
            ),
            Some(text("self_simulated")),
            "1.25 V · Commanded (unconfirmed) · Bench driver · Matches own simulation",
            "1.25 V · 지령(미확인) · 벤치 드라이버 · 자기 시뮬레이션과 일치",
        ),
        (
            reading(
                Some(EvidenceValue::Bool(true)),
                Known::Known(Origin::Acknowledged),
                bench(),
            ),
            Some(text("read_verified")),
            "Yes · Acknowledged · Bench driver · Value unknown to this version read_verified",
            "예 · 응답 확인 · 벤치 드라이버 · 이 버전이 모르는 값 read_verified",
        ),
        (
            reading(
                Some(EvidenceValue::Bool(false)),
                Known::Known(Origin::SetpointReadback),
                bench(),
            ),
            None,
            "No · Setpoint readback · Bench driver · Verification level unknown",
            "아니요 · 설정값 되읽기 · 벤치 드라이버 · 검증 수준 알 수 없음",
        ),
        (
            reading(
                Some(EvidenceValue::List(vec!["a".into(), "b".into()])),
                Known::Known(Origin::Unknown),
                bench(),
            ),
            Some(EvidenceValue::Integer(2)),
            "a · b · Unknown · Bench driver · Verification level unknown",
            "a · b · 알 수 없음 · 벤치 드라이버 · 검증 수준 알 수 없음",
        ),
        (
            reading(
                Some(EvidenceValue::Range { first: 3, last: 9 }),
                Known::Unrecognized("estimated".into()),
                Known::Unrecognized("replayed".into()),
            ),
            Some(text("declared")),
            "3..9 · Value unknown to this version estimated · Value unknown to this version replayed",
            "3..9 · 이 버전이 모르는 값 estimated · 이 버전이 모르는 값 replayed",
        ),
        (
            reading(
                None,
                Known::Known(Origin::Measured),
                Known::Known(Source::Simulated),
            ),
            None,
            "Unknown · Measurement · Simulation",
            "알 수 없음 · 측정 · 시뮬레이션",
        ),
    ];
    for (reading, verification, english, korean) in cases {
        assert_eq!(
            [Language::English, Language::Korean].map(|lang| reading_text_in(
                lang,
                &reading,
                verification.as_ref()
            )),
            [english, korean]
        );
    }
}

#[test]
fn separators_in_evidence_stay_in_their_own_localized_part() {
    let reading = reading(
        Some(EvidenceValue::List(vec!["A · B".into(), "C".into()])),
        Known::Unrecognized("raw · observed".into()),
        Known::Known(Source::Bench),
    );
    let proof = text("raw · level");
    let words = crate::monitor::reading_text_parts_in(Language::English, &reading, Some(&proof));
    assert_eq!(words.value, "A · B · C");
    assert_eq!(words.origin, "Value unknown to this version raw · observed");
    assert_eq!(
        words.source,
        "Bench driver · Value unknown to this version raw · level"
    );
}

/// FU-RUN2: the word of a level's spelling alone, which the bench panel's capability verification
/// rows also show, in both languages. The slips: the two spellings swapped or worded in one
/// language, a spelling this version does not know shown without its raw spelling.
#[test]
fn a_levels_spelling_has_one_word_in_each_language() {
    for (raw, english, korean) in [
        ("declared", "Declared", "선언됨"),
        (
            "self_simulated",
            "Matches own simulation",
            "자기 시뮬레이션과 일치",
        ),
        (
            "read_verified",
            "Value unknown to this version read_verified",
            "이 버전이 모르는 값 read_verified",
        ),
    ] {
        assert_eq!(
            [Language::English, Language::Korean].map(|lang| verification_level_in(lang, raw)),
            [english, korean]
        );
    }
}
