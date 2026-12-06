//! Texts for people (`ux.md` 13.1, package UXR-L1): every text this program writes for people is
//! a pair, its English and its Korean words (`LocalizedText`). Only the English half leaves the
//! process: the error object of bundle D carries one free text (`hbs_wire`, `hbs_rpc`), and the
//! program reads no language setting for its stderr (it reads no setting and no environment
//! variable). The two doors out are [`on_wire`] and [`on_console`]: a later change that carries
//! both halves changes these two functions and their callers only.
//!
//! Where an English text held the `Debug` text of a value (a wire fault, a value, a dimension, a
//! request id, an end reason), it keeps those bytes, which the hand transcripts and the host's
//! records may hold; the Korean says the same in words (`ux.md` 13.2).

use hbs_rpc::{EndReason, Id};
use hbs_schema::language::{Language, LocalizedText, RawSource};
use hbs_schema::{Dimension, Value};
use hbs_wire::WireError;

/// The half of a paired text that leaves the process on the wire: a refusal's `detail`. The
/// A failure whose English half is the text the console has always written and whose Korean
/// half is `korean` and, after ` · `, `raw` behind the raw marker of `source` read from its
/// declaration (`ux.md` 13.1, package UXR-L3): the system's message, the parser's or the
/// engine side's text, outside the product's words.
pub fn raw_after(
    english: String,
    korean: &str,
    source: RawSource,
    raw: &dyn std::fmt::Display,
) -> LocalizedText {
    LocalizedText {
        english,
        korean: format!(
            "{korean} · {}",
            source.marked_in(Language::Korean, &raw.to_string())
        ),
    }
}

/// English half, with the bytes it had before the texts were paired.
pub fn on_wire(text: &LocalizedText) -> String {
    text.english.clone()
}

/// The half of a paired text this program writes on its stderr: the English half. The program
/// reads no language setting.
pub fn on_console(text: &LocalizedText) -> &str {
    &text.english
}

/// A fault of the wire codec: the English is its `Debug` text, as before; the Korean is the
/// codec's own Korean words ([`WireError::message_in`]).
pub fn wire_fault(error: &WireError) -> LocalizedText {
    LocalizedText {
        english: format!("{error:?}"),
        korean: error.message_in(Language::Korean),
    }
}

/// A value in Korean words: its kind and its spelling. A value this version does not know is
/// `이 버전이 모르는 값` with its `Debug` text (`ux.md` 3, 13.2).
pub fn value_korean(value: &Value) -> String {
    match value {
        Value::Quantity(quantity) => format!("양 {quantity}"),
        Value::Int(int) => format!("정수 {int}"),
        Value::Bool(truth) => format!("참거짓 값 {truth}"),
        Value::Text(text) => format!("글 \"{text}\""),
        Value::Word(word) => format!("낱말 {}", word.as_str()),
        Value::Bytes(bytes) => format!("바이트 {}개", bytes.len()),
        Value::Address(address) => format!("주소 0x{address:x}"),
        Value::Path(path) => format!("경로 {path}"),
        Value::Role(role) => format!("역할 {}", role.as_str()),
        Value::Unit(unit) => format!("단위 {}", unit.symbol),
        other => format!("이 버전이 모르는 값 {other:?}"),
    }
}

/// A dimension in Korean words: the words of design 6.3's unit table for the product
/// dimensions, the qualified name of a pack dimension as its spelling, and a dimension this
/// version does not know as `이 버전이 모르는 값` with its `Debug` text.
pub fn dimension_korean(dimension: &Dimension) -> String {
    let word = match dimension {
        Dimension::Voltage => "전압",
        Dimension::Current => "전류",
        Dimension::Power => "전력",
        Dimension::Resistance => "저항",
        Dimension::Frequency => "주파수",
        Dimension::Duration => "시간",
        Dimension::Ratio => "비율",
        Dimension::Temperature => "온도",
        Dimension::Data => "자료",
        Dimension::DataRate => "속도",
        Dimension::Pressure => "압력",
        Dimension::Force => "힘",
        Dimension::Length => "길이",
        Dimension::Mass => "질량",
        Dimension::Energy => "에너지",
        Dimension::Capacitance => "정전용량",
        Dimension::Inductance => "인덕턴스",
        Dimension::Pack(name) => return format!("`{}`", name.as_str()),
        other => return format!("이 버전이 모르는 값 {other:?}"),
    };
    word.to_owned()
}

/// A request id as its JSON spelling (a text in quotes, a number, `null`).
pub fn id_spelling(id: &Id) -> String {
    match id {
        Id::String(text) => format!("\"{text}\""),
        Id::Number(number) => number.clone(),
        Id::Null => "null".to_owned(),
    }
}

/// Why the connection ended, in Korean words; the fault's own text of `hbs_rpc` after its raw
/// marker.
pub fn end_reason_korean(reason: &EndReason) -> String {
    match reason {
        EndReason::Fault(error) => {
            RawSource::Engine.marked_in(Language::Korean, &error.to_string())
        }
        EndReason::StdoutClosed => "표준 출력이 닫힘".to_owned(),
        EndReason::OwnerDropped => "연결을 가진 쪽이 사라짐".to_owned(),
        EndReason::InputClosed => "표준 입력이 끝남".to_owned(),
    }
}

/// What the tests of this program's texts share: the check that a Korean text holds no English
/// prose (UXR-L1).
#[cfg(test)]
pub(crate) mod check {
    /// The Korean text without what may be English in it: spans in backticks and in double
    /// quotes, and everything after a raw marker (`원문:`).
    fn prose(korean: &str) -> String {
        let before_raw = korean.split("원문:").next().unwrap_or("");
        let mut kept = String::new();
        let mut inside: Option<char> = None;
        for letter in before_raw.chars() {
            match inside {
                Some(close) if letter == close => inside = None,
                Some(_) => {}
                None if letter == '`' || letter == '"' => inside = Some(letter),
                None => kept.push(letter),
            }
        }
        kept
    }

    /// Whether a word is an ASCII word of two or more letters.
    fn english_word(word: &str) -> bool {
        word.chars().filter(char::is_ascii_alphabetic).count() >= 2
            && word
                .chars()
                .all(|letter| letter.is_ascii_alphabetic() || "'-,.;:()".contains(letter))
    }

    /// Fails when the Korean text holds a run of two ASCII words of two or more letters
    /// separated by a space, after [`prose`] took out what may be English, or no Korean word.
    pub(crate) fn no_english_prose(korean: &str) {
        let prose = prose(korean);
        let words: Vec<&str> = prose.split(' ').collect();
        for pair in words.windows(2) {
            assert!(
                !(english_word(pair[0]) && english_word(pair[1])),
                "English prose `{} {}` in the Korean text: {korean}",
                pair[0],
                pair[1]
            );
        }
        assert!(
            korean.chars().any(|letter| ('가'..='힣').contains(&letter)),
            "no Korean word in the Korean text: {korean}"
        );
    }
}

#[cfg(test)]
mod tests {
    use hbs_rpc::{EndReason, Id};
    use hbs_schema::{Dimension, Name, Value};
    use hbs_wire::WireError;

    use super::check::no_english_prose;
    use super::{dimension_korean, end_reason_korean, id_spelling, value_korean, wire_fault};

    /// The words that stand for a `Debug` text in the Korean: a wire fault, a value, a dimension,
    /// an end reason, an id. The English of a wire fault is its `Debug` text as before. The
    /// slips: a `Debug` text in the Korean (`Voltage`, `Int(3)`, `StdoutClosed`), the codec's
    /// English words in the Korean, an English text changed on its way to the pair.
    #[test]
    fn the_korean_says_in_words_what_the_english_says_in_debug_text() {
        let fault = wire_fault(&WireError::Missing { field: "device" });
        assert_eq!(fault.english, "Missing { field: \"device\" }");
        no_english_prose(&fault.korean);
        assert_eq!(value_korean(&Value::Int(3)), "정수 3");
        assert_eq!(
            value_korean(&Value::Word(Name::new("hex").unwrap())),
            "낱말 hex"
        );
        assert_eq!(dimension_korean(&Dimension::Voltage), "전압");
        for reason in [
            EndReason::StdoutClosed,
            EndReason::OwnerDropped,
            EndReason::InputClosed,
        ] {
            no_english_prose(&end_reason_korean(&reason));
        }
        assert_eq!(id_spelling(&Id::String("a".to_owned())), "\"a\"");
        assert_eq!(id_spelling(&Id::Null), "null");
    }
}
