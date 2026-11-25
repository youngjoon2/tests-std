//! What the bodies of the protocol bundles and the record lines share: the protocol major,
//! spellings this version does not know, reported unknown members, opaque JSON and the codec
//! error.

use serde_json::value::RawValue;

/// The protocol major of bundle A (design 4, "프로토콜 v1"). The host sends it in
/// `initialize` and writes it into the record header (`Header::protocol`).
pub const PROTOCOL: u32 = 1;

/// A spelling from a closed table, or a spelling this version does not know, kept exactly as
/// it was received (FB-2). No known value stands in for an unknown spelling.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Known<T> {
    Known(T),
    Unrecognized(String),
}

/// A decoded body with the names of the members its object held that this version does not
/// know. The unknown members are reported, not consumed: `value` holds nothing of them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Received<T> {
    pub value: T,
    /// Names of unknown members, in the order they were received. A name is written as the
    /// path from the decoded object (`values.amps.quality`) when the member is nested.
    pub unknown_fields: Vec<String>,
}

/// An opaque JSON member (`settings`, `target`, `identity`, `ratings`, a value of a reading):
/// carried as the exact JSON text that was received or built. Two are equal when their JSON
/// texts are equal byte for byte; no JSON meaning is compared.
#[derive(Clone, Debug)]
pub struct RawJson(Box<RawValue>);

impl RawJson {
    /// Wraps one JSON text.
    pub fn new(raw: Box<RawValue>) -> RawJson {
        RawJson(raw)
    }

    /// The JSON text as it is held.
    pub fn get(&self) -> &str {
        self.0.get()
    }
}

impl PartialEq for RawJson {
    fn eq(&self, other: &RawJson) -> bool {
        self.get() == other.get()
    }
}

impl Eq for RawJson {}

/// Why a body or a record line could not be encoded or decoded. Every variant names what was
/// wrong; no value is chosen or guessed in its place.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WireError {
    /// The text is not one JSON object (not JSON, another JSON type, bytes after it, or
    /// objects and arrays nested deeper than this crate reads).
    NotObject,
    /// One object holds the same key twice. No value is chosen (FB-9).
    DuplicateKey { key: String },
    /// A required member is absent.
    Missing { field: &'static str },
    /// A member has the wrong JSON type, or a text that its type cannot hold (a name, a
    /// digest, a decimal, a unit symbol, a time, an integer out of range).
    WrongType { field: &'static str },
    /// A typed value has no spelling in this version (a kind of value it does not know), or it
    /// cannot be written so that reading the text gives the same value back (two members of
    /// one name, a time without its clock, an unrecognized spelling that is a known one, a
    /// quantity or a unit value kept as written whose symbol the table holds).
    Unencodable { detail: String },
}

/// The words in the product's default language, English (ADR 0037, FR-ALL-18). A host that
/// shows another language words the variant itself (`hbs_cli`'s line faults).
impl std::fmt::Display for WireError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotObject => f.write_str("Expected a JSON object"),
            Self::DuplicateKey { key } => write!(f, "Duplicate key: {key}"),
            Self::Missing { field } => write!(f, "Missing member: {field}"),
            Self::WrongType { field } => write!(f, "Invalid member type: {field}"),
            Self::Unencodable { detail } => f.write_str(detail),
        }
    }
}
