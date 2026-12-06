//! Helpers of the tests: the lines of a text, tree lookups, a hand spelling of a quantity,
//! where a text is written, and the findings a decoder must give. Nothing here is the code
//! under test.

use hbs_schema::language::Language;
use hbs_schema::{
    Diagnostic, DiagnosticData, DiagnosticKind, Layer, Quantity, Severity, Tree, TreeEntry,
    TreeKind, TreeTable, TreeValue,
};
use hbs_text::ByteRange;

pub fn range(start: usize, end: usize) -> ByteRange {
    ByteRange { start, end }
}

/// The whole text: the range of the root table.
pub fn whole(text: &str) -> ByteRange {
    range(0, text.len())
}

/// `at` without its last `bytes` bytes: a value found with what follows it (`3]` for the
/// value `3` at the end of an array).
pub fn cut(at: ByteRange, bytes: usize) -> ByteRange {
    range(at.start, at.end - bytes)
}

/// The first `bytes` bytes of `at`: a key found with what follows it (`baud =`).
pub fn prefix(at: ByteRange, bytes: usize) -> ByteRange {
    range(at.start, at.start + bytes)
}

/// Where `needle` is written in `text`; it must be written there exactly once.
pub fn only(text: &str, needle: &str) -> ByteRange {
    let places: Vec<usize> = text.match_indices(needle).map(|(at, _)| at).collect();
    assert_eq!(
        places.len(),
        1,
        "`{needle}` is written {} times in:\n{text}",
        places.len()
    );
    range(places[0], places[0] + needle.len())
}

/// Where `needle` is written in `text` the `nth` time, counted from 1.
pub fn nth(text: &str, needle: &str, nth: usize) -> ByteRange {
    let at = text
        .match_indices(needle)
        .nth(nth - 1)
        .map(|(at, _)| at)
        .unwrap_or_else(|| panic!("`{needle}` is written fewer than {nth} times in:\n{text}"));
    range(at, at + needle.len())
}

/// A finding of the decoders as the description document gives it: a kind spelled by hand,
/// its severity, its layer, its range. The message is not compared.
pub fn finding(kind: &'static str, severity: Severity, layer: Layer, at: ByteRange) -> Diagnostic {
    Diagnostic::paired(
        severity,
        layer,
        DiagnosticKind(kind),
        at,
        hbs_schema::language::LocalizedText {
            english: String::new(),
            korean: String::new(),
        },
        DiagnosticData::None,
    )
}

/// An error finding.
pub fn error(kind: &'static str, layer: Layer, at: ByteRange) -> Diagnostic {
    finding(kind, Severity::Error, layer, at)
}

/// The findings are the expected ones, in the order of their range starts, each with a
/// message. Findings that start at the same byte may come in any order (the contract does
/// not fix it), so both lists are compared in a fixed order of their own.
pub fn assert_findings(found: &[Diagnostic], expected: &[Diagnostic]) {
    for pair in found.windows(2) {
        assert!(
            pair[0].range.start <= pair[1].range.start,
            "not in the order of range starts: {found:#?}"
        );
    }
    for one in found {
        assert!(
            !one.message_in(Language::English).is_empty(),
            "a finding without a message: {one:?}"
        );
    }
    let order = |list: &[Diagnostic]| {
        let mut list = list.to_vec();
        list.sort_by_key(|one| (one.range.start, one.range.end, one.kind.0));
        list
    };
    assert_eq!(order(found), order(expected));
}

/// The lines of a text, cut after each line feed, without the line feed.
pub fn lines(text: &str) -> Vec<&str> {
    let mut lines: Vec<&str> = text.split('\n').collect();
    if lines.last() == Some(&"") {
        lines.pop();
    }
    lines
}

/// The text a range covers.
pub fn at(text: &str, range: ByteRange) -> &str {
    text.get(range.start..range.end)
        .unwrap_or_else(|| panic!("{range:?} is not a range of the text"))
}

/// The entry at a key path from the root, through tables (an array of tables: its last
/// element).
pub fn entry<'t>(tree: &'t Tree, path: &[&str]) -> &'t TreeEntry {
    let mut table = &tree.root;
    let mut found = None;
    for (index, key) in path.iter().enumerate() {
        let next = table
            .get(key)
            .unwrap_or_else(|| panic!("no key `{key}` at {:?}", &path[..=index]));
        found = Some(next);
        if index + 1 < path.len() {
            table = table_of(&next.value);
        }
    }
    found.unwrap_or_else(|| panic!("empty key path"))
}

/// The table a value is, or the last element of an array of tables.
pub fn table_of(value: &TreeValue) -> &TreeTable {
    match &value.kind {
        TreeKind::Table(table) => table,
        TreeKind::Array(items) => match items.last().map(|item| &item.kind) {
            Some(TreeKind::Table(table)) => table,
            _ => panic!("not an array of tables: {value:?}"),
        },
        _ => panic!("not a table: {value:?}"),
    }
}

/// The text of a string value.
pub fn text_of(value: &TreeValue) -> &str {
    match &value.kind {
        TreeKind::Text(text) => text,
        _ => panic!("not a string: {value:?}"),
    }
}

/// The keys of a table, in order.
pub fn keys(table: &TreeTable) -> Vec<&str> {
    table
        .entries
        .iter()
        .map(|entry| entry.key.as_str())
        .collect()
}

/// A quantity in the spaced standard form, spelled by hand from its mantissa and scale:
/// `4.5 V` for mantissa 45, scale 1. For non-negative values, which is all the fixtures hold.
pub fn spell(quantity: &Quantity) -> String {
    let mantissa = quantity.value.mantissa();
    assert!(mantissa >= 0, "spell is for non-negative values");
    let digits = mantissa.to_string();
    let scale = usize::from(quantity.value.scale());
    let number = if scale == 0 {
        digits
    } else {
        let padded = format!("{digits:0>width$}", width = scale + 1);
        let (whole, fraction) = padded.split_at(padded.len() - scale);
        format!("{whole}.{fraction}")
    };
    format!("{number} {}", quantity.unit.symbol)
}
