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

/// One value the run holds that no record, log or channel may hold: a secret it resolved from the
/// store, or the value of a sensitive reading it received.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Held<'a> {
    /// A stored secret's name and its value's bytes (UTF-8 text).
    Secret { name: &'a str, value: &'a [u8] },
    /// A sensitive reading's role, reading and the bytes of its value as the reply spelled it.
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

/// Replaces, in `text`, every place that holds a held value's bytes, their lowercase hex or their
/// uppercase hex by that value's marker text, from the left, the longer value first where two
/// begin at one place, and counts the places. Skeleton: [`RedactError::NotInThisStage`].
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
