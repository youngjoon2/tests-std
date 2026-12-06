//! Texts for people: the `detail` of a refused request and the stderr lines. None of them is
//! part of the contract (`hbs_sim.md` sections 22 and 24); each says what was not taken and
//! where.
//!
//! Every text the host writes for people is a pair, its English and its Korean words
//! (`LocalizedText`, `ux.md` 13.1, package UXR-L1). Only the English half leaves the process:
//! the wire's error objects and safe reasons carry one free text (`hbs_wire`, `hbs_rpc`), and
//! the host reads no language setting for its stderr and its journal (`hbs_sim.md` 24). The two
//! doors out are [`on_wire`] and [`on_console`]: a later change that carries both halves changes
//! these two functions and their callers only.
//!
//! Two bounds keep these texts inside what carries them, and both show what they changed:
//! [`one_line`] keeps a stderr line one line, and [`bounded_detail`] keeps a refusal's answer
//! inside the line limit of the transport.

use hbs_schema::language::{Language, LocalizedText, RawSource};
use hbs_schema::{DecimalError, Diagnostic, Dimension, QuantityError, Severity, human_text};
use hbs_sim::SimError;
use hbs_wire::WireError;
use hbs_wire::device::ValueFault;

/// How many error findings of one file a start failure names. The rest are counted.
const FINDINGS_SHOWN: usize = 8;

/// How a line feed is written inside a stderr line: U+240A SYMBOL FOR LINE FEED.
///
/// Every stderr line of the host is one line (`hbs_sim.md` sections 20, 23 and 24), but the
/// texts it carries come from elsewhere and may hold line breaks: the message of the TOML
/// parser (two lines for an array that is not closed), a path given on the argument vector, a
/// method or a line received from the parent. A line break is a line feed or a carriage
/// return, the two characters that end or restart a line in a console and in the line readers
/// of this workspace (the rule of the shell's one-line texts, contract 46). Each is written as
/// the Unicode control picture of that very character, a visible character that stands for it
/// on the line; the tests of `hbs_files` write a line feed the same way. Every other character
/// stays as it is, so nothing of the text is left out and one line break stays one character.
const LINE_FEED_SHOWN: char = '\u{240A}';

/// How a carriage return is written inside a stderr line: U+240D SYMBOL FOR CARRIAGE RETURN
/// (see [`LINE_FEED_SHOWN`]).
const CARRIAGE_RETURN_SHOWN: char = '\u{240D}';

/// The longest `detail` of a refusal, in bytes of UTF-8 (`hbs_sim.md` section 22).
///
/// A detail repeats texts of the request (a registry digest, an instance, an address, member
/// names, a received value), and a request line may be as long as `hbs_rpc::MAX_LINE_BYTES`.
/// A detail that repeated such a text whole could make the answer longer than the line limit,
/// so that `hbs_rpc` refuses to write it and the request is left without its answer (section
/// 25, guarantee 2). 1024 bytes because:
/// - the longest detail of a request of the stage-1 session's shape is about 200 bytes (the
///   two 64-digit registry digests of `initialize`), so such a detail is never shortened;
/// - written as a JSON string a byte of the detail takes at most 6 bytes (`\u00xx`), so the
///   error object stays under 6.2 KiB and the answer fits the line limit for every request
///   whose id leaves that much room on a line;
/// - a person reads it whole.
const DETAIL_MAX_BYTES: usize = 1024;

/// What a shortened detail keeps of its front and of its end, each. The front says what was
/// not taken and the end what was expected (the session's digest, the address of the role);
/// the repeated text of the request sits between them, so the cut falls in that text.
const DETAIL_KEPT_BYTES: usize = 480;

/// The notation of what a shortened detail leaves out: the count of the bytes left out between
/// these two texts, in the place of those bytes. So a shortened detail shows that it is
/// shortened, where, and by how much, and does not pass for the whole text.
const LEFT_OUT_OPEN: &str = "[... ";

/// See [`LEFT_OUT_OPEN`].
const LEFT_OUT_CLOSE: &str = " bytes left out ...]";

/// The most decimal digits of a count of bytes.
const COUNT_MAX_DIGITS: usize = usize::MAX.ilog10() as usize + 1;

// A shortened detail is never longer than the longest detail.
const _: () = assert!(
    2 * DETAIL_KEPT_BYTES + LEFT_OUT_OPEN.len() + COUNT_MAX_DIGITS + LEFT_OUT_CLOSE.len()
        <= DETAIL_MAX_BYTES
);

/// The half of a paired text that leaves the process on the wire: a refusal's `detail`, a safe
/// reason's `detail` (`hbs_wire`, one free text). The English half, with the bytes it had before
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

/// the texts were paired, which records and the tests of other crates compare.
pub fn on_wire(text: LocalizedText) -> String {
    text.english
}

/// The half of a paired text this host writes on its stderr and in its journal: the English
/// half. The host reads no language setting (`hbs_sim.md` 24: no environment, no setting).
pub fn on_console(text: &LocalizedText) -> &str {
    &text.english
}

/// `text` on one line: each line feed and carriage return written as its control picture
/// ([`LINE_FEED_SHOWN`], [`CARRIAGE_RETURN_SHOWN`]), every other character as it is.
pub fn one_line(text: &str) -> String {
    text.chars()
        .map(|letter| match letter {
            '\n' => LINE_FEED_SHOWN,
            '\r' => CARRIAGE_RETURN_SHOWN,
            other => other,
        })
        .collect()
}

/// The `detail` a refusal carries: `detail` whole when it is at most [`DETAIL_MAX_BYTES`]
/// long; otherwise its first and its last [`DETAIL_KEPT_BYTES`] (cut between characters)
/// around the count of the bytes left out ([`LEFT_OUT_OPEN`], [`LEFT_OUT_CLOSE`]).
pub fn bounded_detail(detail: String) -> String {
    if detail.len() <= DETAIL_MAX_BYTES {
        return detail;
    }
    let front = detail.floor_char_boundary(DETAIL_KEPT_BYTES);
    let end = detail.ceil_char_boundary(detail.len() - DETAIL_KEPT_BYTES);
    format!(
        "{}{LEFT_OUT_OPEN}{}{LEFT_OUT_CLOSE}{}",
        &detail[..front],
        end - front,
        &detail[end..]
    )
}

/// Why a received value does not fit its declared type.
///
/// [`ValueFault::UnitUnknown`] stands for a quantity whose symbol the session's unit table
/// does not hold or holds in another dimension, and for a unit value (`as` `unit`) whose symbol
/// the table does not hold (`hbs_wire.md` 4.1). A unit value has no dimension, and the fault
/// does not say which of the two was declared, so the text names no dimension: it says what is
/// true of both.
pub fn value_fault(fault: &ValueFault) -> LocalizedText {
    match fault {
        ValueFault::NotOfType { raw } => human_text!(
            "{raw} is not of the declared type",
            "선언된 타입이 아닌 값: {raw}"
        ),
        ValueFault::UnitUnknown { symbol } => human_text!(
            "unit {symbol} is not one of the session's units for the declared type",
            "선언된 타입에 맞는 이 세션의 단위가 아님: {symbol}"
        ),
        ValueFault::UnitMissing => human_text!("the quantity has no unit", "단위 없는 양"),
    }
}

/// Why a body could not be read or written.
pub fn wire_error(error: &WireError) -> LocalizedText {
    match error {
        WireError::NotObject => human_text!("not one JSON object", "JSON 객체 하나가 아님"),
        WireError::DuplicateKey { key } => {
            human_text!("the key {key} is given twice", "두 번 쓴 키: {key}")
        }
        WireError::Missing { field } => {
            human_text!("member {field} is missing", "없는 멤버: {field}")
        }
        WireError::WrongType { field } => {
            human_text!(
                "member {field} has the wrong type",
                "꼴이 다른 멤버: {field}"
            )
        }
        WireError::Unencodable { detail } => {
            human_text!("no spelling: {detail}", "철자 없음: {detail}")
        }
    }
}

/// Why the world has no answer.
pub fn sim_error(error: &SimError) -> LocalizedText {
    match error {
        SimError::UnknownRole(role) => {
            let role = role.as_str();
            human_text!(
                "role {role} is not in the world",
                "세계에 없는 역할: {role}"
            )
        }
        SimError::DuplicateRole(role) => {
            let role = role.as_str();
            human_text!("role {role} is given twice", "두 번 준 역할: {role}")
        }
        SimError::UnknownName { role, name } => {
            let (role, name) = (role.as_str(), name.as_str());
            human_text!(
                "role {role} has no {name} where it is used",
                "역할 {role}: 쓰인 자리에 없는 이름 {name}"
            )
        }
        SimError::Mismatch { role, name } => {
            let (role, name) = (role.as_str(), name.as_str());
            human_text!(
                "a value of role {role} does not fit {name}",
                "역할 {role}의 {name} 자리에 맞지 않는 값"
            )
        }
        SimError::TimeBackwards { now, to } => {
            let (now, to) = (now.0, to.0);
            human_text!(
                "{to} ns is before the current time {now} ns",
                "지금 시각 {now} ns보다 앞선 시각: {to} ns"
            )
        }
        SimError::Unsettled { at } => {
            let at = at.0;
            human_text!(
                "the rules do not settle at {at} ns",
                "규칙이 안정되지 않는 시각: {at} ns"
            )
        }
        SimError::TooManyActivations { at } => {
            let at = at.0;
            human_text!(
                "more rule activations come on the way than one advance passes; the first beyond \
                 the bound is at {at} ns, and an advance to a time before it is taken",
                "한 번의 진행이 지나는 것보다 많은 규칙 활성화가 도중에 온다. 상한을 넘는 첫 \
                 활성화는 {at} ns에 있고, 그보다 앞선 시각까지의 진행은 받는다"
            )
        }
        SimError::Value(error) => human_text!(
            |lang| "an exact calculation has no result: {}",
            "정확한 계산에 결과 없음: {}",
            quantity(error).text(lang)
        ),
        SimError::NoTwin(role) => {
            let role = role.as_str();
            human_text!(
                "the type of role {role} declares no twin and cannot be simulated",
                "쌍둥이를 선언하지 않은 타입이라 시뮬레이션할 수 없는 역할: {role}"
            )
        }
        SimError::EventOverflow { limit } => human_text!(
            "more than {limit} events would wait to be taken; the call is not taken",
            "꺼내기를 기다릴 사건이 {limit}개를 넘게 되어 호출을 받지 않음"
        ),
        // Package FX-TWIN (`hbs_sim.md` 6.5): the answers of the model's answer rules.
        SimError::AnswerOverflow { limit } => human_text!(
            "more than {limit} answers of the model would wait for their instant; the call is \
             not taken",
            "제 순간을 기다릴 모델의 답이 {limit}개를 넘게 되어 호출을 받지 않음"
        ),
        // Contracts 24 and 44 widened (`hbs_sim.md` 28.2, plan W-3): only a world built with a
        // fault plan gives these, and only the fault simulator builds one.
        SimError::DuplicateFault(at) => {
            let (occurrence, member, role) = (at.occurrence, at.member.as_str(), at.role.as_str());
            human_text!(
                "two faults of the fault plan are at call {occurrence} of {member} of role {role}",
                "결함 계획의 결함 둘이 한 호출에 있음: 역할 {role}, 멤버 {member}, \
                 {occurrence}번째 호출"
            )
        }
    }
}

/// What an exact calculation of the world had no result for. Every error is named (S2-C
/// decisions 11, 14 and 15): an error a later widening of contract 14 adds does not compile
/// here until it has its own text, so it never shows as another cause.
///
/// The English of a dimension mismatch and of a number error is the `Debug` text it had before
/// the texts were paired (records and tests of other crates hold it); the Korean says each in
/// words (`ux.md` 13.2).
fn quantity(error: &QuantityError) -> LocalizedText {
    match error {
        QuantityError::DimensionMismatch { left, right } => LocalizedText {
            english: format!("{left:?} against {right:?}"),
            korean: format!(
                "서로 다른 차원: {}, {}",
                dimension_korean(left),
                dimension_korean(right)
            ),
        },
        QuantityError::Number(error) => LocalizedText {
            english: format!("{error:?}"),
            korean: decimal_korean(error),
        },
        QuantityError::TemperatureScales { left, right } => human_text!(
            "{left} against {right}, two temperature scales whose zero points differ, so they \
             are not compared or converted",
            "영점이 다른 두 온도 눈금이라 견주거나 바꾸지 않음: {left}, {right}"
        ),
        QuantityError::ToleranceBelowZero => {
            human_text!("a tolerance below zero", "0보다 작은 허용 오차")
        }
        QuantityError::RatioOfTemperature => human_text!(
            "a ratio tolerance around a temperature, whose zero is a convention of the scale",
            "영점이 눈금의 약속인 온도에 대한 비율 허용 오차"
        ),
    }
}

/// A dimension in Korean words: the words of design 6.3's unit table for the product
/// dimensions, the qualified name of a pack dimension as its spelling, and a dimension this
/// version does not know as `이 버전이 모르는 값` with its `Debug` text (`ux.md` 3, 13.2).
fn dimension_korean(dimension: &Dimension) -> String {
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

/// A number error in Korean words.
fn decimal_korean(error: &DecimalError) -> String {
    match error {
        DecimalError::Syntax { at } => format!("수가 아님(수의 시작으로 읽은 바이트 {at}개)"),
        DecimalError::TooPrecise => "소수점 아래 자릿수가 너무 많음".to_owned(),
        DecimalError::Overflow => "수가 담을 수 있는 크기를 넘음".to_owned(),
        DecimalError::Inexact => "정확한 결과를 담을 자릿수 없음".to_owned(),
        DecimalError::DivisionByZero => "0으로 나눔".to_owned(),
    }
}

/// The error findings of a decoded file: kind, byte range and message of each. A warning
/// and a hint are not errors and are not listed. A finding's words are its own in each
/// language ([`Diagnostic::message_in`]): a text from outside in them already stands after its
/// raw marker in that language (`LocalizedText::raw_marked`, package UXR-L3).
pub fn findings(diagnostics: &[Diagnostic]) -> LocalizedText {
    LocalizedText::render(|lang| findings_in(diagnostics, lang))
}

fn findings_in(diagnostics: &[Diagnostic], lang: Language) -> String {
    let errors: Vec<&Diagnostic> = diagnostics
        .iter()
        .filter(|diagnostic| matches!(diagnostic.severity, Severity::Error | Severity::Unresolved))
        .collect();
    let mut text = errors
        .iter()
        .take(FINDINGS_SHOWN)
        .map(|diagnostic| {
            let (kind, start, end) = (
                diagnostic.kind.0,
                diagnostic.range.start,
                diagnostic.range.end,
            );
            hbs_schema::human_format!(
                lang,
                "{kind} at bytes {start}..{end}: {}",
                "{kind}, 바이트 {start}..{end}: {}",
                diagnostic.message_in(lang)
            )
        })
        .collect::<Vec<_>>()
        .join("; ");
    if errors.len() > FINDINGS_SHOWN {
        let more = errors.len() - FINDINGS_SHOWN;
        text.push_str(&hbs_schema::human_format!(
            lang,
            "; {more} more",
            "; 그 밖에 {more}개"
        ));
    }
    text
}

/// What the tests of this crate's texts share: the check that a Korean text holds no English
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
    /// separated by a space, after [`prose`] took out what may be English.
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
    use hbs_schema::language::LocalizedText;
    use hbs_schema::{
        DecimalError, Diagnostic, DiagnosticData, DiagnosticKind, Dimension, Layer, Name, Nanos,
        QuantityError, Severity,
    };
    use hbs_sim::{FaultAt, SimError};
    use hbs_text::ByteRange;
    use hbs_wire::WireError;
    use hbs_wire::device::ValueFault;
    use std::num::NonZeroU32;

    use super::check::no_english_prose;
    use super::{findings, on_console, on_wire, sim_error, value_fault, wire_error};

    /// An unknown symbol is a fault of a quantity and of a unit value alike, and a unit value
    /// has no dimension (S2-C decisions 44 C3). The slip: a text that speaks of the declared
    /// dimension, which a refused `Unit` argument does not have.
    #[test]
    fn an_unknown_unit_names_its_symbol_and_no_dimension() {
        let text = value_fault(&ValueFault::UnitUnknown {
            symbol: "rpm".to_owned(),
        });
        assert_eq!(
            text.english,
            "unit rpm is not one of the session's units for the declared type"
        );
        assert!(!text.english.contains("dimension"), "{text:?}");
        assert!(!text.korean.contains("차원"), "{text:?}");
        assert!(text.korean.ends_with("rpm"), "{text:?}");
    }

    /// The errors contract 14 widened adds each say their own cause. The slip: a wildcard that
    /// writes them as their debug form, the text this file had before (S2-C1 review F3).
    #[test]
    fn each_quantity_error_contract_14_widened_adds_says_its_own_cause() {
        let text = |error| sim_error(&SimError::Value(error)).english;
        assert_eq!(
            text(QuantityError::TemperatureScales {
                left: "degC".to_owned(),
                right: "K".to_owned(),
            }),
            "an exact calculation has no result: degC against K, two temperature scales whose \
             zero points differ, so they are not compared or converted"
        );
        assert_eq!(
            text(QuantityError::ToleranceBelowZero),
            "an exact calculation has no result: a tolerance below zero"
        );
        assert_eq!(
            text(QuantityError::RatioOfTemperature),
            "an exact calculation has no result: a ratio tolerance around a temperature, whose \
             zero is a convention of the scale"
        );
    }

    fn finding(severity: Severity, kind: &'static str) -> Diagnostic {
        Diagnostic::paired(
            severity,
            Layer::Structure,
            DiagnosticKind(kind),
            ByteRange { start: 0, end: 1 },
            LocalizedText {
                english: "m".to_owned(),
                korean: "엠".to_owned(),
            },
            DiagnosticData::None,
        )
    }

    #[test]
    fn a_warning_and_a_hint_are_not_listed_among_the_error_findings() {
        let listed = findings(&[
            finding(Severity::Hint, "a-hint"),
            finding(Severity::Warning, "a-warning"),
            finding(Severity::Error, "an-error"),
            finding(Severity::Unresolved, "unresolved"),
        ]);
        assert_eq!(
            listed.english,
            "an-error at bytes 0..1: m; unresolved at bytes 0..1: m"
        );
        assert_eq!(
            listed.korean,
            "an-error, 바이트 0..1: 엠; unresolved, 바이트 0..1: 엠"
        );
    }

    /// A finding's Korean is its own Korean, a finding whose words came from outside (a
    /// parser's message) carries the raw marker of each language, and the count of the
    /// findings not shown is said in each language. The slips: the English message in the
    /// Korean list (the `message` field read for both), a parser message whose marker is in
    /// one language for both, an English `more` in the Korean list.
    #[test]
    fn the_findings_are_listed_in_each_language_with_the_raw_marker_for_outside_words() {
        let mut listed = vec![Diagnostic::paired(
            Severity::Error,
            Layer::Syntax,
            DiagnosticKind("toml"),
            ByteRange { start: 2, end: 3 },
            LocalizedText::raw_marked(hbs_schema::language::RawSource::Parser, "invalid key"),
            DiagnosticData::None,
        )];
        listed.extend((0..9).map(|_| finding(Severity::Error, "an-error")));
        let text = findings(&listed);
        assert!(
            text.english.starts_with(
                "toml at bytes 2..3: Parser raw text: invalid key; an-error at bytes 0..1: m"
            ),
            "{text:?}"
        );
        assert!(text.english.ends_with("; 2 more"), "{text:?}");
        assert!(
            text.korean.starts_with(
                "toml, 바이트 2..3: 해석기 원문: invalid key; an-error, 바이트 0..1: 엠"
            ),
            "{text:?}"
        );
        assert!(text.korean.ends_with("; 그 밖에 2개"), "{text:?}");
    }

    fn name(text: &str) -> Name {
        Name::new(text).unwrap()
    }

    /// Every error of the world, every wire fault and every value fault has Korean words with
    /// no English prose in them, and the wire and the console carry the English half. The
    /// slips: a Korean template left as the English sentence, an arm that gives the Korean the
    /// English (`same` text), a door out that sends the Korean half.
    #[test]
    fn each_error_text_has_korean_words_and_the_doors_out_carry_the_english() {
        let at = FaultAt {
            role: name("supply"),
            member: name("set_voltage"),
            occurrence: NonZeroU32::MIN,
        };
        let world = [
            SimError::UnknownRole(name("supply")),
            SimError::DuplicateRole(name("supply")),
            SimError::UnknownName {
                role: name("supply"),
                name: name("voltage"),
            },
            SimError::Mismatch {
                role: name("supply"),
                name: name("voltage"),
            },
            SimError::TimeBackwards {
                now: Nanos(5),
                to: Nanos(4),
            },
            SimError::Unsettled { at: Nanos(5) },
            SimError::TooManyActivations { at: Nanos(5) },
            SimError::Value(QuantityError::DimensionMismatch {
                left: Dimension::Voltage,
                right: Dimension::Current,
            }),
            SimError::Value(QuantityError::Number(DecimalError::Overflow)),
            SimError::Value(QuantityError::Number(DecimalError::Syntax { at: 3 })),
            SimError::Value(QuantityError::TemperatureScales {
                left: "degC".to_owned(),
                right: "K".to_owned(),
            }),
            SimError::Value(QuantityError::ToleranceBelowZero),
            SimError::Value(QuantityError::RatioOfTemperature),
            SimError::NoTwin(name("supply")),
            SimError::EventOverflow { limit: 65536 },
            SimError::AnswerOverflow { limit: 4096 },
            SimError::DuplicateFault(at),
        ];
        let wire = [
            WireError::NotObject,
            WireError::DuplicateKey {
                key: "device".to_owned(),
            },
            WireError::Missing { field: "device" },
            WireError::WrongType { field: "device" },
        ];
        let values = [
            ValueFault::NotOfType {
                raw: "\"x\"".to_owned(),
            },
            ValueFault::UnitUnknown {
                symbol: "rpm".to_owned(),
            },
            ValueFault::UnitMissing,
        ];
        let texts = world
            .iter()
            .map(sim_error)
            .chain(wire.iter().map(wire_error))
            .chain(values.iter().map(value_fault));
        for text in texts {
            no_english_prose(&text.korean);
            assert_ne!(text.english, text.korean);
            assert_eq!(on_console(&text), text.english);
            assert_eq!(on_wire(text.clone()), text.english);
        }
        // The English kept its bytes, the `Debug` forms included (records hold them).
        assert_eq!(
            sim_error(&SimError::Value(QuantityError::DimensionMismatch {
                left: Dimension::Voltage,
                right: Dimension::Current,
            }))
            .english,
            "an exact calculation has no result: Voltage against Current"
        );
        assert_eq!(
            sim_error(&SimError::EventOverflow { limit: 65536 }).english,
            "more than 65536 events would wait to be taken; the call is not taken"
        );
        assert_eq!(
            sim_error(&SimError::DuplicateFault(FaultAt {
                role: name("supply"),
                member: name("set_voltage"),
                occurrence: NonZeroU32::MIN,
            }))
            .english,
            "two faults of the fault plan are at call 1 of set_voltage of role supply"
        );
        assert_eq!(
            wire_error(&WireError::Missing { field: "device" }).english,
            "member device is missing"
        );
        let korean = sim_error(&SimError::Value(QuantityError::DimensionMismatch {
            left: Dimension::Voltage,
            right: Dimension::Current,
        }))
        .korean;
        assert!(korean.ends_with("서로 다른 차원: 전압, 전류"), "{korean}");
        assert!(!korean.contains("Voltage"), "no Debug text: {korean}");
    }
}
