//! Texts for people: the `detail` of a refused request and the stderr lines. None of them is
//! part of the contract (`hbs_sim.md` sections 22 and 24); each says what was not taken and
//! where.
//!
//! Two bounds keep these texts inside what carries them, and both show what they changed:
//! [`one_line`] keeps a stderr line one line, and [`bounded_detail`] keeps a refusal's answer
//! inside the line limit of the transport.

use hbs_schema::{Diagnostic, QuantityError, Severity};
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
pub fn value_fault(fault: &ValueFault) -> String {
    match fault {
        ValueFault::NotOfType { raw } => format!("{raw} is not of the declared type"),
        ValueFault::UnitUnknown { symbol } => {
            format!("unit {symbol} is not one of the session's units for the declared type")
        }
        ValueFault::UnitMissing => "the quantity has no unit".to_owned(),
    }
}

/// Why a body could not be read or written.
pub fn wire_error(error: &WireError) -> String {
    match error {
        WireError::NotObject => "not one JSON object".to_owned(),
        WireError::DuplicateKey { key } => format!("the key {key} is given twice"),
        WireError::Missing { field } => format!("member {field} is missing"),
        WireError::WrongType { field } => format!("member {field} has the wrong type"),
        WireError::Unencodable { detail } => format!("no spelling: {detail}"),
    }
}

/// Why the world has no answer.
pub fn sim_error(error: &SimError) -> String {
    match error {
        SimError::UnknownRole(role) => format!("role {} is not in the world", role.as_str()),
        SimError::DuplicateRole(role) => format!("role {} is given twice", role.as_str()),
        SimError::UnknownName { role, name } => format!(
            "role {} has no {} where it is used",
            role.as_str(),
            name.as_str()
        ),
        SimError::Mismatch { role, name } => format!(
            "a value of role {} does not fit {}",
            role.as_str(),
            name.as_str()
        ),
        SimError::TimeBackwards { now, to } => {
            format!("{} ns is before the current time {} ns", to.0, now.0)
        }
        SimError::Unsettled { at } => format!("the rules do not settle at {} ns", at.0),
        SimError::TooManyActivations { at } => format!(
            "more rule activations come on the way than one advance passes; the first beyond \
             the bound is at {} ns, and an advance to a time before it is taken",
            at.0
        ),
        SimError::Value(error) => {
            format!("an exact calculation has no result: {}", quantity(error))
        }
        SimError::NoTwin(role) => format!(
            "the type of role {} declares no twin and cannot be simulated",
            role.as_str()
        ),
        SimError::EventOverflow { limit } => {
            format!("more than {limit} events would wait to be taken; the call is not taken")
        }
        // Package FX-TWIN (`hbs_sim.md` 6.5): the answers of the model's answer rules.
        SimError::AnswerOverflow { limit } => format!(
            "more than {limit} answers of the model would wait for their instant; the call is \
             not taken"
        ),
        // Contracts 24 and 44 widened (`hbs_sim.md` 28.2, plan W-3): only a world built with a
        // fault plan gives these, and only the fault simulator builds one.
        SimError::DuplicateFault(at) => format!(
            "two faults of the fault plan are at call {} of {} of role {}",
            at.occurrence,
            at.member.as_str(),
            at.role.as_str()
        ),
    }
}

/// What an exact calculation of the world had no result for. Every error is named (S2-C
/// decisions 11, 14 and 15): an error a later widening of contract 14 adds does not compile
/// here until it has its own text, so it never shows as another cause.
fn quantity(error: &QuantityError) -> String {
    match error {
        QuantityError::DimensionMismatch { left, right } => {
            format!("{left:?} against {right:?}")
        }
        QuantityError::Number(error) => format!("{error:?}"),
        QuantityError::TemperatureScales { left, right } => format!(
            "{left} against {right}, two temperature scales whose zero points differ, so they \
             are not compared or converted"
        ),
        QuantityError::ToleranceBelowZero => "a tolerance below zero".to_owned(),
        QuantityError::RatioOfTemperature => {
            "a ratio tolerance around a temperature, whose zero is a convention of the scale"
                .to_owned()
        }
    }
}

/// The error findings of a decoded file: kind, byte range and message of each. A warning
/// and a hint are not errors and are not listed.
pub fn findings(diagnostics: &[Diagnostic]) -> String {
    let errors: Vec<&Diagnostic> = diagnostics
        .iter()
        .filter(|diagnostic| matches!(diagnostic.severity, Severity::Error | Severity::Unresolved))
        .collect();
    let mut text = errors
        .iter()
        .take(FINDINGS_SHOWN)
        .map(|diagnostic| {
            format!(
                "{} at bytes {}..{}: {}",
                diagnostic.kind.0, diagnostic.range.start, diagnostic.range.end, diagnostic.message
            )
        })
        .collect::<Vec<_>>()
        .join("; ");
    if errors.len() > FINDINGS_SHOWN {
        text.push_str(&format!("; {} more", errors.len() - FINDINGS_SHOWN));
    }
    text
}

#[cfg(test)]
mod tests {
    use hbs_schema::{Diagnostic, DiagnosticData, DiagnosticKind, Layer, QuantityError, Severity};
    use hbs_sim::SimError;
    use hbs_text::ByteRange;
    use hbs_wire::device::ValueFault;

    use super::{findings, sim_error, value_fault};

    /// An unknown symbol is a fault of a quantity and of a unit value alike, and a unit value
    /// has no dimension (S2-C decisions 44 C3). The slip: a text that speaks of the declared
    /// dimension, which a refused `Unit` argument does not have.
    #[test]
    fn an_unknown_unit_names_its_symbol_and_no_dimension() {
        let text = value_fault(&ValueFault::UnitUnknown {
            symbol: "rpm".to_owned(),
        });
        assert_eq!(
            text,
            "unit rpm is not one of the session's units for the declared type"
        );
        assert!(!text.contains("dimension"), "{text}");
    }

    /// The errors contract 14 widened adds each say their own cause. The slip: a wildcard that
    /// writes them as their debug form, the text this file had before (S2-C1 review F3).
    #[test]
    fn each_quantity_error_contract_14_widened_adds_says_its_own_cause() {
        let text = |error| sim_error(&SimError::Value(error));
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
        Diagnostic {
            translation: None,
            severity,
            layer: Layer::Structure,
            kind: DiagnosticKind(kind),
            range: ByteRange { start: 0, end: 1 },
            message: "m".to_owned(),
            data: DiagnosticData::None,
        }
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
            listed,
            "an-error at bytes 0..1: m; unresolved at bytes 0..1: m"
        );
    }
}
