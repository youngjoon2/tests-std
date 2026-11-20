//! Hand-written expected trees: every range is a literal counted from the text in the test,
//! not taken from `parse_toml`.

use hbs_schema::{Tree, TreeEntry, TreeKind, TreeTable, TreeValue};
use hbs_text::ByteRange;

pub fn range(start: usize, end: usize) -> ByteRange {
    ByteRange { start, end }
}

pub fn tree(length: usize, entries: Vec<TreeEntry>) -> Tree {
    Tree {
        root: TreeTable {
            range: range(0, length),
            entries,
        },
    }
}

pub fn entry(key: &str, key_range: (usize, usize), value: TreeValue) -> TreeEntry {
    TreeEntry {
        key: key.to_owned(),
        key_range: range(key_range.0, key_range.1),
        value,
    }
}

pub fn value(at: (usize, usize), kind: TreeKind) -> TreeValue {
    TreeValue {
        range: range(at.0, at.1),
        kind,
    }
}

pub fn integer(at: (usize, usize), number: i128) -> TreeValue {
    value(at, TreeKind::Integer(number))
}

pub fn text(at: (usize, usize), read: &str) -> TreeValue {
    value(at, TreeKind::Text(read.to_owned()))
}

pub fn boolean(at: (usize, usize), flag: bool) -> TreeValue {
    value(at, TreeKind::Bool(flag))
}

pub fn array(at: (usize, usize), items: Vec<TreeValue>) -> TreeValue {
    value(at, TreeKind::Array(items))
}

/// A table value: the value and the table have the same range.
pub fn table(at: (usize, usize), entries: Vec<TreeEntry>) -> TreeValue {
    value(
        at,
        TreeKind::Table(TreeTable {
            range: range(at.0, at.1),
            entries,
        }),
    )
}

/// The same tree with every range moved by `at` (a change of the bytes in front of each
/// offset), and the root over `length` bytes.
pub fn moved(tree: &Tree, length: usize, at: &dyn Fn(usize) -> usize) -> Tree {
    Tree {
        root: TreeTable {
            range: range(0, length),
            entries: moved_entries(&tree.root.entries, at),
        },
    }
}

fn moved_entries(entries: &[TreeEntry], at: &dyn Fn(usize) -> usize) -> Vec<TreeEntry> {
    entries
        .iter()
        .map(|entry| TreeEntry {
            key: entry.key.clone(),
            key_range: moved_range(entry.key_range, at),
            value: moved_value(&entry.value, at),
        })
        .collect()
}

fn moved_value(value: &TreeValue, at: &dyn Fn(usize) -> usize) -> TreeValue {
    let kind = match &value.kind {
        TreeKind::Array(items) => {
            TreeKind::Array(items.iter().map(|item| moved_value(item, at)).collect())
        }
        TreeKind::Table(table) => TreeKind::Table(TreeTable {
            range: moved_range(table.range, at),
            entries: moved_entries(&table.entries, at),
        }),
        scalar => scalar.clone(),
    };
    TreeValue {
        range: moved_range(value.range, at),
        kind,
    }
}

fn moved_range(range: ByteRange, at: &dyn Fn(usize) -> usize) -> ByteRange {
    ByteRange {
        start: at(range.start),
        end: at(range.end),
    }
}
