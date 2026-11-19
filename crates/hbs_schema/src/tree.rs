//! A decoded TOML document as tables, arrays and scalars, with the byte range of every key
//! and value. The range rules are in the description document (`hbs_schema.md`, tree
//! section); the IO layer builds trees and the pure crates decode them.

use hbs_text::ByteRange;

/// One document.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tree {
    pub root: TreeTable,
}

/// One table. The entries are in the order their keys first appear in the file, and no two
/// entries of one table have the same key.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TreeTable {
    pub range: ByteRange,
    pub entries: Vec<TreeEntry>,
}

/// One key of a table with its value. `key` is the key itself; `key_range` is the key as it
/// is written, quotes included.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TreeEntry {
    pub key: String,
    pub key_range: ByteRange,
    pub value: TreeValue,
}

/// One value with the range it is written at. For a table the range is the range of the
/// table.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TreeValue {
    pub range: ByteRange,
    pub kind: TreeKind,
}

/// What a value is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TreeKind {
    Text(String),
    Integer(i128),
    Bool(bool),
    /// A scalar of another kind (a float, a date), kept as written and never converted.
    Other {
        raw: String,
    },
    Array(Vec<TreeValue>),
    Table(TreeTable),
}

impl TreeTable {
    /// The entry with exactly this key. Letter case counts.
    pub fn get(&self, key: &str) -> Option<&TreeEntry> {
        self.entries.iter().find(|entry| entry.key == key)
    }
}
