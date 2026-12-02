//! The words of a monitor value (FU-RUN): its value, its origin and its source with the source's
//! verification level, in the fixed words of ux.md 3. The monitor's rows and the run panel's role
//! readings both show a value with these words, and only these words make them.
use super::MonitorReading;
use crate::{EvidenceValue, Known};
use hbs_schema::language::{Language, StatusWord as W};
use hbs_schema::{Origin, Source};

/// Localized cells for one reading, kept separate even when raw evidence contains a separator.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReadingText {
    pub value: String,
    pub origin: String,
    pub source: String,
}

impl std::fmt::Display for ReadingText {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} · {} · {}", self.value, self.origin, self.source)
    }
}

/// The value, origin and source of `reading` in `lang`.
///
/// `verification` is what the engine's bench observation says of the capability the reading
/// belongs to on the device its role is wired to: the observed value of that device's
/// `verification` evidence for the capability. `None` when the screen knows no such evidence.
/// Only a bench driver's value says it (`벤치 드라이버 · <level>`); a simulation's value has no
/// verification level and ignores it.
pub fn reading_text_parts_in(
    lang: Language,
    reading: &MonitorReading,
    verification: Option<&EvidenceValue>,
) -> ReadingText {
    ReadingText {
        value: value_text(lang, reading.value.as_ref()),
        origin: origin_text(lang, &reading.origin),
        source: source_text(lang, &reading.source, verification),
    }
}

/// The three parts in their historical order for the run panel and other single-line displays.
pub fn reading_text_in(
    lang: Language,
    reading: &MonitorReading,
    verification: Option<&EvidenceValue>,
) -> String {
    reading_text_parts_in(lang, reading, verification).to_string()
}

/// `이 버전이 모르는 값 <spelling>` (ux.md 3: the word, one space, the spelling as received).
fn unknown(lang: Language, raw: &str) -> String {
    format!("{} {raw}", W::ValueUnknownToThisVersion.text(lang))
}

/// The value as the engine gave it; a value it did not give is `알 수 없음`.
fn value_text(lang: Language, value: Option<&EvidenceValue>) -> String {
    match value {
        None => W::Unknown.text(lang).into(),
        Some(EvidenceValue::Text(text)) => text.clone(),
        Some(EvidenceValue::Integer(n)) => n.to_string(),
        Some(EvidenceValue::Quantity { value, unit }) => format!("{value} {unit}"),
        Some(EvidenceValue::Bool(true)) => lang.label("Yes", "예").into(),
        Some(EvidenceValue::Bool(false)) => lang.label("No", "아니요").into(),
        Some(EvidenceValue::List(items)) => items.join(" · "),
        Some(EvidenceValue::Range { first, last }) => format!("{first}..{last}"),
        Some(EvidenceValue::Unrecognized { kind, raw }) => {
            format!("{} · {}", unknown(lang, kind), raw.get())
        }
    }
}

/// The origin axis of ux.md 3.
fn origin_text(lang: Language, origin: &Known<Origin>) -> String {
    let word = match origin {
        Known::Known(Origin::Measured) => W::Measurement,
        Known::Known(Origin::Commanded) => W::Commanded,
        Known::Known(Origin::CommandedUnconfirmed) => W::CommandedUnconfirmed,
        Known::Known(Origin::Acknowledged) => W::Acknowledged,
        Known::Known(Origin::SetpointReadback) => W::SetpointReadback,
        Known::Known(Origin::Unknown) => W::Unknown,
        // ADR 0059: a code command's computed value. Its inputs' words are package CALC-G's.
        Known::Known(Origin::Computed) => W::Computed,
        Known::Unrecognized(raw) => return unknown(lang, raw),
    };
    word.text(lang).into()
}

/// The source axis of ux.md 3, never left out: `시뮬레이션`, or `벤치 드라이버` with its
/// verification level.
fn source_text(
    lang: Language,
    source: &Known<Source>,
    verification: Option<&EvidenceValue>,
) -> String {
    match source {
        Known::Known(Source::Simulated) => W::Simulation.text(lang).into(),
        Known::Known(Source::Bench) => format!(
            "{} · {}",
            W::BenchDriver.text(lang),
            verification_text(lang, verification)
        ),
        Known::Unrecognized(raw) => unknown(lang, raw),
    }
}

/// The word of the verification level the engine spells `raw` (FU-RUN2): the driver axis (by
/// capability) of ux.md 3 for the spellings the engine writes (`hbs_record::VerificationLevel`:
/// `declared` is `선언됨`, `self_simulated` is `자기 시뮬레이션과 일치`); another spelling is
/// `이 버전이 모르는 값 <spelling>`. The monitor's rows, the run panel's role readings and the bench
/// panel's capability verification rows say a level with these words.
pub fn verification_level_in(lang: Language, raw: &str) -> String {
    match raw {
        "declared" => W::Declared.text(lang).into(),
        "self_simulated" => W::MatchesOwnSimulation.text(lang).into(),
        other => unknown(lang, other),
    }
}

/// A bench driver's level: the word of the evidence's spelling. No evidence, or evidence that is
/// no text, is `검증 수준 알 수 없음`: never a level made up.
fn verification_text(lang: Language, verification: Option<&EvidenceValue>) -> String {
    match verification {
        Some(EvidenceValue::Text(raw)) => verification_level_in(lang, raw),
        _ => lang
            .label("Verification level unknown", "검증 수준 알 수 없음")
            .into(),
    }
}

#[cfg(test)]
#[path = "../../tests/monitor/words.rs"]
mod tests;
