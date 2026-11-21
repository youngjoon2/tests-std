//! The spelling of one value, shared by the three places that hold values (`hbs_wire.md` 4.1,
//! ADR 0028 D): the record lines, `values` and `args` of bundle A, and `data` of bundle B. A
//! quantity is `{"value":"<decimal>","unit":"<symbol>"}`, a word `{"value":"<word>"}`, and
//! every other value carries its kind in the member `as` beside `value` (after `unit`):
//! `text`, `int`, `bool`, `bytes`, `address`, `path`, `role`, `unit`.
//!
//! One writer gives the spelling of a value for all three places. The readers differ only in
//! the grammar of a number: a record line takes the standard spelling alone (so that a line is
//! written back as its bytes, `hbs_record.md` 4.1), a device side reads a number in the grammar
//! of [`Decimal::parse`] (`hbs_wire.md` 4: `+12` from an adapter is the value 12).

use hbs_schema::{Decimal, Name, UnitTable, Value, ValueType};

use crate::common::WireError;
use crate::device::ValueKind;
use crate::json;

/// One value as it is written: the JSON text of `value`, the unit symbol of a quantity, and
/// the kind of a value that is neither a quantity nor a word.
pub(crate) struct Spelled {
    pub(crate) json: String,
    pub(crate) unit: Option<String>,
    pub(crate) kind: Option<ValueKind>,
}

/// The spelling of a value: a quantity is its decimal in the standard spelling of [`Decimal`]
/// with its unit symbol, a word its letters, an integer its signed decimal text, a bool a JSON
/// bool, bytes their lowercase hex digits without a separator, an address its decimal text, a
/// path and a text their characters, a role its name, a unit its symbol. Every value but a
/// quantity and a word has its kind. [`WireError::Unencodable`] for a kind of value this
/// version does not know.
pub(crate) fn spell(value: &Value) -> Result<Spelled, WireError> {
    let string = |text: &str, kind: Option<ValueKind>| Spelled {
        json: json::escaped(text),
        unit: None,
        kind,
    };
    Ok(match value {
        Value::Quantity(quantity) => Spelled {
            json: json::escaped(&quantity.value.to_string()),
            unit: Some(quantity.unit.symbol.clone()),
            kind: None,
        },
        Value::Word(word) => string(word.as_str(), None),
        Value::Int(number) => string(&number.to_string(), Some(ValueKind::Int)),
        Value::Bool(flag) => Spelled {
            json: flag.to_string(),
            unit: None,
            kind: Some(ValueKind::Bool),
        },
        Value::Text(text) => string(text, Some(ValueKind::Text)),
        Value::Bytes(bytes) => string(&hex(bytes), Some(ValueKind::Bytes)),
        Value::Address(address) => string(&address.to_string(), Some(ValueKind::Address)),
        Value::Path(path) => string(path, Some(ValueKind::Path)),
        Value::Role(role) => string(role.as_str(), Some(ValueKind::Role)),
        Value::Unit(unit) => string(&unit.symbol, Some(ValueKind::Unit)),
        _ => {
            return Err(WireError::Unencodable {
                detail: "a kind of value this version does not know".to_owned(),
            });
        }
    })
}

/// The kind of value a declared type takes, the spelling of its `as`. `None` for a quantity and
/// for the words of an enumeration, which are written without `as`. An image is a path; a role
/// is a role whatever its type.
pub(crate) fn kind_of(declared: &ValueType) -> Option<ValueKind> {
    match declared {
        ValueType::Int => Some(ValueKind::Int),
        ValueType::Bool => Some(ValueKind::Bool),
        ValueType::Text => Some(ValueKind::Text),
        ValueType::Bytes => Some(ValueKind::Bytes),
        ValueType::Address => Some(ValueKind::Address),
        ValueType::Path | ValueType::Image => Some(ValueKind::Path),
        ValueType::Role(_) => Some(ValueKind::Role),
        ValueType::Unit => Some(ValueKind::Unit),
        _ => None,
    }
}

/// What the JSON value of a member `value` is.
pub(crate) enum Scalar {
    Text(String),
    Bool(bool),
    Other,
}

impl Scalar {
    /// The JSON text of a value, read as a string or a bool.
    pub(crate) fn of(text: &str) -> Scalar {
        if let Ok(string) = serde_json::from_str::<String>(text) {
            Scalar::Text(string)
        } else if let Ok(flag) = serde_json::from_str::<bool>(text) {
            Scalar::Bool(flag)
        } else {
            Scalar::Other
        }
    }
}

/// How a number of a value with `as` is read.
#[derive(Clone, Copy)]
pub(crate) enum Grammar {
    /// The standard spelling only: the text the value writes (a record line).
    Standard,
    /// The grammar of [`Decimal::parse`] without a fraction (what a device answers).
    Device,
}

/// Why a value with `as` is not one of its kind.
pub(crate) enum KindFault {
    /// The JSON value is not a spelling of the kind.
    NotOfKind,
    /// A unit value whose symbol is not in the unit table.
    UnitUnknown(String),
}

/// The value of `kind` that `scalar` spells, its unit looked up in `units`.
pub(crate) fn of_kind(
    kind: ValueKind,
    scalar: Scalar,
    units: &UnitTable,
    grammar: Grammar,
) -> Result<Value, KindFault> {
    let text = match (kind, scalar) {
        (ValueKind::Bool, Scalar::Bool(flag)) => return Ok(Value::Bool(flag)),
        (ValueKind::Bool, _) | (_, Scalar::Bool(_) | Scalar::Other) => {
            return Err(KindFault::NotOfKind);
        }
        (_, Scalar::Text(text)) => text,
    };
    let value = match kind {
        ValueKind::Text => Some(Value::Text(text)),
        ValueKind::Path => Some(Value::Path(text)),
        ValueKind::Int => integer(&text, grammar).map(Value::Int),
        ValueKind::Address => integer(&text, grammar)
            .and_then(|number| u64::try_from(number).ok())
            .map(Value::Address),
        ValueKind::Bytes => bytes(&text).map(Value::Bytes),
        ValueKind::Role => Name::new(&text).map(Value::Role),
        ValueKind::Unit => {
            return match units.lookup(&text) {
                Some(unit) => Ok(Value::Unit(unit.clone())),
                None => Err(KindFault::UnitUnknown(text)),
            };
        }
        ValueKind::Bool => None,
    };
    value.ok_or(KindFault::NotOfKind)
}

/// A decimal integer. In the standard grammar it is the text [`i128`] writes for it: no sign
/// but a minus, no leading zero, no `-0`.
pub(crate) fn integer(text: &str, grammar: Grammar) -> Option<i128> {
    match grammar {
        Grammar::Standard => text
            .parse::<i128>()
            .ok()
            .filter(|number| number.to_string() == text),
        Grammar::Device => Decimal::parse(text)
            .ok()
            .filter(|number| number.scale() == 0)
            .map(|number| number.mantissa()),
    }
}

/// Lowercase hex digits, two per byte, no separator.
fn hex(bytes: &[u8]) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        out.push(char::from(DIGITS[usize::from(byte >> 4)]));
        out.push(char::from(DIGITS[usize::from(byte & 0x0f)]));
    }
    out
}

/// The bytes lowercase hex digits spell, two per byte. `None` for an odd count, an upper-case
/// digit or any other letter.
fn bytes(text: &str) -> Option<Vec<u8>> {
    let digit = |letter: u8| match letter {
        b'0'..=b'9' => Some(letter - b'0'),
        b'a'..=b'f' => Some(letter - b'a' + 10),
        _ => None,
    };
    let letters = text.as_bytes();
    if !letters.len().is_multiple_of(2) {
        return None;
    }
    letters
        .chunks(2)
        .map(|pair| match pair {
            [high, low] => Some(digit(*high)? << 4 | digit(*low)?),
            _ => None,
        })
        .collect()
}
