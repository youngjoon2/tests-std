//! The masking of secret and sensitive values (contract change P3-C2, ADR 0062; `hbs_wire.md`,
//! "P3-C2"): the marker that stands in a text where a value stood, and the redaction a host runs
//! on every text it writes to a disk or a channel.
//!
//! The marker texts are real. [`redact`] is a skeleton in this package: it answers
//! [`RedactError::NotInThisStage`] until package P3-N4 gives the body (the hand cases are
//! `fixtures/s15/secret/redact.cases`) and removes the variant.

/// The text that stands where the bytes of a stored secret stood: `[secret:<name>]`.
pub fn secret_marker_text(name: &str) -> String {
    format!("[secret:{name}]")
}

/// The text that stands where the bytes of a sensitive reading's value stood:
/// `[sensitive:<role>.<reading>]`.
pub fn sensitive_marker_text(role: &str, reading: &str) -> String {
    format!("[sensitive:{role}.{reading}]")
}

/// The fewest bytes a held value has for [`redact`] to look for it in a text. A shorter value (an
/// empty one, a sensitive reading's `1`) would stand in every text: such a value is not looked for
/// in text, only replaced where it stands as a typed value (the named limit L-SECRET-SHORT, ADR
/// 0062). The store refuses shorter secrets (P3-C4), so the limit meets sensitive values only.
pub const REDACT_MIN_BYTES: usize = 4;

/// One value the run holds that no record, log or channel may hold: a secret it resolved from the
/// store, or the value of a sensitive reading it received.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Held<'a> {
    /// A stored secret's name and its value's bytes (UTF-8 text).
    Secret { name: &'a str, value: &'a [u8] },
    /// A sensitive reading's role, reading and the bytes of its value: the decoded bytes of a
    /// `bytes` value, the UTF-8 text of a text value, the wire spelling of any other value.
    Sensitive {
        role: &'a str,
        reading: &'a str,
        value: &'a [u8],
    },
}

/// A text after its redaction, and how many places the redaction replaced.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Redacted {
    pub text: String,
    pub count: u64,
}

/// Why [`redact`] gave no text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RedactError {
    /// The stage skeleton of P3-C2: package P3-N4 gives the body and removes this variant.
    NotInThisStage,
}

/// Replaces, in `text` (one text member of a typed body, or one line of a log: never serialized
/// JSON bytes), every place that holds a form of a held value of [`REDACT_MIN_BYTES`] or more by
/// that value's marker text, and counts the places. The forms are the value's bytes as UTF-8
/// text, that text escaped as this crate writes a JSON string, the bytes' lowercase hex and their
/// uppercase hex. The scan goes from the left without overlaps; where forms of two values begin at
/// one place the longer form wins; a marker text already in `text` is copied whole and not looked
/// into. Skeleton: [`RedactError::NotInThisStage`].
pub fn redact(text: &str, held: &[Held<'_>]) -> Result<Redacted, RedactError> {
    let _ = (text, held);
    Err(RedactError::NotInThisStage)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The marker texts are the contract's and the redaction is a skeleton. Catches a marker typed
    /// otherwise than `hbs_wire.md` ("P3-C2") and a skeleton that answers a made-up text.
    #[test]
    fn the_markers_are_the_contracts_and_the_redaction_is_a_skeleton() {
        assert_eq!(secret_marker_text("diag_key"), "[secret:diag_key]");
        assert_eq!(sensitive_marker_text("bus", "seed"), "[sensitive:bus.seed]");
        let held = [Held::Secret {
            name: "diag_key",
            value: b"EXAMPLE-KEY-0001",
        }];
        assert_eq!(
            redact("EXAMPLE-KEY-0001", &held),
            Err(RedactError::NotInThisStage)
        );
    }
}
