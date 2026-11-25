//! What the decoders share: the findings on one file, and the readers of one value (contracts
//! 16 and 23, the common rules of reading values and the decode kinds).
//!
//! A reader that gives `None` has added exactly one finding on that value. A check that
//! depends on a value with a finding is not made, so a value has at most one finding.

use hbs_schema::{
    Decoded, Diagnostic, DiagnosticData, DiagnosticKind, Dimension, Name, Quantity,
    QuantityParseError, Severity, Spanned, TreeEntry, TreeKind, TreeTable, TreeValue, TypeName,
    UnitTable,
};
use hbs_text::ByteRange;

use crate::kind::BenchKind;

/// A decimal number without sign or leading zero, fitting u64. Shared by versions and
/// IPv4 octets; the address reader separately permits leading zeroes for ports and COM.
pub(crate) fn plain_number(text: &str) -> Option<u64> {
    let digits = !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit());
    let leading_zero = text.len() > 1 && text.starts_with('0');
    if !digits || leading_zero {
        return None;
    }
    text.parse().ok()
}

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
            translation: Some((
                hbs_schema::language::Language::English,
                format!("{place}: {}", kind.phrase().english).into(),
            )),
            severity: kind.severity(),
            layer: kind.layer(),
            kind: DiagnosticKind(kind.as_str()),
            range,
            message: format!("{place}: {}", kind.phrase().korean),
            data: DiagnosticData::None,
        });
    }

    /// One finding of `kind` on `range` with its own sentence (the names it is about are in
    /// it), in English and Korean.
    pub(crate) fn add_words(
        &mut self,
        kind: BenchKind,
        range: ByteRange,
        english: String,
        korean: String,
    ) {
        self.found.push(Diagnostic {
            translation: Some((hbs_schema::language::Language::English, english.into())),
            severity: kind.severity(),
            layer: kind.layer(),
            kind: DiagnosticKind(kind.as_str()),
            range,
            message: korean,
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

/// A word of a closed list: `word-unknown` when `parse` does not take the text.
pub(crate) fn word<T>(
    found: &mut Findings,
    value: &TreeValue,
    place: &str,
    parse: fn(&str) -> Option<T>,
) -> Option<T> {
    let text = text(found, value, place)?;
    let read = parse(text);
    if read.is_none() {
        found.add(BenchKind::WordUnknown, value.range, place);
    }
    read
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

/// The `name` of a file: a name, and the name the file was given under (its file name
/// without the suffix) when the caller gives one; otherwise `name-mismatch` on the value.
pub(crate) fn own_name(
    found: &mut Findings,
    entry: &TreeEntry,
    expected_name: Option<&str>,
) -> Option<Name> {
    let name = name(found, &entry.value, &entry.key)?;
    match expected_name {
        Some(expected) if name.as_str() != expected => {
            found.add(BenchKind::NameMismatch, entry.value.range, &entry.key);
            None
        }
        _ => Some(name),
    }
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

/// A string value as written, with the range of the value (quotes included).
pub(crate) fn spanned_text(
    found: &mut Findings,
    value: &TreeValue,
    place: &str,
) -> Option<Spanned<String>> {
    text(found, value, place).map(|text| Spanned {
        value: text.to_owned(),
        range: value.range,
    })
}

/// A name written as a string value, with the range of the value.
pub(crate) fn spanned_name(
    found: &mut Findings,
    value: &TreeValue,
    place: &str,
) -> Option<Spanned<Name>> {
    name(found, value, place).map(|name| Spanned {
        value: name,
        range: value.range,
    })
}

/// An array of names, in the order written, repeats kept.
pub(crate) fn names(found: &mut Findings, value: &TreeValue, place: &str) -> Option<Vec<Name>> {
    let items = array(found, value, place)?;
    every(
        items
            .iter()
            .enumerate()
            .map(|(index, item)| name(found, item, &element_of(place, index))),
    )
}

/// An array of strings, in the order written.
pub(crate) fn texts(found: &mut Findings, value: &TreeValue, place: &str) -> Option<Vec<String>> {
    let items = array(found, value, place)?;
    every(
        items
            .iter()
            .enumerate()
            .map(|(index, item)| text(found, item, &element_of(place, index)).map(str::to_owned)),
    )
}

/// An integer value that fits `T`: a value of another kind is `value-type`, an integer
/// outside `T` (a negative one for an unsigned `T`) is `value-out-of-range`.
pub(crate) fn bounded<T: TryFrom<i128>>(
    found: &mut Findings,
    value: &TreeValue,
    place: &str,
) -> Option<T> {
    let TreeKind::Integer(number) = value.kind else {
        found.add(BenchKind::ValueType, value.range, place);
        return None;
    };
    let read = T::try_from(number).ok();
    if read.is_none() {
        found.add(BenchKind::ValueOutOfRange, value.range, place);
    }
    read
}

/// A text of type name form: one name, or names joined by single dots (`supply`, `std`,
/// `acme.relay8`). A text with a major (`supply@1`) is not one.
pub(crate) fn type_name(found: &mut Findings, value: &TreeValue, place: &str) -> Option<TypeName> {
    let text = text(found, value, place)?;
    let read = TypeName::new(text);
    if read.is_none() {
        found.add(BenchKind::NameInvalid, value.range, place);
    }
    read
}

/// A dot-qualified name: a type name form with at least one dot (`std.can`, `acme.relay8`).
/// A bare name (`console`) is not one.
pub(crate) fn dotted_name(
    found: &mut Findings,
    value: &TreeValue,
    place: &str,
) -> Option<TypeName> {
    let text = text(found, value, place)?;
    let read = TypeName::new(text).filter(|_| text.contains('.'));
    if read.is_none() {
        found.add(BenchKind::NameInvalid, value.range, place);
    }
    read
}

/// A key of type name form: the finding goes on the key.
pub(crate) fn key_type_name(
    found: &mut Findings,
    entry: &TreeEntry,
    place: &str,
) -> Option<TypeName> {
    let read = TypeName::new(&entry.key);
    if read.is_none() {
        found.add(BenchKind::NameInvalid, entry.key_range, place);
    }
    read
}
