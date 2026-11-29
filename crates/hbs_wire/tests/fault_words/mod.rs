//! The words of the codec's fault (package FU-LANG): `WireError::message_in` in both languages,
//! held against hand-written words (the cause of a line that is no record line, `hbs_cli.md`
//! 8.3), and the English `Display`, whose bytes records and logs may hold, as it was.

use hbs_schema::language::Language::{English, Korean};
use hbs_wire::WireError;

/// Each fault with its `Display`, its English words and its Korean words.
fn faults() -> [(WireError, &'static str, &'static str, &'static str); 5] {
    [
        (
            WireError::NotObject,
            "Expected a JSON object",
            "Expected a JSON object",
            "JSON 객체가 아니다",
        ),
        (
            WireError::DuplicateKey {
                key: "n".to_owned(),
            },
            "Duplicate key: n",
            "Duplicate key: n",
            "같은 키가 둘이다: n",
        ),
        (
            WireError::Missing { field: "clock" },
            "Missing member: clock",
            "Missing member: clock",
            "멤버가 없다: clock",
        ),
        (
            WireError::WrongType { field: "unit" },
            "Invalid member type: unit",
            "Invalid member type: unit",
            "멤버의 꼴이 다르다: unit",
        ),
        (
            WireError::Unencodable {
                detail: "an Int value".to_owned(),
            },
            "an Int value",
            "Unsupported value: an Int value",
            "쓸 수 없는 값: an Int value",
        ),
    ]
}

/// Catches a fault worded in one language only (the Korean words in English or the other way),
/// the words of one fault given to another, a key, member name or detail left out or changed,
/// and an `Unencodable` fault whose words do not say what it is before its detail.
#[test]
fn each_fault_has_its_words_in_both_languages() {
    for (fault, _, english, korean) in faults() {
        assert_eq!(fault.message_in(English), english, "{fault:?}");
        assert_eq!(fault.message_in(Korean), korean, "{fault:?}");
    }
}

/// Catches a `Display` that changed its bytes with the new words: worded in Korean, or an
/// `Unencodable` fault that gained the words before its detail.
#[test]
fn the_english_display_keeps_its_bytes() {
    for (fault, display, _, _) in faults() {
        assert_eq!(fault.to_string(), display, "{fault:?}");
    }
}
