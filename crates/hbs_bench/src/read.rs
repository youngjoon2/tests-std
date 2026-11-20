//! What the two decoders share: the findings on one file, and the readers of one value
//! (contract 16, the common rules of reading values and section 6).
//!
//! A reader that gives `None` has added exactly one finding on that value. A check that
//! depends on a value with a finding is not made, so a value has at most one finding.

use hbs_schema::{
    Decoded, Diagnostic, DiagnosticData, DiagnosticKind, Dimension, Name, Quantity,
    QuantityParseError, Severity, TreeEntry, TreeKind, TreeTable, TreeValue, UnitTable,
};
use hbs_text::ByteRange;

use crate::kind::BenchKind;

/// The findings on one file, in the order they were made.
pub(crate) struct Findings {
    found: Vec<Diagnostic>,
}

impl Findings {
    pub(crate) fn new() -> Findings {
        Findings { found: Vec::new() }
    }

    /// Adds one finding of `kind` on `range`. `place` is the key path it is about (`rail.vbat.
    /// min`, `rule[1].when[2]`); it goes into the message only.
    pub(crate) fn add(&mut self, kind: BenchKind, range: ByteRange, place: &str) {
        self.found.push(Diagnostic {
            severity: kind.severity(),
            layer: kind.layer(),
            kind: DiagnosticKind(kind.as_str()),
            range,
            message: format!("{place}: {}", kind.message()),
            data: DiagnosticData::None,
        });
    }

    /// The result of the file: the findings in the order of their range starts, and the value
    /// only when no finding is an error. Findings that start at the same byte keep the order
    /// they were made in.
    pub(crate) fn finish<T>(mut self, value: Option<T>) -> Decoded<T> {
        self.found.sort_by_key(|finding| finding.range.start);
        let failed = self
            .found
            .iter()
            .any(|finding| finding.severity == Severity::Error);
        Decoded {
            value: if failed { None } else { value },
            diagnostics: self.found,
        }
    }
}

/// The answer of a decoder whose body is a later wave package's: one finding
/// `not-in-this-stage` on `range` and no value (S2-C plan C-1).
pub(crate) fn not_in_this_stage<T>(range: ByteRange, place: &str) -> Decoded<T> {
    let mut found = Findings::new();
    found.add(BenchKind::NotInThisStage, range, place);
    found.finish(None)
}

/// Reads every part in order, and gives them all, or `None` when one of them is `None`. No
/// part is skipped after a failed one, so every finding of every part is made.
pub(crate) fn every<T>(parts: impl Iterator<Item = Option<T>>) -> Option<Vec<T>> {
    let read: Vec<Option<T>> = parts.collect();
    read.into_iter().collect()
}

/// The key path of a key in the table at `place`. The root has the empty path.
pub(crate) fn place_of(place: &str, key: &str) -> String {
    if place.is_empty() {
        key.to_owned()
    } else {
        format!("{place}.{key}")
    }
}

/// The path of the element at `index` (from 0) of the array at `place`, counted from 1.
pub(crate) fn element_of(place: &str, index: usize) -> String {
    format!("{place}[{}]", index + 1)
}

/// The required keys of `table` that it does not have: `key-missing` on the table for each.
pub(crate) fn require(found: &mut Findings, table: &TreeTable, place: &str, keys: &[&str]) {
    for key in keys {
        if table.get(key).is_none() {
            found.add(BenchKind::KeyMissing, table.range, &place_of(place, key));
        }
    }
}

/// `schema` must be the integer 1.
pub(crate) fn schema(found: &mut Findings, value: &TreeValue, place: &str) {
    match value.kind {
        TreeKind::Integer(1) => {}
        TreeKind::Integer(_) => found.add(BenchKind::SchemaUnknown, value.range, place),
        _ => found.add(BenchKind::ValueType, value.range, place),
    }
}

/// The text of a string value.
pub(crate) fn text<'t>(found: &mut Findings, value: &'t TreeValue, place: &str) -> Option<&'t str> {
    match &value.kind {
        TreeKind::Text(text) => Some(text),
        _ => {
            found.add(BenchKind::ValueType, value.range, place);
            None
        }
    }
}

/// The table a value is.
pub(crate) fn table<'t>(
    found: &mut Findings,
    value: &'t TreeValue,
    place: &str,
) -> Option<&'t TreeTable> {
    match &value.kind {
        TreeKind::Table(table) => Some(table),
        _ => {
            found.add(BenchKind::ValueType, value.range, place);
            None
        }
    }
}

/// The elements of an array value.
pub(crate) fn array<'t>(
    found: &mut Findings,
    value: &'t TreeValue,
    place: &str,
) -> Option<&'t [TreeValue]> {
    match &value.kind {
        TreeKind::Array(items) => Some(items),
        _ => {
            found.add(BenchKind::ValueType, value.range, place);
            None
        }
    }
}

/// A name written as a string value.
pub(crate) fn name(found: &mut Findings, value: &TreeValue, place: &str) -> Option<Name> {
    let text = text(found, value, place)?;
    let read = Name::new(text);
    if read.is_none() {
        found.add(BenchKind::NameInvalid, value.range, place);
    }
    read
}

/// A key that must be a name: the finding goes on the key.
pub(crate) fn key_name(found: &mut Findings, entry: &TreeEntry, place: &str) -> Option<Name> {
    let read = Name::new(&entry.key);
    if read.is_none() {
        found.add(BenchKind::NameInvalid, entry.key_range, place);
    }
    read
}

/// A quantity written as a string value, of `dimension` when one is given.
pub(crate) fn quantity(
    found: &mut Findings,
    value: &TreeValue,
    units: &UnitTable,
    dimension: Option<Dimension>,
    place: &str,
) -> Option<Quantity> {
    let text = text(found, value, place)?;
    let read = quantity_text(found, text, value.range, units, place)?;
    match dimension {
        Some(dimension) if read.unit.dimension != dimension => {
            found.add(BenchKind::DimensionMismatch, value.range, place);
            None
        }
        _ => Some(read),
    }
}

/// A quantity read from `text`, the text of the string value at `range`. A text without a
/// unit, or with a unit the table does not have, has a finding of its own; every other text
/// that is not a quantity is a value of another kind.
pub(crate) fn quantity_text(
    found: &mut Findings,
    text: &str,
    range: ByteRange,
    units: &UnitTable,
    place: &str,
) -> Option<Quantity> {
    match Quantity::parse(text, units) {
        Ok(read) => Some(read),
        Err(error) => {
            let kind = match error {
                QuantityParseError::UnitMissing => BenchKind::UnitMissing,
                QuantityParseError::UnitUnknown { .. } => BenchKind::UnitUnknown,
                QuantityParseError::Number(_) | QuantityParseError::Trailing { .. } => {
                    BenchKind::ValueType
                }
            };
            found.add(kind, range, place);
            None
        }
    }
}
