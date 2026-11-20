//! Texts for people: the `detail` of a refused request and the stderr lines. None of them is
//! part of the contract (`hbs_sim.md` sections 22 and 24); each says what was not taken and
//! where.

use hbs_schema::{Diagnostic, QuantityError, Severity};
use hbs_sim::SimError;
use hbs_wire::WireError;
use hbs_wire::device::ValueFault;

/// How many error findings of one file a start failure names. The rest are counted.
const FINDINGS_SHOWN: usize = 8;

/// Why a received value does not fit its declared type.
pub fn value_fault(fault: &ValueFault) -> String {
    match fault {
        ValueFault::NotOfType { raw } => format!("{raw} is not of the declared type"),
        ValueFault::UnitUnknown { symbol } => {
            format!("unit {symbol} is not a unit of the declared dimension")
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
        SimError::Value(error) => {
            format!("an exact calculation has no result: {}", quantity(error))
        }
    }
}

fn quantity(error: &QuantityError) -> String {
    match error {
        QuantityError::DimensionMismatch { left, right } => {
            format!("{left:?} against {right:?}")
        }
        QuantityError::Number(error) => format!("{error:?}"),
    }
}

/// The error findings of a decoded file: kind, byte range and message of each.
pub fn findings(diagnostics: &[Diagnostic]) -> String {
    let errors: Vec<&Diagnostic> = diagnostics
        .iter()
        .filter(|diagnostic| diagnostic.severity != Severity::Warning)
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
