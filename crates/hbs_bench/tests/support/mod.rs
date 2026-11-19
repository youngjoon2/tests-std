//! Helpers of the tests: the lines of a text, tree lookups, and a hand spelling of a quantity.
//! Nothing here is the code under test.

use hbs_schema::{Quantity, Tree, TreeEntry, TreeKind, TreeTable, TreeValue};
use hbs_text::ByteRange;

pub fn range(start: usize, end: usize) -> ByteRange {
    ByteRange { start, end }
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
